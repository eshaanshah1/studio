//! A hidden, borderless, transparent window made a non-activating panel (a menu-bar app's
//! shelf) shows exactly where and at the size it's put: `set_logical_position` before, after
//! and right after `show`, `place`, and `hide` then `show` all drive the panel on screen,
//! which is not the window winit made, and no order-in zoom leaves the window server's copy
//! smaller or elsewhere. Its view takes file drops, and an accessory app with only that hidden
//! window reads its displays, even while they sleep. Reads the panel's frame from AppKit and
//! from the window server (`CGWindowListCopyWindowInfo`). Opens a native window, so it only runs
//! with RUNE_GUI_TESTS=1 in a logged-in macOS GUI session.

#![allow(unsafe_code)]

pub fn main() { mac::main() }

#[cfg(target_os = "macos")]
mod mac {
    use objc2::msg_send;
    use objc2::runtime::AnyObject;
    use objc2_foundation::NSRect;
    use rune::*;
    use std::sync::{mpsc, OnceLock};
    use std::time::Duration;

    const SIDE: f32 = 116.0;

    #[link(name = "CoreGraphics", kind = "framework")]
    unsafe extern "C" {
        fn CGWindowListCopyWindowInfo(option: u32, relative_to: u32) -> *mut std::ffi::c_void;
    }

    /// This process's windows the window server has on screen: number and top-left frame.
    fn on_screen() -> Vec<(isize, [f64; 4])> {
        use objc2_foundation::NSString;
        let key = |k: &str| NSString::from_str(k);
        // SAFETY: `CGWindowListCopyWindowInfo` returns a +1 CFArray of CFDictionaries, toll-free
        // bridged to NSArray / NSDictionary, released by `Retained` on drop.
        unsafe {
            let Some(list) = objc2::rc::Retained::<AnyObject>::from_raw(CGWindowListCopyWindowInfo(1, 0).cast()) else { return Vec::new() };
            let count: usize = msg_send![&*list, count];
            let pid = std::process::id() as i64;
            (0..count).filter_map(|i| {
                let info: *mut AnyObject = msg_send![&*list, objectAtIndex: i];
                let owner: *mut AnyObject = msg_send![info, objectForKey: &*key("kCGWindowOwnerPID")];
                let owner: i64 = msg_send![owner, longLongValue];
                if owner != pid { return None; }
                let number: *mut AnyObject = msg_send![info, objectForKey: &*key("kCGWindowNumber")];
                let bounds: *mut AnyObject = msg_send![info, objectForKey: &*key("kCGWindowBounds")];
                let field = |k: &str| -> f64 { let n: *mut AnyObject = msg_send![bounds, objectForKey: &*key(k)]; msg_send![n, doubleValue] };
                Some((msg_send![number, longValue], [field("X"), field("Y"), field("Width"), field("Height")]))
            }).collect()
        }
    }
    static WINDOW: OnceLock<WindowHandle> = OnceLock::new();

    fn view(_: &(), _: &mut Cx<()>) -> El {
        el().fill(Color { r: 0.2, g: 0.3, b: 0.5, a: 1.0 }).grow(1.0)
    }

    /// What the window server shows: the view's window (the panel), in top-left global points,
    /// and whether it's on screen.
    #[derive(Debug, Clone, Copy, PartialEq)]
    struct Shown { x: f64, y: f64, w: f64, h: f64, visible: bool, number: isize }

    fn shown(window: &WindowHandle) -> Shown {
        use winit::raw_window_handle::RawWindowHandle;
        window.with_raw_handle(|raw| {
            let RawWindowHandle::AppKit(handle) = raw.as_raw() else { panic!("not AppKit") };
            let view = handle.ns_view.as_ptr().cast::<AnyObject>();
            // SAFETY: readbacks on the main thread from a live view and its window.
            unsafe {
                let panel: *mut AnyObject = msg_send![view, window];
                let is_panel: bool = msg_send![panel, isKindOfClass: objc2::class!(NSPanel)];
                assert!(is_panel, "the view lives in the panel");
                let frame: NSRect = msg_send![panel, frame];
                let visible: bool = msg_send![panel, isVisible];
                let number: isize = msg_send![panel, windowNumber];
                let screens: *mut AnyObject = msg_send![objc2::class!(NSScreen), screens];
                let main: *mut AnyObject = msg_send![screens, objectAtIndex: 0usize];
                let main_frame: NSRect = msg_send![main, frame];
                let top = main_frame.size.height - (frame.origin.y + frame.size.height);
                Shown { x: frame.origin.x, y: top, w: frame.size.width, h: frame.size.height, visible, number }
            }
        }).expect("window handle")
    }

