//! One window's web pages on macOS: `WKWebView`s in a flipped host view under the Metal layer,
//! moved in the drawable's Core Animation transaction (`system_material::macos::Materials`
//! presents both), a hit-test gate that lets the pointer reach a page only where it is topmost
//! in Rune's paint, wheels a page doesn't use handed back to Rune (every wheel, over a page that
//! fits its element), and parking by snapshot.

#![allow(unsafe_code)]

use std::cell::RefCell;
use std::ffi::{CStr, c_void};
use std::rc::{Rc, Weak};
use std::sync::Arc;

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject, AnyProtocol, Bool, ClassBuilder, Sel};
use objc2::{msg_send, sel};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::NSString;

use super::phase::{self, Effect, Event, Seen, State};
use super::{Gate, MAX_LIVE_WEB_VIEWS, Shared, WebDraw};

#[link(name = "WebKit", kind = "framework")]
unsafe extern "C" {}

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGColorSpaceCreateDeviceRGB() -> *mut c_void;
    fn CGBitmapContextCreate(data: *mut c_void, w: usize, h: usize, bits: usize, row: usize, space: *mut c_void, info: u32) -> *mut c_void;
    fn CGContextDrawImage(ctx: *mut c_void, rect: CGRect, image: *mut c_void);
    fn CGImageGetWidth(image: *mut c_void) -> usize;
    fn CGImageGetHeight(image: *mut c_void) -> usize;
    fn CFRelease(cf: *const c_void);
    fn CGColorCreateSRGB(r: f64, g: f64, b: f64, a: f64) -> *mut c_void;
}

/// Reports the page's content height to the host whenever it changes: the document's own
/// height, not the view's, so a page shorter than its element reports what it needs.
const HEIGHT_SCRIPT: &str = "(function(){if(window.__runeHeight)return;window.__runeHeight=1;var h=-1;\
function z(){var r=document.documentElement;if(!r)return;var v=Math.ceil(r.scrollHeight>r.clientHeight?r.scrollHeight:r.getBoundingClientRect().height);\
if(v===h)return;h=v;try{window.webkit.messageHandlers.rune.postMessage(v);}catch(e){}}\
if(window.ResizeObserver){var o=new ResizeObserver(z);o.observe(document.documentElement);if(document.body)o.observe(document.body);}\
window.addEventListener('load',z);z();})();";

fn rect(x: f64, y: f64, w: f64, h: f64) -> CGRect { CGRect { origin: CGPoint { x, y }, size: CGSize { width: w, height: h } } }
fn class(name: &CStr) -> Option<&'static AnyClass> { AnyClass::get(name) }
fn ns(s: &str) -> Retained<NSString> { NSString::from_str(s) }

/// What the page's view told the host, waiting for its next frame.
enum Heard {
    Loaded,
    Crashed,
    Snapshot(Option<(u32, u32, Vec<u8>)>),
}

/// A page's view, as the delegate finds it from WebKit's callbacks.
struct Known {
    view: usize,
    page: Weak<Shared>,
    wake: Arc<crate::live::Wake>,
}

thread_local! {
    static KNOWN: RefCell<Vec<Known>> = const { RefCell::new(Vec::new()) };
    static HEARD: RefCell<Vec<(usize, Heard)>> = const { RefCell::new(Vec::new()) };
    /// Each host view's gate, by the host's address.
    static GATES: RefCell<Vec<(usize, Gate)>> = const { RefCell::new(Vec::new()) };
    /// One non-persistent store for every page: no cookies or storage outlive the app, and the
    /// pages share one networking process.
    static STORE: Option<Retained<AnyObject>> = class(c"WKWebsiteDataStore").and_then(|c| {
        // SAFETY: a class method returning an autoreleased store, retained here.
        unsafe { Retained::retain(msg_send![c, nonPersistentDataStore]) }
    });
}

/// Hands `heard` from the view at `view` to its host and wakes its window.
fn hear(view: *mut AnyObject, heard: Heard) {
    let at = view as usize;
    let wake = KNOWN.with_borrow(|k| k.iter().find(|k| k.view == at).map(|k| k.wake.clone()));
    let Some(wake) = wake else { return };
    HEARD.with_borrow_mut(|h| h.push((at, heard)));
    wake.notify();
}

/// Wakes the window showing the page `id`, so its next frame applies what the handle asked for.
pub(super) fn wake(id: u32) {
    let wake = KNOWN.with_borrow(|k| k.iter().find(|k| k.page.upgrade().is_some_and(|p| p.id == id)).map(|k| k.wake.clone()));
    if let Some(wake) = wake { wake.notify(); }
}

fn page_of(view: *mut AnyObject) -> Option<Rc<Shared>> {
    KNOWN.with_borrow(|k| k.iter().find(|k| k.view == view as usize).and_then(|k| k.page.upgrade()))
}

