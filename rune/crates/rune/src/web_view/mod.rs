//! Web pages inline (`El::web`): a live system web view (WebKit's `WKWebView` on macOS) under the
//! window's Metal layer, seen through a hole Rune cuts where the element paints. Because the hole
//! is cut in paint order, whatever Rune draws after the element (a popup, its shadow, a scroll
//! edge) lands on top of the page, pixel for pixel. The views move in the same Core Animation
//! transaction as the drawable they belong to, so a page scrolls with the content around it.
//!
//! A window keeps at most [`MAX_LIVE_WEB_VIEWS`] pages live. Past that, the page seen least
//! recently is parked: Rune takes its snapshot, draws that as an image, and lets its web process
//! go. A parked page that comes back into view loads again behind its snapshot, which gives way
//! once the page has loaded.
//!
//! In a browser (wasm32) each page is an `<iframe>` in an overlay over the canvas, placed every
//! frame at the element's slot and cut to its clip, less what Rune paints over it. See
//! [`WebView`] for what a browser keeps from the app.
//!
//! Elsewhere (other platforms, headless runs) the element draws its snapshot, if it has one, or
//! nothing: lay out a placeholder of your own where that matters.

mod phase;
mod place;
mod scan;
#[cfg(target_os = "macos")]
pub(crate) mod macos;
#[cfg(target_arch = "wasm32")]
pub(crate) mod web;
#[cfg(test)]
mod tests;

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use crate::el::El;
use crate::pixels::Pixels;

#[cfg_attr(not(target_os = "macos"), allow(unused_imports))]
pub(crate) use scan::{Gate, WebDraw, scan};

/// The effect mark of a web element's slot. The renderer draws the hole there itself, so an
/// app's own compositor never sees it.
pub(crate) const WEB_MARK: u32 = 0xFFFF_FEB0;

/// Most pages a window keeps live at once. Past it, pages out of view are parked (their snapshot
/// drawn instead) least recently seen first; pages in view are never parked.
pub const MAX_LIVE_WEB_VIEWS: usize = 4;

/// Where a [`WebView`] stands, as the window showing it last reported.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum WebPhase {
    /// No live view: not drawn yet, drawn where Rune hosts no web views, or parked (its
    /// snapshot shows, when it has one).
    #[default]
    Parked,
    /// Its view is loading the page; Rune draws the snapshot, or nothing, until it has.
    Loading,
    /// The page shows through the element.
    Live,
}

/// A web page an element shows with [`El::web`]. Clones share one page; dropping the last clone
/// closes its view.
///
/// The page lays out at the element's size: it never scrolls itself, so give the element the
/// page's own height ([`WebView::height`]) to show all of it, and hand the app's waker to
/// [`WebView::set_waker`] so `poll` hears when that height changes. A page that fits its element
/// never takes the wheel: it goes on to Rune, so the content around the page keeps scrolling.
/// Over a taller page, the wheels it can't use do. Links the person follows open in their browser.
///
/// Rune draws the page into a hole it cuts in the window's own pass. Inside an isolated layer
/// (an ancestor's partial opacity or enter/exit fade, `El::blur`, `El::rotate`, `El::cache`)
/// there is no such pass, so there the element shows its snapshot, or nothing, and takes no
/// input. Its own opacity and fades work.
///
/// # In a browser
///
/// On the web the page is an `<iframe>` over the canvas, at the element's rect, following its
/// scroll and layout each frame, and cut to its clip and around what Rune paints over it. The
/// frame takes the pointer and the wheel over it, even over a page that fits its element. A
/// browser keeps more of a cross-origin page (another origin, or a sandboxed one) to itself:
///
/// - no snapshot: a parked page draws nothing until it loads again, and [`WebPhase::Loading`]
///   shows nothing;
/// - no height of its own: the page posts it to its parent as MCP Apps'
///   `{"jsonrpc":"2.0","method":"ui/notifications/size-changed","params":{"height":…}}`,
///   which Rune reads as [`WebView::height`]. A same-origin page needs nothing: Rune measures it;
/// - no scripts: [`WebView::run_script`] runs only in a same-origin page. Use
///   [`WebView::post_message`] to talk to any page;
/// - no links: a link a cross-origin page follows loads in its frame, unless the page asks with
///   MCP Apps' `ui/open-link` request, which opens it in a tab of its own (a same-origin page's
///   links open so by themselves);
/// - appearance is the frame's CSS `color-scheme`, which browsers hand the page to varying degrees;
/// - `file://` addresses don't load from an `http(s)` page.
///
/// ```no_run
/// use rune::{WebView, el};
///
/// let page = WebView::url("https://example.com/report.html");
/// page.set_dark(true);
/// let height = page.height().unwrap_or(360.0);
/// let view = el().w_full().h(height).web(&page);
/// # let _ = view;
/// ```
#[derive(Clone)]
pub struct WebView {
    pub(crate) shared: Rc<Shared>,
}

