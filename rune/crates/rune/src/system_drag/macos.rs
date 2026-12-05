//! macOS drag watcher: global and local `NSEvent` monitors for the left button, a 40 Hz
//! main-run-loop `NSTimer` while it is held, and the drag pasteboard's `changeCount` to tell a
//! drag session from a plain mouse drag. Pointer and display geometry come from CoreGraphics,
//! whose global space is already top-left.

#![allow(unsafe_code)]

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{ClassType, MainThreadMarker, class, msg_send};
use objc2_app_kit::{NSEvent, NSPasteboard, NSPasteboardNameDrag};
use objc2_foundation::{NSObject, NSPoint, NSRect, NSString};

use super::{Effect, Signal, SystemDragEmit, SystemDragEvent, SystemDragPoint, Watch, step};

/// `NSEventMaskLeftMouseDown | NSEventMaskLeftMouseUp | NSEventMaskLeftMouseDragged`.
const MASK: u64 = (1 << 1) | (1 << 2) | (1 << 6);
const LEFT_MOUSE_DOWN: usize = 1;
const LEFT_MOUSE_UP: usize = 2;
/// Seconds between samples while the button is held.
const TICK: f64 = 1.0 / 40.0;

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGEventCreate(source: *const std::ffi::c_void) -> *const std::ffi::c_void;
    fn CGEventGetLocation(event: *const std::ffi::c_void) -> NSPoint;
    fn CGGetDisplaysWithPoint(point: NSPoint, max: u32, displays: *mut u32, count: *mut u32) -> i32;
    fn CGGetActiveDisplayList(max: u32, displays: *mut u32, count: *mut u32) -> i32;
    fn CGMainDisplayID() -> u32;
    fn CGDisplayBounds(display: u32) -> NSRect;
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFRelease(object: *const std::ffi::c_void);
}

#[link(name = "Foundation", kind = "framework")]
unsafe extern "C" {
    static NSRunLoopCommonModes: &'static NSString;
}

/// The pointer in CoreGraphics' global top-left points.
fn pointer() -> (f64, f64) {
    // SAFETY: the created event is released exactly once; a null event reads as the origin.
    unsafe {
        let event = CGEventCreate(std::ptr::null());
        if event.is_null() { return (0.0, 0.0); }
        let p = CGEventGetLocation(event);
        CFRelease(event);
        (p.x, p.y)
    }
}

fn bounds(id: u32) -> [f64; 4] {
    // SAFETY: a pure CoreGraphics query; an unknown display reads as an empty rect.
    let r = unsafe { CGDisplayBounds(id) };
    [r.origin.x, r.origin.y, r.size.width, r.size.height]
}

/// The pointer at `at` with the display under it and where the others lie.
fn locate(at: (f64, f64)) -> SystemDragPoint {
    let mut ids = [0u32; 32];
    let (mut count, mut hit, mut hits) = (0u32, 0u32, 0u32);
    // SAFETY: the buffers hold `max` entries and outlive the calls.
    let display = unsafe {
        CGGetActiveDisplayList(ids.len() as u32, ids.as_mut_ptr(), &mut count);
        if CGGetDisplaysWithPoint(NSPoint::new(at.0, at.1), 1, &mut hit, &mut hits) == 0 && hits > 0 { hit } else { CGMainDisplayID() }
    };
    let others: Vec<[f64; 4]> = ids[..(count as usize).min(ids.len())].iter().filter(|&&id| id != display).map(|&id| bounds(id)).collect();
    SystemDragPoint::new(at, Some(crate::NativeDisplayId::MacOS(display)), bounds(display), &others)
}

fn drag_change_count() -> isize {
    // SAFETY: `NSPasteboardNameDrag` is an immutable AppKit constant; `pasteboardWithName:`
    // returns the shared drag pasteboard, whose `changeCount` may be read from any thread.
    unsafe { NSPasteboard::pasteboardWithName(NSPasteboardNameDrag).changeCount() }
}

fn button_held() -> bool { NSEvent::pressedMouseButtons() & 1 != 0 }

/// The watcher's state and its timer, shared (weakly) with the monitor and timer blocks.
struct Inner {
    state: Cell<Watch>,
    timer: RefCell<Option<Retained<AnyObject>>>,
    emit: SystemDragEmit,
}

impl Inner {
    fn signal(self: &Rc<Self>, signal: Signal) {
        let mut state = self.state.get();
        let effects = step(&mut state, signal);
        self.state.set(state);
        for effect in effects {
            match effect {
                Effect::StartPolling => self.start_timer(),
                Effect::StopPolling => self.stop_timer(),
                Effect::Started { from_app } => self.send(SystemDragEvent::Started { from_app }),
                Effect::Moved(at) => self.send(SystemDragEvent::Moved(locate(at))),
                Effect::Ended => self.send(SystemDragEvent::Ended),
            }
        }
    }