/// Hands a wheel over the page's view to Rune's view, the host's superview, to scroll with.
unsafe fn wheel_to_rune(view: *mut AnyObject, event: *mut AnyObject) {
    // SAFETY: the page's view and an NSEvent, on the main thread.
    unsafe {
        if view.is_null() || event.is_null() { return; }
        let host: *mut AnyObject = msg_send![view, superview];
        if host.is_null() { return; }
        let content: *mut AnyObject = msg_send![host, superview];
        if !content.is_null() { let _: () = msg_send![content, scrollWheel: event]; }
    }
}

/// The page's view: a `WKWebView` that keeps its background and gives every wheel to Rune while
/// its page fits it.
///
/// WebKit clears the view's layer whenever it updates it, so the colour goes back on after. And
/// it would take the wheels of a page with nothing to scroll itself, to rubber-band it, so the
/// content around the page would stop scrolling under the pointer; a page taller than its view
/// scrolls as ever.
fn web_view_class() -> Option<&'static AnyClass> {
    const NAME: &CStr = c"RuneWebView";
    if let Some(c) = AnyClass::get(NAME) { return Some(c); }
    let mut b = ClassBuilder::new(NAME, class(c"WKWebView")?)?;
    unsafe extern "C-unwind" fn wheel(this: &AnyObject, _: Sel, event: *mut AnyObject) {
        let me = std::ptr::from_ref(this).cast_mut();
        // SAFETY: AppKit calls this on the main thread with the wheel's NSEvent.
        unsafe {
            let bounds: CGRect = msg_send![this, bounds];
            let height = page_of(me).and_then(|p| p.height.get());
            if height.is_none_or(|h| f64::from(h) <= bounds.size.height + 1.0) {
                wheel_to_rune(me, event);
            } else if let Some(web) = class(c"WKWebView") {
                let _: () = msg_send![super(this, web), scrollWheel: event];
            }
        }
    }
    unsafe extern "C-unwind" fn update_layer(this: &AnyObject, _: Sel) {
        let me = std::ptr::from_ref(this).cast_mut();
        // SAFETY: AppKit calls this on the main thread.
        unsafe {
            if let Some(web) = class(c"WKWebView") { let _: () = msg_send![super(this, web), updateLayer]; }
            if let Some(page) = page_of(me) { set_background(this, page.background.get()); }
        }
    }
    // SAFETY: the signatures match NSResponder's `scrollWheel:` and NSView's `updateLayer`.
    unsafe {
        b.add_method(sel!(scrollWheel:), wheel as unsafe extern "C-unwind" fn(_, _, _));
        b.add_method(sel!(updateLayer), update_layer as unsafe extern "C-unwind" fn(_, _));
    }
    Some(b.register())
}

/// The host view: flipped, so frames come straight from Rune's top-left points, and hit only
/// where its gate says a page is topmost.
fn host_class() -> Option<&'static AnyClass> {
    const NAME: &CStr = c"RuneWebHost";
    if let Some(c) = AnyClass::get(NAME) { return Some(c); }
    let mut b = ClassBuilder::new(NAME, class(c"NSView")?)?;
    unsafe extern "C-unwind" fn flipped(_: &AnyObject, _: Sel) -> Bool { Bool::YES }
    unsafe extern "C-unwind" fn hit_test(this: &AnyObject, _: Sel, point: CGPoint) -> *mut AnyObject {
        let me = std::ptr::from_ref(this) as usize;
        // SAFETY: AppKit calls this on the main thread, `point` in the superview's coordinates.
        unsafe {
            let sup: *mut AnyObject = msg_send![this, superview];
            let local: CGPoint = msg_send![this, convertPoint: point, fromView: sup];
            if !GATES.with_borrow(|g| g.iter().any(|(h, gate)| *h == me && gate.takes([local.x, local.y]))) {
                return std::ptr::null_mut();
            }
            let Some(view) = class(c"NSView") else { return std::ptr::null_mut() };
            let hit: *mut AnyObject = msg_send![super(this, view), hitTest: point];
            if hit as usize == me { std::ptr::null_mut() } else { hit }
        }
    }
    // SAFETY: the signatures match NSView's `isFlipped` and `hitTest:`.
    unsafe {
        b.add_method(sel!(isFlipped), flipped as unsafe extern "C-unwind" fn(_, _) -> _);
        b.add_method(sel!(hitTest:), hit_test as unsafe extern "C-unwind" fn(_, _, _) -> _);
    }
    Some(b.register())
}

