use super::*;
use crate::platform::macos::test_pasteboard::{Board, unique};
use objc2::{AnyThread, DefinedClass, MainThreadMarker, define_class};
use objc2_foundation::{NSObject, NSString};
use std::path::PathBuf;
use std::sync::Mutex;

struct FakeDragIvars {
    pasteboard: Retained<NSPasteboard>,
    mask: usize,
}

define_class!(
    /// Stands in for AppKit's `NSDraggingInfo`: a pasteboard and the source's operations.
    #[unsafe(super(NSObject))]
    #[name = "RuneTrayFakeDrag"]
    #[ivars = FakeDragIvars]
    struct FakeDrag;

    impl FakeDrag {
        #[unsafe(method(draggingPasteboard))]
        fn dragging_pasteboard(&self) -> *mut NSPasteboard { Retained::as_ptr(&self.ivars().pasteboard).cast_mut() }
        #[unsafe(method(draggingSourceOperationMask))]
        fn dragging_mask(&self) -> usize { self.ivars().mask }
    }
);

/// A drag of one item holding `value` as `kind`, offering `mask` (1 copy, 0 nothing: this app's
/// own drag-out), with its pasteboard. None without a pasteboard server.
fn drag(kind: &str, value: &str, mask: usize) -> Option<(Board, Retained<FakeDrag>)> {
    let board = unique()?;
    board.clearContents();
    assert!(board.setString_forType(&NSString::from_str(value), &NSString::from_str(kind)));
    let this = FakeDrag::alloc().set_ivars(FakeDragIvars { pasteboard: (*board).retain(), mask });
    // SAFETY: `-[NSObject init]` on a freshly allocated instance with its ivars set.
    Some((board, unsafe { msg_send![super(this), init] }))
}

type Events = Arc<Mutex<Vec<TrayEvent>>>;

fn button(mtm: MainThreadMarker) -> (Retained<NSStatusBarButton>, Drops, Events) {
    let button = NSStatusBarButton::new(mtm);
    let events: Events = Arc::default();
    let sink = events.clone();
    let drops = install(&button, u64::MAX, Arc::new(move |event| sink.lock().unwrap().push(event))).expect("the button takes drops");
    (button, drops, events)
}

fn entered(button: &NSStatusBarButton, drag: &FakeDrag) -> usize {
    // SAFETY: the subclass's `draggingEntered:` with an object answering what it asks.
    unsafe { msg_send![button, draggingEntered: drag] }
}

fn performed(button: &NSStatusBarButton, drag: &FakeDrag) -> bool {
    // SAFETY: as `entered`, for `prepareForDragOperation:` then `performDragOperation:`.
    unsafe {
        let prepared: Bool = msg_send![button, prepareForDragOperation: drag];
        let performed: Bool = msg_send![button, performDragOperation: drag];
        prepared.as_bool() && performed.as_bool()
    }
}

#[test]
fn a_file_dropped_on_the_item_reaches_its_handler() { crate::testing::on_main(); }

fn a_file_dropped_on_the_item_reaches_its_handler_on_main(mtm: MainThreadMarker) {
    let Some((_board, file)) = drag("public.file-url", "file:///tmp/Report%20Final.pdf", 1) else { return };
    let (button, drops, events) = button(mtm);
    assert_eq!(entered(&button, &file), 1, "a drag carrying a file is taken, as a copy");
    // SAFETY: `draggingUpdated:` with the same stand-in.
    let again: usize = unsafe { msg_send![&*button, draggingUpdated: &*file] };
    assert_eq!(again, 1, "and keeps being taken while it moves over the item");
    assert!(performed(&button, &file));
    assert_eq!(*events.lock().unwrap(), vec![
        TrayEvent::DropHover(true),
        TrayEvent::DropHover(false),
        TrayEvent::DropFiles(vec![PathBuf::from("/tmp/Report Final.pdf")]),
    ]);
    drop(drops);
}

#[test]
fn text_and_this_apps_own_drags_are_refused() { crate::testing::on_main(); }

fn text_and_this_apps_own_drags_are_refused_on_main(mtm: MainThreadMarker) {
    let Some((_text_board, text)) = drag("public.utf8-plain-text", "hello", 1) else { return };
    let Some((_own_board, own)) = drag("public.file-url", "file:///tmp/a.txt", 0) else { return };
    let (button, drops, events) = button(mtm);
    for refused in [&text, &own] {
        assert_eq!(entered(&button, refused), 0);
        assert!(!performed(&button, refused));
    }
    assert!(events.lock().unwrap().is_empty(), "{:?}", events.lock().unwrap());

    // A drag that leaves without dropping ends its hover.
    let Some((_file_board, file)) = drag("public.file-url", "file:///tmp/a.txt", 1) else { return };
    entered(&button, &file);
    // SAFETY: `draggingExited:` with the stand-in.
    let _: () = unsafe { msg_send![&*button, draggingExited: &*file] };
    assert_eq!(*events.lock().unwrap(), vec![TrayEvent::DropHover(true), TrayEvent::DropHover(false)]);

    // Once the item goes, the button stops taking drags.
    drop(drops);
    assert_eq!(entered(&button, &file), 0);
}

crate::testing::register_main_thread_tests! {
    a_file_dropped_on_the_item_reaches_its_handler => a_file_dropped_on_the_item_reaches_its_handler_on_main,
    text_and_this_apps_own_drags_are_refused => text_and_this_apps_own_drags_are_refused_on_main,
}
