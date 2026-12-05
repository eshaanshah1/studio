//! Drops onto the menu-bar item, on macOS (`TraySpec::accept_file_drops`). The status item's
//! button becomes a drag destination, a per-instance subclass like a window's content view in
//! `platform::macos::drop`, whose reading of a drag it shares: files, file promises and image
//! data arrive as paths in one `TrayEvent::DropFiles`. A drag from this app's own windows is
//! refused unless it offers itself to the app (`DragItem::within_app`), as a window refuses it.

#![allow(unsafe_code)]

use std::{cell::RefCell, collections::HashMap, sync::Arc};

use objc2::{
    Message, msg_send,
    rc::{Retained, autoreleasepool},
    runtime::{AnyClass, AnyObject, Bool, ClassBuilder, Sel},
    sel,
};
use objc2_app_kit::{NSPasteboard, NSStatusBarButton};
use objc2_foundation::NSArray;

use super::{Handler, TrayEvent, apply_highlighted, dispatch_event};
use crate::platform::macos::drop::{Sink, file_types, take_files, takes_files};
use crate::platform::macos::{has_subclass, kvo_observed};

struct Target {
    id: u64,
    on_event: Handler,
    /// The operation a drag over the button gets, while one it takes is over it.
    over: usize,
}

thread_local! {
    /// Each drop-taking button's item and handler, by the button's address.
    static TARGETS: RefCell<HashMap<usize, Target>> = RefCell::default();
}

/// Keeps a status item's button taking drops; dropped (on the main thread, with the item), it
/// stops.
pub(super) struct Drops {
    button: Retained<NSStatusBarButton>,
}

impl Drop for Drops {
    fn drop(&mut self) {
        TARGETS.try_with(|t| t.borrow_mut().remove(&key(&self.button))).ok();
        self.button.unregisterDraggedTypes();
    }
}

/// Makes `button` (status item `id`'s) take drops of files, sending them to `on_event`. None
/// when something else already subclasses it with KVO. Main thread only.
pub(super) fn install(button: &NSStatusBarButton, id: u64, on_event: Handler) -> Option<Drops> {
    // SAFETY: main thread (status items are made there), on the item's live button.
    if !unsafe { subclass(button) } {
        return None;
    }
    button.registerForDraggedTypes(&NSArray::from_retained_slice(&file_types()));
    TARGETS.with(|t| t.borrow_mut().insert(key(button), Target { id, on_event, over: 0 }));
    Some(Drops { button: button.retain() })
}

/// Installs the `RuneTrayDrops_` subclass on `button` unless already present. False when it is
/// observed with KVO, so Rune never places a subclass above KVO's.
unsafe fn subclass(button: &AnyObject) -> bool {
    if has_subclass(button, b"RuneTrayDrops_") {
        return true;
    }
    // SAFETY: the caller's live button, on the main thread.
    if unsafe { kvo_observed(button) } {
        return false;
    }
    let base = button.class();
    let Ok(name) = std::ffi::CString::new(format!("RuneTrayDrops_{}", base.name().to_string_lossy())) else { return false };
    let class = match ClassBuilder::new(&name, base) {
        Some(mut b) => {
            // SAFETY: each signature matches NSDraggingDestination's methods on NSView.
            unsafe {
                b.add_method(sel!(draggingEntered:), entered as unsafe extern "C" fn(_, _, _) -> _);
                b.add_method(sel!(draggingUpdated:), updated as unsafe extern "C" fn(_, _, _) -> _);
                b.add_method(sel!(draggingExited:), exited as unsafe extern "C" fn(_, _, _));
                b.add_method(sel!(prepareForDragOperation:), prepare as unsafe extern "C" fn(_, _, _) -> _);
                b.add_method(sel!(performDragOperation:), perform as unsafe extern "C" fn(_, _, _) -> _);
            }
            b.register()
        }
        None => match AnyClass::get(&name) {
            Some(c) => c,
            None => return false,
        },
    };
    // SAFETY: only this instance's class changes, to a subclass without ivars.
    unsafe { AnyObject::set_class(button, class) };
    true
}

fn key(button: &AnyObject) -> usize { button as *const AnyObject as usize }

/// Runs an AppKit drag callback's body; a panic answers `refused` rather than unwinding into
/// AppKit.
fn contained<T>(refused: T, body: impl FnOnce() -> T) -> T {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(body)).unwrap_or_else(|_| {
        eprintln!("rune: tray drop callback panicked");
        refused
    })
}

/// Marks a drag as over `button` with `operation`, or gone with 0, and returns the operation
/// it gets: none once the item has gone. On a change the button highlights (or goes back to
/// what the app set) and the app hears `TrayEvent::DropHover`.
fn hover(button: &AnyObject, operation: usize) -> usize {
    let changed = TARGETS.with(|t| {
        let mut targets = t.borrow_mut();
        let target = targets.get_mut(&key(button))?;
        let was = std::mem::replace(&mut target.over, operation);
        Some(((was != 0) != (operation != 0)).then(|| (target.id, target.on_event.clone())))
    });
    let Some(changed) = changed else { return 0 };
    let Some((id, on_event)) = changed else { return operation };
    if operation != 0 {
        // SAFETY: `button` is the live status bar button AppKit is calling, on the main thread.
        let _: () = unsafe { msg_send![button, highlight: true] };
    } else {
        apply_highlighted(id);
    }
    dispatch_event(&on_event, TrayEvent::DropHover(operation != 0));
    operation
}

fn over(button: &AnyObject) -> usize {
    TARGETS.with(|t| t.borrow().get(&key(button)).map_or(0, |t| t.over))
}

unsafe fn pasteboard(info: &AnyObject) -> Retained<NSPasteboard> {
    // SAFETY: `info` is a live `NSDraggingInfo` from AppKit on the main thread.
    unsafe { msg_send![info, draggingPasteboard] }
}

unsafe extern "C" fn entered(this: &AnyObject, _: Sel, info: &AnyObject) -> usize {
    contained(0, || {
        autoreleasepool(|_| {
            // SAFETY: AppKit calls `-draggingEntered:` on the main thread with a live `NSDraggingInfo`.
            let (mask, pb): (usize, _) = unsafe { (msg_send![info, draggingSourceOperationMask], pasteboard(info)) };
            hover(this, takes_files(&pb, mask))
        })
    })
}

unsafe extern "C" fn updated(this: &AnyObject, _: Sel, _info: &AnyObject) -> usize {
    contained(0, || over(this))
}

unsafe extern "C" fn exited(this: &AnyObject, _: Sel, _info: *mut AnyObject) {
    contained((), || { hover(this, 0); });
}

unsafe extern "C" fn prepare(this: &AnyObject, _: Sel, _info: &AnyObject) -> Bool {
    contained(Bool::NO, || Bool::new(over(this) != 0))
}

unsafe extern "C" fn perform(this: &AnyObject, _: Sel, info: &AnyObject) -> Bool {
    contained(Bool::NO, || {
        let on_event = TARGETS.with(|t| t.borrow().get(&key(this)).map(|t| t.on_event.clone()));
        let Some(on_event) = on_event else { return Bool::NO };
        hover(this, 0);
        let sink: Sink = Arc::new(move |paths| {
            if !paths.is_empty() {
                dispatch_event(&on_event, TrayEvent::DropFiles(paths));
            }
        });
        // SAFETY: AppKit calls `-performDragOperation:` on the main thread with a live
        // `NSDraggingInfo`, whose pasteboard is live for the call.
        Bool::new(unsafe { take_files(&pasteboard(info), sink) })
    })
}

#[cfg(test)]
#[path = "macos_drop_tests.rs"]
mod tests;