/// The pages' navigation, UI and script-message delegate: one object for every page.
fn delegate_class() -> Option<&'static AnyClass> {
    const NAME: &CStr = c"RuneWebDelegate";
    if let Some(c) = AnyClass::get(NAME) { return Some(c); }
    let mut b = ClassBuilder::new(NAME, class(c"NSObject")?)?;
    for p in [c"WKNavigationDelegate", c"WKUIDelegate", c"WKScriptMessageHandler"] {
        if let Some(p) = AnyProtocol::get(p) { b.add_protocol(p); }
    }
    unsafe extern "C-unwind" fn message(_: &AnyObject, _: Sel, _: *mut AnyObject, message: *mut AnyObject) {
        // SAFETY: a WKScriptMessage on the main thread; its body is what the height script posts.
        unsafe {
            let view: *mut AnyObject = msg_send![message, webView];
            let body: *mut AnyObject = msg_send![message, body];
            let Some(number) = class(c"NSNumber") else { return };
            if body.is_null() || !msg_send![body, isKindOfClass: number] { return; }
            let height: f64 = msg_send![body, doubleValue];
            if let Some(page) = page_of(view) { page.heard_height(height as f32); }
        }
    }
    unsafe extern "C-unwind" fn finished(_: &AnyObject, _: Sel, view: *mut AnyObject, _: *mut AnyObject) { hear(view, Heard::Loaded); }
    unsafe extern "C-unwind" fn crashed(_: &AnyObject, _: Sel, view: *mut AnyObject) { hear(view, Heard::Crashed); }
    unsafe extern "C-unwind" fn decide(_: &AnyObject, _: Sel, view: *mut AnyObject, action: *mut AnyObject, decided: *mut block2::Block<dyn Fn(isize)>) {
        // SAFETY: a WKNavigationAction and its decision handler, on the main thread.
        unsafe {
            let kind: isize = msg_send![action, navigationType];
            let request: *mut AnyObject = msg_send![action, request];
            let url: *mut AnyObject = msg_send![request, URL];
            let current: *mut AnyObject = msg_send![view, URL];
            // A followed link (WKNavigationTypeLinkActivated) that leaves the page opens in the
            // browser; the page's own loads, reloads and in-page anchors stay.
            let leaves = kind == 0 && !same_document(url, current);
            if leaves { open(url); }
            if let Some(decided) = decided.as_ref() { decided.call((if leaves { 0 } else { 1 },)); }
        }
    }
    unsafe extern "C-unwind" fn new_window(_: &AnyObject, _: Sel, _: *mut AnyObject, _: *mut AnyObject, action: *mut AnyObject, _: *mut AnyObject) -> *mut AnyObject {
        // SAFETY: a WKNavigationAction on the main thread. A link that asks for a new window
        // opens in the browser instead.
        unsafe {
            let request: *mut AnyObject = msg_send![action, request];
            open(msg_send![request, URL]);
        }
        std::ptr::null_mut()
    }
    unsafe extern "C-unwind" fn unused_wheel(_: &AnyObject, _: Sel, view: *mut AnyObject, event: *mut AnyObject) {
        // SAFETY: the page's view and the NSEvent WebKit didn't use, on the main thread.
        unsafe { wheel_to_rune(view, event) }
    }
    // SAFETY: the signatures match WKScriptMessageHandler, WKNavigationDelegate and WKUIDelegate
    // (including WebKit's `_webView:didNotHandleWheelEvent:`, which it sends when it implements it).
    unsafe {
        b.add_method(sel!(userContentController:didReceiveScriptMessage:), message as unsafe extern "C-unwind" fn(_, _, _, _));
        b.add_method(sel!(webView:didFinishNavigation:), finished as unsafe extern "C-unwind" fn(_, _, _, _));
        b.add_method(sel!(webViewWebContentProcessDidTerminate:), crashed as unsafe extern "C-unwind" fn(_, _, _));
        b.add_method(sel!(webView:decidePolicyForNavigationAction:decisionHandler:), decide as unsafe extern "C-unwind" fn(_, _, _, _, _));
        b.add_method(sel!(webView:createWebViewWithConfiguration:forNavigationAction:windowFeatures:), new_window as unsafe extern "C-unwind" fn(_, _, _, _, _, _) -> _);
        b.add_method(sel!(_webView:didNotHandleWheelEvent:), unused_wheel as unsafe extern "C-unwind" fn(_, _, _, _));
    }
    Some(b.register())
}

/// Whether two NSURLs name the same document (differing at most in their fragments).
unsafe fn same_document(a: *mut AnyObject, b: *mut AnyObject) -> bool {
    if a.is_null() || b.is_null() { return false; }
    // SAFETY: NSURL reads on the main thread.
    unsafe {
        let text = |u: *mut AnyObject| -> String {
            let s: *mut NSString = msg_send![u, absoluteString];
            s.as_ref().map(|s| s.to_string()).unwrap_or_default()
        };
        let (a, b) = (text(a), text(b));
        a.split('#').next() == b.split('#').next()
    }
}

