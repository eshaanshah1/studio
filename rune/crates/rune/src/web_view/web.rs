//! One canvas's web pages in a browser: an `<iframe>` per page in an overlay over the canvas,
//! placed each frame at the slot the painter stream draws it in (`scan`), cut to its clip less
//! what Rune paints over it (`place`), and driven by the same life as on macOS (`phase`). The
//! DOM side is `web.js`; this side decides, and sends it a placement only when one changed.

use std::cell::RefCell;
use std::rc::{Rc, Weak};
use std::sync::Arc;

use serde_json::{Map, Value, json};
use wasm_bindgen::JsValue;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;

use super::phase::{self, Effect, Event, Seen, State};
use super::place::{Place, clip_path, place};
use super::{MAX_LIVE_WEB_VIEWS, Shared};

#[wasm_bindgen(module = "/src/web_view/web.js")]
extern "C" {
    #[wasm_bindgen(js_name = webViewsMount)]
    fn mount(bridge: &JsValue, heard: &Closure<dyn FnMut(u32, String, f64)>) -> JsValue;
    #[wasm_bindgen(js_name = webViewsSync)]
    fn sync_js(host: &JsValue, json: &str);
    #[wasm_bindgen(js_name = webViewsRun)]
    fn run_js(host: &JsValue, id: u32, script: &str);
    #[wasm_bindgen(js_name = webViewsPost)]
    fn post_js(host: &JsValue, id: u32, json: &str);
    #[wasm_bindgen(js_name = webViewsDispose)]
    fn dispose(host: &JsValue);
}

/// What a page's frame told the host, waiting for its next frame.
enum Heard {
    Loaded,
}

/// A hosted page's window, for the handle's requests to wake.
struct Known {
    page: Weak<Shared>,
    wake: Arc<crate::live::Wake>,
}

thread_local! {
    static KNOWN: RefCell<Vec<Known>> = const { RefCell::new(Vec::new()) };
}

/// Wakes the canvas showing the page `id`, so its next frame applies what the handle asked for.
pub(super) fn wake(id: u32) {
    let wake = KNOWN.with_borrow_mut(|k| {
        k.retain(|k| k.page.strong_count() > 0);
        k.iter().find(|k| k.page.upgrade().is_some_and(|p| p.id == id)).map(|k| k.wake.clone())
    });
    if let Some(wake) = wake { wake.notify(); }
}

/// A page in this canvas.
struct Page {
    id: u32,
    shared: Weak<Shared>,
    state: State,
    /// Counts the loads asked of its frame; a new count makes a new frame.
    load: u32,
    /// Where it shows this frame, or `None` (hidden).
    wanted: Option<Place>,
    /// Its paint position among the pages this frame.
    z: usize,
    /// The last frame some of it was in view.
    last: u64,
}

impl Page {
    fn has_view(&self) -> bool { self.state != State::Parked }
}

/// One canvas's pages. Lives with the canvas's other DOM layers (`WebImagesSync`).
#[derive(Default)]
pub(crate) struct WebHost {
    host: Option<JsValue>,
    heard: Rc<RefCell<Vec<(u32, Heard)>>>,
    callback: Option<Closure<dyn FnMut(u32, String, f64)>>,
    /// The canvas's live wake, which the frames' callback shares.
    wake: Rc<RefCell<Option<Arc<crate::live::Wake>>>>,
    pages: Vec<Page>,
    frame: u64,
    /// The placement last sent.
    sent: String,
}

impl WebHost {
    /// After a frame: reads where `instances` draw their pages (at `scale` device pixels per CSS
    /// pixel, a document's band `dy` down), and makes, places, hides, parks and drops their frames.
    pub(crate) fn sync(&mut self, bridge: &JsValue, instances: &[crate::render::Instance], scale: f32, dy: f32, wake: &Arc<crate::live::Wake>) {
        // A canvas that never showed a page, while no page exists, does nothing.
        if self.pages.is_empty() && !super::any() { return; }
        let draws = super::scan(instances);
        if draws.is_empty() && self.pages.is_empty() { return; }
        self.frame += 1;
        if self.wake.borrow().as_ref().is_none_or(|w| !Arc::ptr_eq(w, wake)) { *self.wake.borrow_mut() = Some(wake.clone()); }
        let mut effects = Vec::new();
        for (id, heard) in std::mem::take(&mut *self.heard.borrow_mut()) {
            let Some(k) = self.pages.iter().position(|p| p.id == id) else { continue };
            let event = match heard { Heard::Loaded => Event::Loaded };
            effects.extend(phase::step(&mut self.pages[k].state, event).into_iter().map(|e| (k, e)));
        }
        // Pages whose handles are gone close: they leave the placement, which removes their frame.
        self.pages.retain(|p| p.shared.strong_count() > 0);
        for p in &mut self.pages { p.wanted = None; }
        for (z, draw) in draws.iter().enumerate() {
            if draw.layered { continue; }
            let k = match self.pages.iter().position(|p| p.id == draw.id) {
                Some(k) => k,
                None => {
                    let Some(shared) = super::find(draw.id) else { continue };
                    self.pages.push(Page { id: draw.id, shared: Rc::downgrade(&shared), state: State::Parked, load: 0, wanted: None, z: 0, last: 0 });
                    self.pages.len() - 1
                }
            };
            let page = &mut self.pages[k];
            page.z = z;
            page.wanted = place(draw, scale, dy);
            if page.wanted.is_some() { page.last = self.frame; }
            effects.extend(phase::step(&mut page.state, Event::Drawn).into_iter().map(|e| (k, e)));
        }
        let seen: Vec<Seen> = self.pages.iter().map(|p| Seen { id: p.id, live: matches!(p.state, State::Loading | State::Live), visible: p.wanted.is_some(), last: p.last }).collect();
        for id in phase::to_park(&seen, MAX_LIVE_WEB_VIEWS) {
            if let Some(k) = self.pages.iter().position(|p| p.id == id) {
                effects.extend(phase::step(&mut self.pages[k].state, Event::Evict).into_iter().map(|e| (k, e)));
            }
        }
        let mut at = 0;
        while let Some(&(k, effect)) = effects.get(at) {
            at += 1;
            // A browser can't take a cross-origin frame's picture: parking has no snapshot.
            if effect == Effect::Snapshot {
                effects.extend(phase::step(&mut self.pages[k].state, Event::Snapshotted(false)).into_iter().map(|e| (k, e)));
            } else {
                self.perform(k, effect);
            }
        }
        for page in &mut self.pages { take_pending(page); }
        let json = placement(&self.pages);
        if json != self.sent {
            let host = self.host(bridge);
            sync_js(&host, &json);
            self.sent = json;
        }
        // Scripts and messages wait for the page; its frame exists by now.
        if let Some(host) = &self.host {
            for page in self.pages.iter().filter(|p| p.state == State::Live) {
                let Some(shared) = page.shared.upgrade() else { continue };
                let (scripts, messages) = {
                    let mut pending = shared.pending.borrow_mut();
                    (std::mem::take(&mut pending.scripts), std::mem::take(&mut pending.messages))
                };
                for script in &scripts { run_js(host, page.id, script); }
                for message in &messages { post_js(host, page.id, message); }
            }
        }
        for page in &self.pages {
            if let Some(shared) = page.shared.upgrade() { shared.phase.set(page.state.phase()); }
        }
    }

