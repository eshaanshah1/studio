//! A drop's files for a drag destination other than a window's content view (the menu-bar
//! item, `tray::macos`): the same files, file promises and image data a window takes, without
//! its per-window steps.

use super::*;

/// The pasteboard types a destination taking files registers for: files, file promises and
/// image data, not text.
pub(crate) fn file_types() -> Vec<Retained<NSString>> {
    registered_types().into_iter().filter(|t| !text::TYPES.contains(&&*t.to_string())).collect()
}

/// The operation a drag of `pb` offering `mask` gets from a destination taking files: copy or
/// generic when it carries any, else none.
pub(crate) fn takes_files(pb: &NSPasteboard, mask: usize) -> usize {
    if items(pb).is_empty() { 0 } else { operation(mask) }
}

/// Takes what `pb` drops as files: files as they are, image data written to a temporary folder
/// off the UI thread, file promises received there once their sources have written them. `sink`
/// gets every path together on the main thread: at once when there are only files, else once
/// the last piece lands (with fewer, or none, if writing some failed). Returns whether anything
/// is coming, so the drag knows whether it was taken.
///
/// # Safety
///
/// Main thread, during `performDragOperation:`, with `pb` the live drag pasteboard.
pub(crate) unsafe fn take_files(pb: &NSPasteboard, sink: Sink) -> bool {
    autoreleasepool(|_| {
        // SAFETY: the caller's contract: the main thread and the live drag pasteboard.
        let Staged { mut entries, has_images, promised } = unsafe { stage(&items(pb)) };
        if promised {
            // SAFETY: as above; `receive` hands its results to `sink` back on the main queue.
            match unsafe { receive(sink.clone(), pb, entries, has_images) } {
                Ok(()) => return true,
                Err(returned) => entries = returned,
            }
        }
        if has_images {
            let files = plain_file_paths(&entries);
            let deliver = sink.clone();
            let spawned = spawn_image_drop_with(entries, (0.0, 0.0), move |step| {
                let paths = match step { FileStep::Drop(paths, _) => paths, _ => Vec::new() };
                crate::platform::main_queue::on_main(move || deliver(paths));
            });
            if spawned { return true; }
            entries = files.into_iter().map(StagedEntry::File).collect();
        }
        let files = plain_file_paths(&entries);
        if files.is_empty() { return false; }
        sink(files);
        true
    })
}