/// Opens a web or mail address in the person's own apps.
unsafe fn open(url: *mut AnyObject) {
    if url.is_null() { return; }
    // SAFETY: NSURL and NSWorkspace on the main thread.
    unsafe {
        let scheme: *mut NSString = msg_send![url, scheme];
        let scheme = scheme.as_ref().map(|s| s.to_string().to_ascii_lowercase()).unwrap_or_default();
        if !matches!(scheme.as_str(), "http" | "https" | "mailto") { return; }
        let Some(workspace) = class(c"NSWorkspace") else { return };
        let shared: *mut AnyObject = msg_send![workspace, sharedWorkspace];
        let _: Bool = msg_send![shared, openURL: url];
    }
}

/// A page in this window.
struct Page {
    id: u32,
    shared: Weak<Shared>,
    state: State,
    view: Option<Retained<AnyObject>>,
    /// The frame it was last shown at, in points, or `None` while hidden.
    shown: Option<[f64; 4]>,
    /// The frame it shows at this frame, or `None` (hidden).
    wanted: Option<[f64; 4]>,
    /// The last frame some of it was in view.
    last: u64,
    /// A snapshot taken to park it, until the state machine says to show it.
    snapshot: Option<(u32, u32, Vec<u8>)>,
}

/// One window's pages. `Materials` owns it and presents both in one transaction.
#[derive(Default)]
pub(crate) struct WebHost {
    content: Option<Retained<AnyObject>>,
    host: Option<Retained<AnyObject>>,
    delegate: Option<Retained<AnyObject>>,
    metal: Option<Retained<AnyObject>>,
    wake: Option<Arc<crate::live::Wake>>,
    pages: Vec<Page>,
    draws: Vec<WebDraw>,
    scale: f32,
    frame: u64,
    /// The holes this frame cuts, sorted.
    holes: Vec<u32>,
    /// Something to show changed since the last present: views to move, show, hide or drop.
    unsynced: bool,
    /// The holes changed: the next frame draws whole.
    redraw: bool,
    translucent: bool,
    static_frames: u8,
}

impl WebHost {
    /// Whether the window has pages to keep in step with its frames.
    pub(crate) fn active(&self) -> bool { !self.pages.is_empty() }

    /// The pages whose holes the frame cuts.
    pub(crate) fn holes(&self) -> &[u32] { &self.holes }

    /// Whether the window must draw a frame even if Rune's own picture didn't change: a page's
    /// view came or went, or its hole did.
    pub(crate) fn needs_frame(&self) -> bool {
        if self.pages.is_empty() { return false; }
        self.redraw
            || self.pages.iter().any(due)
            || HEARD.with_borrow(|h| h.iter().any(|(v, _)| self.pages.iter().any(|p| p.view.as_ref().is_some_and(|w| Retained::as_ptr(w) as usize == *v))))
    }

    /// Whether the frame redraws whole because the holes changed; reading it clears it.
    pub(crate) fn take_redraw(&mut self) -> bool { std::mem::take(&mut self.redraw) }