    fn on_main<T: Send + 'static>(handle: &AppHandle<()>, f: impl FnOnce() -> T + Send + 'static) -> T {
        let (tx, rx) = mpsc::channel();
        handle.update(move |_, _| { tx.send(f()).ok(); });
        rx.recv_timeout(Duration::from_secs(5)).expect("a turn on the UI thread")
    }

    /// Whether the view living in the panel takes file drags (`El::on_drop_files`).
    fn takes_file_drops(window: &WindowHandle) -> bool {
        use winit::raw_window_handle::RawWindowHandle;
        window.with_raw_handle(|raw| {
            let RawWindowHandle::AppKit(handle) = raw.as_raw() else { panic!("not AppKit") };
            let view = handle.ns_view.as_ptr().cast::<AnyObject>();
            // SAFETY: readbacks on the main thread from a live view.
            unsafe {
                let panel: *mut AnyObject = msg_send![view, window];
                let in_panel: bool = msg_send![panel, isKindOfClass: objc2::class!(NSPanel)];
                let types: *mut AnyObject = msg_send![view, registeredDraggedTypes];
                let file_url = objc2_foundation::NSString::from_str("public.file-url");
                let has: bool = msg_send![types, containsObject: &*file_url];
                in_panel && has
            }
        }).expect("window handle")
    }

    fn settle() { std::thread::sleep(Duration::from_millis(400)); }

    /// Waits for the panel to reach the screen, then reads it at once: AppKit's order-in zoom
    /// would still have it smaller (and its frame reads as placed throughout).
    fn on_screen_now() -> Vec<(isize, [f64; 4])> {
        let start = rune::time::now();
        loop {
            let now = on_screen();
            if !now.is_empty() || start.elapsed() > Duration::from_secs(2) { return now; }
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    fn at(handle: &AppHandle<()>) -> Shown { on_main(handle, || shown(WINDOW.get().unwrap())) }

    fn assert_at(handle: &AppHandle<()>, what: &str, (x, y): (f64, f64)) {
        let got = at(handle);
        let server = on_screen();
        println!("macos_panel_frame: {what}: {got:?}, window server {server:?}");
        let want = Shown { x, y, w: SIDE as f64, h: SIDE as f64, visible: true, number: got.number };
        assert_eq!(got, want, "{what}");
        let side = SIDE as f64;
        assert_eq!(server, vec![(got.number, [x, y, side, side])], "{what}: the panel alone is on screen, where AppKit says");
    }

    pub fn main() {
        if std::env::var_os("RUNE_GUI_TESTS").is_none() {
            println!("macos_panel_frame: skipped (set RUNE_GUI_TESTS=1 in a GUI session)");
            return;
        }
        std::thread::spawn(|| { std::thread::sleep(Duration::from_secs(60)); eprintln!("timeout"); std::process::exit(2) });
        let spec = AppSpec { min_size: Some((SIDE, SIDE)), ..AppSpec::new("panel frame", (SIDE, SIDE), || (), view) };
        let options = WindowOptions { transparent: true, borderless: true, visible: false, resizable: false, min_size: Some((0.0, 0.0)), ..Default::default() }
            .macos(MacWindowOptions::default().nonactivating_panel(true).level(25).corner_radius(16.0).shadow(true));
        let (ready_tx, ready_rx) = mpsc::channel();
        let app = App::new(spec).args(Vec::new()).accessory().keep_running().configured_options(options)
            .on_ready(move |w| { WINDOW.set(w.clone()).ok(); ready_tx.send(()).ok(); });
        let handle = app.handle();
        std::thread::spawn(move || {
            let run = std::panic::catch_unwind(|| {
                ready_rx.recv_timeout(Duration::from_secs(10)).expect("window ready");
                let displays = on_main(&handle, rune::displays);
                println!("macos_panel_frame: displays {displays:?}");
                assert!(!displays.is_empty(), "an accessory app with a hidden window reads its displays");

                let window = WINDOW.get().unwrap();
                window.set_logical_position((10.0, 242.0));
                window.show();
                let first = on_screen_now();
                println!("macos_panel_frame: as it orders in: {first:?}");
                assert_eq!(first.iter().map(|w| w.1).collect::<Vec<_>>(), vec![[10.0, 242.0, SIDE as f64, SIDE as f64]], "full size where it's put as it orders in");
                settle();
                assert_at(&handle, "positioned while hidden, then shown", (10.0, 242.0));
                assert!(on_main(&handle, || takes_file_drops(WINDOW.get().unwrap())), "the panel's view takes file drops");

                window.set_logical_position((40.0, 300.0));
                settle();
                assert_at(&handle, "moved while shown", (40.0, 300.0));

                window.hide();
                settle();
                assert!(!at(&handle).visible, "hidden");
                assert_eq!(on_screen(), Vec::new(), "nothing of this app on screen while hidden");
                window.set_logical_position((60.0, 200.0));
                window.show();
                settle();
                assert_at(&handle, "moved while hidden, shown again", (60.0, 200.0));

                window.hide();
                settle();
                window.show();
                settle();
                assert_at(&handle, "hidden and shown again in place", (60.0, 200.0));

                // Transfer's dock: put it, show it, put it again straight away.
                window.hide();
                settle();
                window.set_logical_position((10.0, 242.0));
                window.show();
                window.set_logical_position((10.0, 260.0));
                settle();
                assert_at(&handle, "moved as it shows", (10.0, 260.0));

                let primary = displays.iter().find(|d| d.primary).unwrap_or(&displays[0]).clone();
                window.place(DisplayTarget::Primary, OverlayPlacement::Edge { edge: ScreenEdge::Left, margin: 10.0, align: Align::Start, inset: 0.0 });
                settle();
                let placed = at(&handle);
                println!("macos_panel_frame: placed at the left edge: {placed:?}");
                let left = primary.position.0 as f64 / primary.scale;
                assert_eq!((placed.x, placed.w, placed.h, placed.visible), (left + 10.0, SIDE as f64, SIDE as f64, true), "placed");
            });
            // Quitting may end the process inside `app.run`, so a failure exits here.
            if run.is_err() { eprintln!("macos_panel_frame failed"); std::process::exit(1) }
            println!("macos_panel_frame: ok");
            handle.quit();
        });
        app.run();
    }
}
