//! [`FilePromise`]: a file a drag hands over by name and writes only once the drop target asks
//! for it (macOS `NSFilePromiseProvider`).

use std::path::{Path, PathBuf};
use std::sync::Arc;

/// What [`FilePromise::new`] runs to write the file.
type WriteFn = Arc<dyn Fn(&Path) -> std::io::Result<()> + Send + Sync>;
/// What [`FilePromise::on_result`] runs once the write ends.
type ResultFn = Arc<dyn Fn(Result<PathBuf, String>) + Send + Sync>;

/// A file a drag promises rather than carries: the drop target sees a file named
/// [`name`](FilePromise::name) at once, and only when it accepts the drop does the promise's
/// writer run, on a background queue, to put the file where the target chose. For something
/// that isn't on disk yet (still downloading, rendered on demand, fetched from a server), so a
/// drag needn't wait for it. Add it to a drag with [`DragItem::promise`](crate::DragItem::promise),
/// beside real [`DragItem::file`](crate::DragItem::file)s if the drag carries both.
///
/// ```
/// # use rune::{DragItem, FilePromise};
/// let promise = FilePromise::new("Report.pdf", |dest| std::fs::write(dest, b"%PDF-1.7"))
///     .uti("com.adobe.pdf")
///     .on_result(|result| if let Err(why) = result { eprintln!("not delivered: {why}") });
/// let item = DragItem::new().file("/tmp/notes.txt").promise(promise);
/// assert_eq!(item.promises()[0].name(), "Report.pdf");
/// ```
///
/// macOS only (`NSFilePromiseProvider`, which Finder, Mail and most document apps take); other
/// platforms ignore promises. Two things for the writer:
///
/// - It runs on a background queue (several promises' writers at once), never the UI thread,
///   and may block for as long as it needs (waiting for a download to finish, say): the drop
///   target shows its own progress meanwhile. Write the whole file to the path it gets, which is in
///   the folder the target chose and named [`name`](FilePromise::name) (or that name numbered
///   if it's taken there); return an error if it can't, and the target is told the file isn't
///   coming.
/// - It runs once per drop that asks for it, which may be after the drag's
///   [`El::on_drag_end`](crate::El::on_drag_end) and never if the drop is refused. A drop on
///   this app's own windows (with [`DragItem::within_app`](crate::DragItem::within_app))
///   receives the promise like any target does, into a temporary folder.
#[derive(Clone)]
pub struct FilePromise {
    name: String,
    uti: Option<String>,
    write: WriteFn,
    on_result: Option<ResultFn>,
}

impl FilePromise {
    /// A promise of a file called `name` (with its extension: `"Clip.mov"`), written by
    /// `write` to the path it's given once a drop target accepts it.
    pub fn new(name: impl Into<String>, write: impl Fn(&Path) -> std::io::Result<()> + Send + Sync + 'static) -> Self {
        Self { name: name.into(), uti: None, write: Arc::new(write), on_result: None }
    }

    /// The file's Uniform Type Identifier (`"public.jpeg"`, `"com.adobe.pdf"`), which tells the
    /// target what kind of file it will get before it's written. Without one it's worked out
    /// from the name's extension, else `public.data`.
    pub fn uti(mut self, uti: impl Into<String>) -> Self {
        self.uti = Some(uti.into());
        self
    }

    /// Runs `f` on the UI thread once the writer returns: `Ok` with the file's path, or `Err`
    /// with why it wasn't written. Hand the result to the app with
    /// [`AppHandle::update`](crate::AppHandle::update), say to take a delivered item off a
    /// shelf.
    pub fn on_result(mut self, f: impl Fn(Result<PathBuf, String>) + Send + Sync + 'static) -> Self {
        self.on_result = Some(Arc::new(f));
        self
    }

    /// The promised file's name.
    pub fn name(&self) -> &str { &self.name }

    /// The type set with [`FilePromise::uti`], if any.
    pub fn type_identifier(&self) -> Option<&str> { self.uti.as_deref() }

    /// The name the file is written under: no path separators or NULs, never empty or a dot
    /// name, so a promise can't be steered out of the folder the target chose.
    #[cfg_attr(not(any(test, target_os = "macos")), allow(dead_code))]
    pub(crate) fn file_name(&self) -> String {
        let name: String = self.name.chars().map(|c| if matches!(c, '/' | ':' | '\\' | '\0') { '-' } else { c }).collect();
        let name = name.trim();
        if name.is_empty() || name.chars().all(|c| c == '.') { "Untitled".into() } else { name.into() }
    }

    /// Runs the writer for `dest`, turning a panic into an error, and reports the result.
    #[cfg_attr(not(any(test, target_os = "macos")), allow(dead_code))]
    pub(crate) fn write_to(&self, dest: &Path) -> Result<(), String> {
        let written = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| (self.write)(dest)));
        match written {
            Ok(Ok(())) => Ok(()),
            Ok(Err(e)) => Err(e.to_string()),
            Err(_) => Err(format!("writing {} panicked", self.name)),
        }
    }

    /// The [`FilePromise::on_result`] callback, if any.
    #[cfg_attr(not(any(test, target_os = "macos")), allow(dead_code))]
    pub(crate) fn result_sink(&self) -> Option<ResultFn> { self.on_result.clone() }
}

impl std::fmt::Debug for FilePromise {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FilePromise").field("name", &self.name).field("uti", &self.uti).finish_non_exhaustive()
    }
}

/// Promises compare equal when they name the same file and share one writer and result
/// callback (clones of one promise).
impl PartialEq for FilePromise {
    fn eq(&self, other: &Self) -> bool {
        let same_result = match (&self.on_result, &other.on_result) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (None, None) => true,
            _ => false,
        };
        self.name == other.name && self.uti == other.uti && Arc::ptr_eq(&self.write, &other.write) && same_result
    }
}