    /// After a build: reads where the frame draws its pages, makes, parks and drops their views,
    /// and works out which holes it cuts. Returns whether anything to show changed, so the caller
    /// presents this frame in a transaction with the views.
    pub(crate) fn update(&mut self, instances: &[crate::render::Instance], scale: f32, window: &winit::window::Window, surface: &wgpu::Surface<'_>, wake: &Arc<crate::live::Wake>) -> bool {
        // A window that never showed a page, while no page exists, does nothing.
        if self.pages.is_empty() && !super::any() { return false; }
        self.frame += 1;
        self.scale = scale;
        self.draws = super::scan(instances);
        if self.draws.is_empty() && self.pages.is_empty() { return false; }
        if self.wake.as_ref().is_none_or(|w| !Arc::ptr_eq(w, wake)) { self.wake = Some(wake.clone()); }
        if self.content.is_none() {
            self.content = crate::platform::macos::content_view(window)
                // SAFETY: winit's content view outlives this retain, which only adds a reference.
                .and_then(|v| unsafe { Retained::retain(Retained::as_ptr(&v).cast::<AnyObject>().cast_mut()) });
            self.metal = crate::gpu::with_layer(surface, objc2::Message::retain);
        }
        let mut effects = Vec::new();
        // What the pages' views said since the last frame.
        let heard = HEARD.with_borrow_mut(std::mem::take);
        let mut later = Vec::new();
        for (view, heard) in heard {
            let Some(k) = self.pages.iter().position(|p| p.view.as_ref().is_some_and(|w| Retained::as_ptr(w) as usize == view)) else {
                later.push((view, heard));
                continue;
            };
            let page = &mut self.pages[k];
            let event = match heard {
                Heard::Loaded => Event::Loaded,
                Heard::Crashed => Event::Crashed,
                Heard::Snapshot(px) => { let ok = px.is_some(); page.snapshot = px; Event::Snapshotted(ok) }
            };
            effects.extend(phase::step(&mut page.state, event).into_iter().map(|e| (k, e)));
        }
        // Another window's views.
        HEARD.with_borrow_mut(|h| h.extend(later));
        // Pages whose handles are gone close.
        let mut k = 0;
        while k < self.pages.len() {
            if self.pages[k].shared.strong_count() == 0 {
                let page = self.pages.remove(k);
                drop_view(page.view);
                self.unsynced = true;
                continue;
            }
            k += 1;
        }
        let s = f64::from(scale.max(1e-3));
        for p in &mut self.pages { p.wanted = None; }
        for draw in &self.draws {
            if draw.layered { continue; }
            let k = match self.pages.iter().position(|p| p.id == draw.id) {
                Some(k) => k,
                None => {
                    let Some(shared) = super::find(draw.id) else { continue };
                    self.pages.push(Page { id: draw.id, shared: Rc::downgrade(&shared), state: State::Parked, view: None, shown: None, wanted: None, last: 0, snapshot: None });
                    self.pages.len() - 1
                }
            };
            let page = &mut self.pages[k];
            if draw.visible().is_some() {
                page.last = self.frame;
                page.wanted = Some(draw.rect.map(|v| f64::from(v) / s));
            }
            effects.extend(phase::step(&mut page.state, Event::Drawn).into_iter().map(|e| (k, e)));
        }
        let seen: Vec<Seen> = self.pages.iter().map(|p| Seen { id: p.id, live: matches!(p.state, State::Loading | State::Live), visible: p.wanted.is_some(), last: p.last }).collect();
        for id in phase::to_park(&seen, MAX_LIVE_WEB_VIEWS) {
            if let Some(k) = self.pages.iter().position(|p| p.id == id) {
                effects.extend(phase::step(&mut self.pages[k].state, Event::Evict).into_iter().map(|e| (k, e)));
            }
        }
        for (k, effect) in effects { self.perform(k, effect); }
        for page in &self.pages { apply_pending(page); }
        let mut holes: Vec<u32> = self.pages.iter().filter(|p| p.state.shows() && p.wanted.is_some()).map(|p| p.id).collect();
        holes.sort_unstable();
        if holes != self.holes {
            self.holes = holes;
            self.redraw = true;
            self.unsynced = true;
        }
        for page in &self.pages {
            if page.view.is_some() && page.wanted != page.shown { self.unsynced = true; }
            if let Some(shared) = page.shared.upgrade() { shared.phase.set(page.state.phase()); }
        }
        self.unsynced
    }

    fn perform(&mut self, k: usize, effect: Effect) {
        let Some(shared) = self.pages[k].shared.upgrade() else { return };
        self.unsynced = true;
        match effect {
            Effect::MakeView => {
                let view = self.make_view(&shared);
                if let (Some(view), Some(wake)) = (&view, &self.wake) {
                    let at = Retained::as_ptr(view) as usize;
                    KNOWN.with_borrow_mut(|k| k.push(Known { view: at, page: Rc::downgrade(&shared), wake: wake.clone() }));
                }
                let page = &mut self.pages[k];
                page.view = view;
                page.shown = None;
                // A page that can't have a view (no WebKit) stays parked.
                if page.view.is_none() { page.state = State::Parked; }
            }
            Effect::Reload => if let Some(view) = &self.pages[k].view {
                // SAFETY: a WKWebView on the main thread.
                unsafe { let _: *mut AnyObject = msg_send![&**view, reload]; }
            },
            Effect::DropView => {
                let page = &mut self.pages[k];
                drop_view(page.view.take());
                page.shown = None;
            }
            Effect::Snapshot => if let Some(view) = &self.pages[k].view { snapshot(view); },
            Effect::ShowSnapshot => if let Some((w, h, rgba)) = self.pages[k].snapshot.take() { shared.snapshot.set(w, h, rgba); },
            Effect::ClearSnapshot => shared.snapshot.set(0, 0, Vec::new()),
        }
    }