    fn send(&self, event: SystemDragEvent) {
        if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| (self.emit)(event))).is_err() {
            eprintln!("rune: system drag callback panicked");
        }
    }

    fn tick(self: &Rc<Self>) {
        self.signal(Signal::Tick { held: button_held(), change: drag_change_count(), at: pointer() });
    }

    fn start_timer(self: &Rc<Self>) {
        if self.timer.borrow().is_some() { return; }
        let weak = Rc::downgrade(self);
        let block = block2::RcBlock::new(move |_timer: *mut AnyObject| {
            if let Some(inner) = weak.upgrade() { contained(|| inner.tick()); }
        });
        // SAFETY: main thread; `timerWithTimeInterval:repeats:block:` copies the block and the
        // main run loop retains the timer until `stop_timer` invalidates it. Common modes keep
        // it firing during this app's own event tracking (a menu, its own drag session).
        unsafe {
            let timer: Retained<AnyObject> = msg_send![class!(NSTimer), timerWithTimeInterval: TICK, repeats: true, block: &*block];
            let run_loop: Retained<AnyObject> = msg_send![class!(NSRunLoop), mainRunLoop];
            let _: () = msg_send![&run_loop, addTimer: &*timer, forMode: NSRunLoopCommonModes];
            *self.timer.borrow_mut() = Some(timer);
        }
    }

    fn stop_timer(&self) {
        if let Some(timer) = self.timer.borrow_mut().take() {
            // SAFETY: invalidating a scheduled timer on the main thread, where it was added.
            unsafe { let _: () = msg_send![&timer, invalidate]; }
        }
    }

    /// A monitored left-button event, from this app (`from_app`) or another.
    fn event(self: &Rc<Self>, event: *mut NSEvent, from_app: bool) {
        // SAFETY: AppKit passes a live `NSEvent` (or null) to monitor handlers on the main thread.
        let Some(event) = (unsafe { event.as_ref() }) else { return };
        match event.r#type().0 {
            LEFT_MOUSE_DOWN => self.signal(Signal::Down { change: drag_change_count(), from_app }),
            LEFT_MOUSE_UP => self.signal(Signal::Tick { held: false, change: drag_change_count(), at: pointer() }),
            _ => self.signal(Signal::Dragged { from_app }),
        }
    }
}

/// A watcher callback must not unwind into AppKit.
fn contained(body: impl FnOnce()) {
    if std::panic::catch_unwind(std::panic::AssertUnwindSafe(body)).is_err() {
        eprintln!("rune: system drag watcher panicked");
    }
}

/// Installed monitors and the polling state; removing both on drop.
pub(super) struct MacDragWatch {
    inner: Rc<Inner>,
    tokens: Vec<Retained<NSObject>>,
}

impl MacDragWatch {
    /// Installs the monitors, on the main thread only.
    pub(super) fn new(emit: SystemDragEmit) -> Option<Self> {
        MainThreadMarker::new()?;
        let inner = Rc::new(Inner { state: Cell::new(Watch::Idle { baseline: drag_change_count() }), timer: RefCell::new(None), emit });
        let weak: Weak<Inner> = Rc::downgrade(&inner);
        let global = block2::RcBlock::new(move |event: *mut NSEvent| {
            if let Some(inner) = weak.upgrade() { contained(|| inner.event(event, false)); }
        });
        let weak: Weak<Inner> = Rc::downgrade(&inner);
        let local = block2::RcBlock::new(move |event: *mut NSEvent| -> *mut NSEvent {
            if let Some(inner) = weak.upgrade() { contained(|| inner.event(event, true)); }
            event
        });
        let mut tokens = Vec::new();
        // SAFETY: main-thread AppKit calls; AppKit copies the blocks, and the returned monitor
        // tokens are removed in `drop`.
        unsafe {
            let token: Option<Retained<NSObject>> = msg_send![NSEvent::class(), addGlobalMonitorForEventsMatchingMask: MASK, handler: &*global];
            tokens.extend(token);
            let token: Option<Retained<NSObject>> = msg_send![NSEvent::class(), addLocalMonitorForEventsMatchingMask: MASK, handler: &*local];
            tokens.extend(token);
        }
        if tokens.is_empty() { return None; }
        Some(Self { inner, tokens })
    }
}

impl Drop for MacDragWatch {
    fn drop(&mut self) {
        for token in self.tokens.drain(..) {
            // SAFETY: each token came from `add{Global,Local}MonitorForEventsMatchingMask:`.
            unsafe { let _: () = msg_send![NSEvent::class(), removeMonitor: &*token]; }
        }
        self.inner.stop_timer();
    }
}