    fn perform(&mut self, k: usize, effect: Effect) {
        let Some(shared) = self.pages[k].shared.upgrade() else { return };
        match effect {
            Effect::MakeView | Effect::Reload => {
                let page = &mut self.pages[k];
                page.load = page.load.wrapping_add(1);
                // A new frame loads the page's address as it is now.
                let mut pending = shared.pending.borrow_mut();
                (pending.load, pending.reload) = (false, false);
                drop(pending);
                if let Some(wake) = &*self.wake.borrow() {
                    KNOWN.with_borrow_mut(|known| {
                        known.retain(|k| k.page.strong_count() > 0 && !k.page.ptr_eq(&page.shared));
                        known.push(Known { page: page.shared.clone(), wake: wake.clone() });
                    });
                }
            }
            // Leaving the placement removes the frame.
            Effect::DropView | Effect::Snapshot | Effect::ShowSnapshot => {}
            Effect::ClearSnapshot => shared.snapshot.set(0, 0, Vec::new()),
        }
    }

    /// The overlay, made with the first page.
    fn host(&mut self, bridge: &JsValue) -> JsValue {
        if let Some(host) = &self.host { return host.clone(); }
        let heard = self.heard.clone();
        let wake = self.wake.clone();
        let callback = Closure::<dyn FnMut(u32, String, f64)>::new(move |id: u32, kind: String, value: f64| {
            match kind.as_str() {
                "load" => heard.borrow_mut().push((id, Heard::Loaded)),
                // Its waker tells the app, which lays the element out again.
                "height" => { if let Some(page) = super::find(id) { page.heard_height(value as f32); } return; }
                _ => return,
            }
            if let Some(wake) = &*wake.borrow() { wake.notify(); }
        });
        let host = mount(bridge, &callback);
        self.callback = Some(callback);
        self.host = Some(host.clone());
        host
    }
}

impl Drop for WebHost {
    fn drop(&mut self) {
        if let Some(host) = self.host.take() { dispose(&host); }
    }
}

/// Applies a handle's load and reload to its frame: a new count makes a new frame at its address.
fn take_pending(page: &mut Page) {
    if !page.has_view() { return; }
    let Some(shared) = page.shared.upgrade() else { return };
    let mut pending = shared.pending.borrow_mut();
    if pending.load || pending.reload { page.load = page.load.wrapping_add(1); }
    (pending.load, pending.reload, pending.appearance, pending.background) = (false, false, false, false);
}

/// Every page with a frame, for `web.js`'s `webViewsSync`.
fn placement(pages: &[Page]) -> String {
    let items: Vec<Value> = pages.iter().filter(|p| p.has_view()).filter_map(|p| {
        let shared = p.shared.upgrade()?;
        let mut o = Map::with_capacity(10);
        o.insert("id".into(), json!(p.id));
        o.insert("u".into(), json!(&*shared.url.borrow()));
        o.insert("n".into(), json!(p.load));
        o.insert("z".into(), json!(p.z));
        if let Some(dark) = shared.dark.get() { o.insert("d".into(), json!(dark)); }
        if let Some(c) = shared.background.get() { o.insert("b".into(), json!(c.hex())); }
        // Laid out where it was last placed while it loads or hides, so it keeps its size.
        if let Some(at) = &p.wanted {
            o.insert("r".into(), json!(at.rect));
            o.insert("c".into(), json!(at.clip));
            let cut = clip_path(&at.pieces);
            if !cut.is_empty() { o.insert("k".into(), json!(cut)); }
            if at.opacity < 0.999 { o.insert("o".into(), json!((at.opacity * 1000.0).round() / 1000.0)); }
            if p.state.shows() { o.insert("s".into(), json!(1)); }
        }
        Some(Value::Object(o))
    }).collect();
    serde_json::to_string(&items).unwrap_or_else(|_| "[]".into())
}