    /// A transparent `WKWebView` for `shared` in the host, loading its page, hidden until placed.
    fn make_view(&mut self, shared: &Shared) -> Option<Retained<AnyObject>> {
        let host = self.host()?;
        if self.delegate.is_none() {
            // SAFETY: allocates the delegate class registered above.
            self.delegate = unsafe { Retained::from_raw(msg_send![delegate_class()?, new]) };
        }
        let delegate = self.delegate.clone()?;
        // SAFETY: WebKit initializers and setters on the main thread; the view is retained by
        // its page and added to the host.
        unsafe {
            let config: Retained<AnyObject> = Retained::from_raw(msg_send![class(c"WKWebViewConfiguration")?, new])?;
            let scripts: Retained<AnyObject> = Retained::from_raw(msg_send![class(c"WKUserContentController")?, new])?;
            let _: () = msg_send![&*scripts, addScriptMessageHandler: &*delegate, name: &*ns("rune")];
            let script: *mut AnyObject = msg_send![class(c"WKUserScript")?, alloc];
            // WKUserScriptInjectionTimeAtDocumentEnd, main frame only.
            let script: *mut AnyObject = msg_send![script, initWithSource: &*ns(HEIGHT_SCRIPT), injectionTime: 1isize, forMainFrameOnly: true];
            let script = Retained::from_raw(script)?;
            let _: () = msg_send![&*scripts, addUserScript: &*script];
            let _: () = msg_send![&*config, setUserContentController: &*scripts];
            if let Some(store) = STORE.with(Clone::clone) { let _: () = msg_send![&*config, setWebsiteDataStore: &*store]; }
            let view: *mut AnyObject = msg_send![web_view_class()?, alloc];
            let view: *mut AnyObject = msg_send![view, initWithFrame: rect(0.0, 0.0, 1.0, 1.0), configuration: &*config];
            let view = Retained::from_raw(view)?;
            let no: Retained<AnyObject> = Retained::retain(msg_send![class(c"NSNumber")?, numberWithBool: false])?;
            let _: () = msg_send![&*view, setValue: &*no, forKey: &*ns("drawsBackground")];
            let _: () = msg_send![&*view, setNavigationDelegate: &*delegate];
            let _: () = msg_send![&*view, setUIDelegate: &*delegate];
            let _: () = msg_send![&*view, setHidden: true];
            let _: () = msg_send![&*host, addSubview: &*view];
            set_appearance(&view, shared.dark.get());
            set_background(&view, shared.background.get());
            load(&view, &shared.url.borrow());
            // It loads the current address and appearance; scripts and messages still wait for the page.
            let (scripts, messages) = { let mut p = shared.pending.borrow_mut(); (std::mem::take(&mut p.scripts), std::mem::take(&mut p.messages)) };
            shared.pending.replace(super::Pending { scripts, messages, ..Default::default() });
            Some(view)
        }
    }

    /// The host view, added under the Metal layer on first use.
    fn host(&mut self) -> Option<Retained<AnyObject>> {
        if let Some(host) = &self.host { return Some(host.clone()); }
        let content = self.content.clone()?;
        // SAFETY: AppKit calls on the main thread; the host is retained here and added to winit's
        // content view below every other subview, with the Metal layer kept above it.
        unsafe {
            let bounds: CGRect = msg_send![&*content, bounds];
            let host: *mut AnyObject = msg_send![host_class()?, alloc];
            let host: Retained<AnyObject> = Retained::from_raw(msg_send![host, initWithFrame: bounds])?;
            // Width and height sizable.
            let _: () = msg_send![&*host, setAutoresizingMask: 18usize];
            let _: () = msg_send![&*host, setWantsLayer: true];
            let _: () = msg_send![&*content, addSubview: &*host, positioned: -1isize, relativeTo: std::ptr::null::<AnyObject>()];
            if let Some(metal) = &self.metal {
                // Siblings composite by zPosition first; AppKit re-sorts sublayers to its subviews.
                let _: () = msg_send![&**metal, setZPosition: 1.0f64];
            }
            self.host = Some(host.clone());
            Some(host)
        }
    }

    /// Keeps the Metal layer non-opaque while a hole shows a page through it.
    fn hold_translucent(&mut self, on: bool) {
        if on == self.translucent { return; }
        self.translucent = on;
        if let Some(metal) = &self.metal { translucency::hold(metal, on); }
    }

    /// Inside the transaction that presents the frame: moves, shows and hides the views as the
    /// frame draws them, and updates the gate to the holes it cut.
    pub(crate) fn sync(&mut self) {
        for page in &mut self.pages {
            let Some(view) = &page.view else { continue };
            if page.wanted == page.shown { continue; }
            // SAFETY: NSView setters on the main thread, inside the present's transaction.
            unsafe {
                match page.wanted {
                    Some(f) => {
                        let _: () = msg_send![&**view, setFrame: rect(f[0], f[1], f[2], f[3])];
                        if page.shown.is_none() { let _: () = msg_send![&**view, setHidden: false]; }
                    }
                    None => { let _: () = msg_send![&**view, setHidden: true]; }
                }
            }
            page.shown = page.wanted;
        }
        // With the frame that first cuts a hole, or the first that cuts none: an opaque layer would
        // show a hole as black.
        self.hold_translucent(!self.holes.is_empty());
        self.unsynced = false;
        let Some(host) = &self.host else { return };
        let holes = &self.holes;
        let gate = Gate::new(&self.draws, self.scale, |id| holes.binary_search(&id).is_ok());
        let me = Retained::as_ptr(host) as usize;
        GATES.with_borrow_mut(|g| match g.iter_mut().find(|(h, _)| *h == me) {
            Some(slot) => slot.1 = gate,
            None => g.push((me, gate)),
        });
    }

    /// Whether `sync` has anything to do this frame.
    pub(crate) fn unsynced(&self) -> bool { self.unsynced }

