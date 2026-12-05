//! `NSFilePromiseProvider`s for a drag's [`FilePromise`]s. Each provider's delegate holds the
//! promise and is kept alive by the provider's `userInfo` (the provider only holds its delegate
//! weakly), so it lives exactly as long as the drag pasteboard keeps the provider.

#![allow(unsafe_code)]

use std::path::PathBuf;
use std::sync::OnceLock;

use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject, NSObjectProtocol, ProtocolObject};
use objc2::{AnyThread, DefinedClass, Message, define_class, msg_send};
use objc2_app_kit::{NSFilePromiseProvider, NSFilePromiseProviderDelegate};
use objc2_foundation::{NSDictionary, NSError, NSLocalizedDescriptionKey, NSObject, NSOperationQueue, NSQualityOfService, NSString, NSURL};

use super::FilePromise;

struct Ivars {
    promise: FilePromise,
}

define_class!(
    // Called on the main thread for the name and on `queue()` for the write.
    #[unsafe(super(NSObject))]
    #[name = "RuneFilePromiseDelegate"]
    #[ivars = Ivars]
    struct Delegate;

    // SAFETY: `Delegate` inherits from `NSObject`, which implements `NSObjectProtocol`.
    unsafe impl NSObjectProtocol for Delegate {}

    // SAFETY: each method matches AppKit's `NSFilePromiseProviderDelegate` selector ABI; the
    // ivars are `Send + Sync`, so the write may run on any thread.
    unsafe impl NSFilePromiseProviderDelegate for Delegate {
        #[unsafe(method_id(filePromiseProvider:fileNameForType:))]
        fn file_name(&self, _provider: &NSFilePromiseProvider, _file_type: &NSString) -> Retained<NSString> {
            NSString::from_str(&self.ivars().promise.file_name())
        }

        #[unsafe(method(filePromiseProvider:writePromiseToURL:completionHandler:))]
        fn write(&self, _provider: &NSFilePromiseProvider, url: &NSURL, done: &block2::DynBlock<dyn Fn(*mut NSError)>) {
            // The pasteboard may let go of the provider (and so this) during a long write.
            let _keep = self.retain();
            let promise = &self.ivars().promise;
            let path = url.path().map(|p| PathBuf::from(p.to_string()));
            let result = match path {
                Some(path) => promise.write_to(&path).map(|()| path),
                None => Err(format!("{} has no file path to write to", promise.name())),
            };
            let error = result.as_ref().err().map(|why| error(why));
            let error_ptr = error.as_ref().map_or(std::ptr::null_mut(), |e| Retained::as_ptr(e).cast_mut());
            if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| done.call((error_ptr,)))).is_err() {
                eprintln!("rune: file promise completion panicked");
            }
            if let Some(sink) = promise.result_sink() {
                crate::platform::main_queue::on_main(move || {
                    if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| sink(result))).is_err() {
                        eprintln!("rune: file promise result callback panicked");
                    }
                });
            }
        }

        #[unsafe(method_id(operationQueueForFilePromiseProvider:))]
        fn operation_queue(&self, _provider: &NSFilePromiseProvider) -> Retained<NSOperationQueue> {
            queue().clone()
        }
    }
);

/// The queue promise writes run on: concurrent, so a write that waits doesn't hold up another.
fn queue() -> &'static Retained<NSOperationQueue> {
    static QUEUE: OnceLock<Retained<NSOperationQueue>> = OnceLock::new();
    QUEUE.get_or_init(|| {
        let queue = NSOperationQueue::new();
        queue.setQualityOfService(NSQualityOfService::UserInitiated);
        queue.setName(Some(&NSString::from_str("Rune file promises")));
        queue
    })
}

/// An `NSError` whose description is `why`, for the drop target.
fn error(why: &str) -> Retained<NSError> {
    // SAFETY: `NSLocalizedDescriptionKey` is an immutable Foundation constant.
    let key = unsafe { NSLocalizedDescriptionKey };
    let message = NSString::from_str(why);
    let info = NSDictionary::<NSString, AnyObject>::from_slices(&[key], &[&*message as &AnyObject]);
    // SAFETY: `NSCocoaErrorDomain`-style error with a string-keyed user info dictionary.
    unsafe { NSError::errorWithDomain_code_userInfo(&NSString::from_str("dev.rune.file-promise"), 1, Some(&info)) }
}

/// The type a promise declares: its own, else its name's extension's, else `public.data`.
fn file_type(promise: &FilePromise) -> Retained<NSString> {
    if let Some(uti) = promise.type_identifier().filter(|u| !u.is_empty()) {
        return NSString::from_str(uti);
    }
    let ext = std::path::Path::new(&promise.file_name()).extension().and_then(|e| e.to_str()).map(str::to_owned);
    ext.and_then(|ext| uti_for_extension(&ext)).unwrap_or_else(|| NSString::from_str("public.data"))
}

fn uti_for_extension(ext: &str) -> Option<Retained<NSString>> {
    let cls = AnyClass::get(c"UTType")?;
    // SAFETY: `+[UTType typeWithFilenameExtension:]` returns a `UTType` or nil, and
    // `identifier` an `NSString`.
    unsafe {
        let ut: Option<Retained<AnyObject>> = msg_send![cls, typeWithFilenameExtension: &*NSString::from_str(ext)];
        let id: Retained<NSString> = msg_send![&ut?, identifier];
        (id.length() > 0).then_some(id)
    }
}

/// A pasteboard writer for `promise`, on the main thread (where drags start).
pub(super) fn provider(promise: &FilePromise) -> Retained<NSFilePromiseProvider> {
    let file_type = file_type(promise);
    let delegate = Delegate::alloc().set_ivars(Ivars { promise: promise.clone() });
    // SAFETY: NSObject initialization immediately following `set_ivars`.
    let delegate: Retained<Delegate> = unsafe { msg_send![super(delegate), init] };
    let provider = NSFilePromiseProvider::initWithFileType_delegate(NSFilePromiseProvider::alloc(), &file_type, ProtocolObject::from_ref(&*delegate));
    // SAFETY: `userInfo` is a strong, untyped property AppKit never reads; it owns the delegate,
    // which holds no reference back to the provider.
    unsafe { provider.setUserInfo(Some(&delegate)) };
    provider
}

#[cfg(test)]
#[path = "macos_promise_tests.rs"]
mod tests;