impl std::fmt::Debug for WebView {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WebView")
            .field("url", &*self.shared.url.borrow())
            .field("height", &self.shared.height.get())
            .field("phase", &self.shared.phase.get())
            .finish_non_exhaustive()
    }
}

impl PartialEq for WebView {
    fn eq(&self, other: &Self) -> bool { Rc::ptr_eq(&self.shared, &other.shared) }
}

/// What a page's handle and its window's host share.
pub(crate) struct Shared {
    pub(crate) id: u32,
    pub(crate) url: RefCell<String>,
    pub(crate) height: Cell<Option<f32>>,
    pub(crate) dark: Cell<Option<bool>>,
    /// What the page is drawn on, where it doesn't paint (`None`: what is behind the window).
    pub(crate) background: Cell<Option<crate::Color>>,
    /// What the element draws while the page isn't live: its last snapshot, or empty.
    pub(crate) snapshot: Pixels,
    pub(crate) pending: RefCell<Pending>,
    pub(crate) waker: RefCell<Option<crate::Waker>>,
    pub(crate) phase: Cell<WebPhase>,
}

/// Requests the window's host applies to the page's view at its next frame.
#[derive(Default)]
pub(crate) struct Pending {
    /// The URL changed: load it.
    pub(crate) load: bool,
    pub(crate) reload: bool,
    /// The appearance changed.
    pub(crate) appearance: bool,
    /// The background changed.
    pub(crate) background: bool,
    pub(crate) scripts: Vec<String>,
    /// JSON for the page's `window.postMessage`.
    pub(crate) messages: Vec<String>,
}

thread_local! {
    /// Every page made on this thread, for the window hosts that show them.
    static PAGES: RefCell<Vec<Weak<Shared>>> = const { RefCell::new(Vec::new()) };
    static NEXT: Cell<u32> = const { Cell::new(1) };
}

/// Whether any page exists on this thread.
#[cfg_attr(not(any(test, target_os = "macos", target_arch = "wasm32")), allow(dead_code))]
pub(crate) fn any() -> bool { PAGES.with_borrow(|pages| pages.iter().any(|p| p.strong_count() > 0)) }

/// The page with `id`, while a handle to it lives.
#[cfg_attr(not(any(test, target_os = "macos", target_arch = "wasm32")), allow(dead_code))]
pub(crate) fn find(id: u32) -> Option<Rc<Shared>> {
    PAGES.with_borrow_mut(|pages| {
        pages.retain(|p| p.strong_count() > 0);
        pages.iter().filter_map(Weak::upgrade).find(|p| p.id == id)
    })
}

impl WebView {
    /// A page at `url`: `http(s)://`, or `file://` (which may read the file's folder).
    pub fn url(url: impl Into<String>) -> Self {
        let id = NEXT.with(|n| {
            let id = n.get();
            // Ids travel in an effect slot's payload as exact floats.
            n.set(if id >= (1 << 24) - 1 { 1 } else { id + 1 });
            id
        });
        let shared = Rc::new(Shared {
            id,
            url: RefCell::new(url.into()),
            height: Cell::new(None),
            dark: Cell::new(None),
            background: Cell::new(None),
            snapshot: Pixels::new(),
            pending: RefCell::new(Pending::default()),
            waker: RefCell::new(None),
            phase: Cell::new(WebPhase::Parked),
        });
        PAGES.with_borrow_mut(|pages| pages.push(Rc::downgrade(&shared)));
        WebView { shared }
    }

    /// The page's address: the one it was made with or last [loaded](Self::load).
    pub fn address(&self) -> String { self.shared.url.borrow().clone() }

    /// Loads `url` in place of the page.
    pub fn load(&self, url: impl Into<String>) {
        *self.shared.url.borrow_mut() = url.into();
        self.shared.pending.borrow_mut().load = true;
        self.wake();
    }