    /// Counts frames whose views didn't move: the `PresentFlag` reason this window's pages hold
    /// (`system_material::material_sync_flag`).
    pub(crate) fn static_frames(&mut self) -> &mut u8 { &mut self.static_frames }
}

/// Whether the page's view has a request from its handle to apply. Scripts wait for the page.
fn due(page: &Page) -> bool {
    page.view.is_some() && page.shared.upgrade().is_some_and(|s| {
        let p = s.pending.borrow();
        p.load || p.reload || p.appearance || p.background || (page.state == State::Live && !(p.scripts.is_empty() && p.messages.is_empty()))
    })
}

fn apply_pending(page: &Page) {
    if !due(page) { return; }
    let (Some(view), Some(shared)) = (&page.view, page.shared.upgrade()) else { return };
    let (pending, scripts) = {
        let mut pending = shared.pending.borrow_mut();
        let mut scripts = Vec::new();
        if page.state == State::Live {
            scripts = std::mem::take(&mut pending.scripts);
            scripts.extend(pending.messages.drain(..).map(|m| super::message_script(&m)));
        }
        let (kept, messages) = (std::mem::take(&mut pending.scripts), std::mem::take(&mut pending.messages));
        (std::mem::replace(&mut *pending, super::Pending { scripts: kept, messages, ..Default::default() }), scripts)
    };
    // SAFETY: WKWebView calls on the main thread.
    unsafe {
        if pending.appearance { set_appearance(view, shared.dark.get()); }
        if pending.background { set_background(view, shared.background.get()); }
        if pending.load {
            load(view, &shared.url.borrow());
        } else if pending.reload {
            let _: *mut AnyObject = msg_send![&**view, reload];
        }
        for script in &scripts {
            let none: Option<&block2::Block<dyn Fn(*mut AnyObject, *mut AnyObject)>> = None;
            let _: () = msg_send![&**view, evaluateJavaScript: &*ns(script), completionHandler: none];
        }
    }
}

unsafe fn set_appearance(view: &AnyObject, dark: Option<bool>) {
    // SAFETY: NSAppearance and an NSView setter on the main thread.
    unsafe {
        let appearance: *mut AnyObject = match (dark, class(c"NSAppearance")) {
            (Some(dark), Some(c)) => msg_send![c, appearanceNamed: &*ns(if dark { "NSAppearanceNameDarkAqua" } else { "NSAppearanceNameAqua" })],
            _ => std::ptr::null_mut(),
        };
        let _: () = msg_send![view, setAppearance: appearance];
    }
}

unsafe fn set_background(view: &AnyObject, color: Option<crate::Color>) {
    // SAFETY: the view's own layer, on the main thread; the colour is released once the layer
    // holds it (CALayer takes a CGColor through key-value coding as an object).
    unsafe {
        let _: () = msg_send![view, setWantsLayer: true];
        let layer: *mut AnyObject = msg_send![view, layer];
        let Some(layer) = layer.as_ref() else { return };
        let key = ns("backgroundColor");
        let Some(c) = color else {
            let _: () = msg_send![layer, setValue: std::ptr::null::<AnyObject>(), forKey: &*key];
            return;
        };
        let e = |v: f32| f64::from(rune_motion::srgb_encode(v));
        let cg = CGColorCreateSRGB(e(c.r), e(c.g), e(c.b), f64::from(c.a));
        let Some(object) = cg.cast::<AnyObject>().as_ref() else { return };
        let _: () = msg_send![layer, setValue: object, forKey: &*key];
        CFRelease(cg);
    }
}

unsafe fn load(view: &AnyObject, url: &str) {
    // SAFETY: NSURL, NSURLRequest and WKWebView on the main thread.
    unsafe {
        let Some(nsurl) = class(c"NSURL") else { return };
        let target: *mut AnyObject = msg_send![nsurl, URLWithString: &*ns(url)];
        if target.is_null() { return; }
        let file: bool = msg_send![target, isFileURL];
        if file {
            let folder: *mut AnyObject = msg_send![target, URLByDeletingLastPathComponent];
            let _: *mut AnyObject = msg_send![view, loadFileURL: target, allowingReadAccessToURL: folder];
        } else {
            let Some(request) = class(c"NSURLRequest") else { return };
            let request: *mut AnyObject = msg_send![request, requestWithURL: target];
            let _: *mut AnyObject = msg_send![view, loadRequest: request];
        }
    }
}

fn drop_view(view: Option<Retained<AnyObject>>) {
    let Some(view) = view else { return };
    let at = Retained::as_ptr(&view) as usize;
    KNOWN.with_borrow_mut(|k| k.retain(|k| k.view != at));
    HEARD.with_borrow_mut(|h| h.retain(|(v, _)| *v != at));
    // SAFETY: AppKit on the main thread; the view's web process ends with its last reference.
    unsafe {
        let _: () = msg_send![&*view, stopLoading];
        let _: () = msg_send![&*view, removeFromSuperview];
    }
}

/// Takes `view`'s snapshot as straight-alpha RGBA, answering through `hear`.
fn snapshot(view: &Retained<AnyObject>) {
    let at = Retained::as_ptr(view) as usize;
    let block = RcBlock::new(move |image: *mut AnyObject, _error: *mut AnyObject| {
        let px = (!image.is_null()).then(|| unsafe { straight_rgba(image) }).flatten();
        hear(at as *mut AnyObject, Heard::Snapshot(px));
    });
    // SAFETY: main thread; a nil configuration snapshots the view's bounds at its backing scale.
    unsafe { let _: () = msg_send![&**view, takeSnapshotWithConfiguration: std::ptr::null_mut::<AnyObject>(), completionHandler: &*block]; }
}

/// An NSImage's pixels as straight-alpha RGBA, rows top first.
unsafe fn straight_rgba(image: *mut AnyObject) -> Option<(u32, u32, Vec<u8>)> {
    // SAFETY: CoreGraphics draws WebKit's image into a buffer owned here.
    unsafe {
        let cg: *mut c_void = msg_send![image, CGImageForProposedRect: std::ptr::null_mut::<CGRect>(), context: std::ptr::null_mut::<AnyObject>(), hints: std::ptr::null_mut::<AnyObject>()];
        if cg.is_null() { return None; }
        let (w, h) = (CGImageGetWidth(cg), CGImageGetHeight(cg));
        if w == 0 || h == 0 { return None; }
        let mut buf = vec![0u8; w * h * 4];
        let space = CGColorSpaceCreateDeviceRGB();
        // kCGImageAlphaPremultipliedLast | kCGBitmapByteOrder32Big: the only RGBA8 CG draws into.
        let ctx = CGBitmapContextCreate(buf.as_mut_ptr().cast(), w, h, 8, w * 4, space, 1 | (4 << 12));
        if !ctx.is_null() {
            CGContextDrawImage(ctx, rect(0.0, 0.0, w as f64, h as f64), cg);
            CFRelease(ctx);
        }
        CFRelease(space);
        if ctx.is_null() { return None; }
        for px in buf.chunks_exact_mut(4) {
            let a = u32::from(px[3]);
            if a > 0 && a < 255 {
                for c in &mut px[..3] { *c = ((u32::from(*c) * 255 + a / 2) / a).min(255) as u8; }
            }
        }
        Some((w as u32, h as u32, buf))
    }
}

impl Drop for WebHost {
    fn drop(&mut self) {
        for page in self.pages.drain(..) { drop_view(page.view); }
        self.hold_translucent(false);
        if let Some(host) = self.host.take() {
            let me = Retained::as_ptr(&host) as usize;
            GATES.with_borrow_mut(|g| g.retain(|(h, _)| *h != me));
            // SAFETY: removes the host this struct added, on the main thread.
            unsafe { let _: () = msg_send![&*host, removeFromSuperview]; }
        }
    }
}

/// A Metal layer kept non-opaque while web pages show through it. The surface's configuration
/// sets the layer's opacity from its alpha mode on every resize; `reapply` holds it after one.
pub(crate) mod translucency {
    use objc2::msg_send;
    use objc2::runtime::{AnyObject, Bool};

    /// Held layers, by address, and whether each was opaque before.
    static HELD: std::sync::Mutex<Vec<(usize, bool)>> = std::sync::Mutex::new(Vec::new());

    pub(crate) fn hold(layer: &AnyObject, on: bool) {
        let at = std::ptr::from_ref(layer) as usize;
        let mut held = HELD.lock().unwrap_or_else(|e| e.into_inner());
        // SAFETY: a live CAMetalLayer, on the main thread.
        unsafe {
            if on {
                if held.iter().any(|(l, _)| *l == at) { return; }
                let opaque: bool = msg_send![layer, isOpaque];
                held.push((at, opaque));
                let _: () = msg_send![layer, setOpaque: Bool::NO];
            } else if let Some(k) = held.iter().position(|(l, _)| *l == at) {
                let (_, opaque) = held.remove(k);
                let _: () = msg_send![layer, setOpaque: Bool::new(opaque)];
            }
        }
    }

    /// After the surface configured `layer`: a held layer stays non-opaque, and remembers what
    /// the configuration wanted for when it's let go.
    pub(crate) fn reapply(layer: &AnyObject) {
        let at = std::ptr::from_ref(layer) as usize;
        let mut held = HELD.lock().unwrap_or_else(|e| e.into_inner());
        let Some(entry) = held.iter_mut().find(|(l, _)| *l == at) else { return };
        // SAFETY: a live CAMetalLayer the surface just configured.
        unsafe {
            entry.1 = msg_send![layer, isOpaque];
            let _: () = msg_send![layer, setOpaque: Bool::NO];
        }
    }
}