    /// Loads the page again.
    pub fn reload(&self) {
        self.shared.pending.borrow_mut().reload = true;
        self.wake();
    }

    /// The page's content height in points, as it last reported it laid out at the element's
    /// width, or `None` before it has.
    pub fn height(&self) -> Option<f32> { self.shared.height.get() }

    /// Draws the page in the dark appearance (`Some(true)`), the light one (`Some(false)`), or
    /// the window's (`None`, the default): what `prefers-color-scheme` reads and the colours of
    /// its controls.
    pub fn set_appearance(&self, dark: Option<bool>) {
        if self.shared.dark.replace(dark) != dark {
            self.shared.pending.borrow_mut().appearance = true;
            self.wake();
        }
    }

    /// [`set_appearance`](Self::set_appearance) with a fixed appearance.
    pub fn set_dark(&self, dark: bool) { self.set_appearance(Some(dark)); }

    /// Draws the page on `color` where it paints nothing itself (a page whose own background is
    /// transparent). Without one, what shows there is whatever is behind the window: give a page
    /// the colour Rune draws around it.
    pub fn set_background(&self, color: crate::Color) {
        if self.shared.background.replace(Some(color)) != Some(color) {
            self.shared.pending.borrow_mut().background = true;
            self.wake();
        }
    }

    /// Runs `script` in the page once its view exists, without waiting for a result. A parked
    /// page that loads again doesn't run it again.
    pub fn run_script(&self, script: impl Into<String>) {
        self.shared.pending.borrow_mut().scripts.push(script.into());
        self.wake();
    }

    /// Posts `json` to the page's window, as `window.postMessage(json, '*')` run in the page
    /// would, once its view exists; text that isn't JSON goes as a string. Unlike
    /// [`run_script`](Self::run_script), this reaches a cross-origin page in a browser too.
    pub fn post_message(&self, json: impl Into<String>) {
        self.shared.pending.borrow_mut().messages.push(json.into());
        self.wake();
    }

    /// Called when the page's height changes (and when it first reports one), so `poll` can lay
    /// its element out again. Hand it the app's `setup` waker.
    pub fn set_waker(&self, waker: crate::Waker) { *self.shared.waker.borrow_mut() = Some(waker); }

    /// Where the page stands in the window showing it.
    pub fn phase(&self) -> WebPhase { self.shared.phase.get() }

    /// What the element draws while the page isn't live: its last snapshot, or nothing yet.
    pub fn snapshot(&self) -> &Pixels { &self.shared.snapshot }

    /// Gets a frame drawn in the window showing the page, which applies what changed.
    fn wake(&self) {
        #[cfg(target_os = "macos")]
        macos::wake(self.shared.id);
        #[cfg(target_arch = "wasm32")]
        web::wake(self.shared.id);
    }
}

impl Shared {
    /// The page reported its height: tell the app when it changed.
    #[cfg_attr(not(any(test, target_os = "macos", target_arch = "wasm32")), allow(dead_code))]
    pub(crate) fn heard_height(&self, height: f32) {
        if !height.is_finite() || height <= 0.0 || self.height.get() == Some(height) { return; }
        self.height.set(Some(height));
        let waker = self.waker.borrow().clone();
        if let Some(waker) = waker { waker(); }
    }
}

/// The script that posts `json` to the page's own window: parsed, or as text when it isn't JSON.
#[cfg_attr(not(any(test, target_os = "macos")), allow(dead_code))]
pub(crate) fn message_script(json: &str) -> String {
    let text = serde_json::to_string(json).unwrap_or_else(|_| "\"\"".into());
    format!("(function(t){{var m;try{{m=JSON.parse(t);}}catch(e){{m=t;}}window.postMessage(m,'*');}})({text});")
}

impl El {
    /// Shows `page` in this element, laid out at the element's size. See [`WebView`] for how it
    /// draws, where it can't, and what it costs. Give the element both its width and height.
    pub fn web(self, page: &WebView) -> Self {
        self.effect(WEB_MARK)
            .effect_applies_opacity(true)
            .effect_data([page.shared.id as f32, 0.0, 0.0, 0.0])
            .pixels_fit(&page.shared.snapshot, crate::SurfaceFit::Fill)
    }
}
