//! Content previews of any file (`ImageCache::thumbnail`): Quick Look on macOS, the file's own
//! pixels for images elsewhere, and the Finder icon when there's no preview.

#![allow(unsafe_code)]

use super::{Image, ImageCache, Input};
#[cfg(not(target_arch = "wasm32"))]
use super::{DecodeFailure, Decoded};

impl ImageCache {
    /// A preview of the file at `path` fitting `size_pt` points square at `scale` device pixels
    /// per point (pass the window's `Env::scale`): the first page of a PDF, a frame of a video,
    /// an image's own pixels, a document's first page, keeping the content's aspect ratio. Where
    /// there's no preview it is the file's Finder icon, as [`ImageCache::app_icon_scaled`] draws
    /// it, so the result always draws something. Ready to pass to `El::pixels` through
    /// [`Image::pixels`] like any cached image.
    ///
    /// Everything runs on the cache's decode workers, never the UI thread, and handles are shared
    /// by (path, size, scale) while alive, so this is safe to call from a view; a file that
    /// changes needs a new handle once the old ones drop.
    ///
    /// - **macOS:** `QLThumbnailGenerator` (the previews Finder shows), at most 1024 pixels a
    ///   side, waiting up to 20 seconds for a slow generator. A folder that isn't a package, and
    ///   an iCloud file not downloaded to this Mac, get the icon, so a preview never starts a
    ///   download.
    /// - **Windows and Linux:** image files (PNG, JPEG, GIF, WebP, BMP, ICO, SVG, and AVIF or
    ///   JPEG XL with their features) decode and scale like [`ImageCache::file_scaled`]; other
    ///   files get the icon.
    /// - **Web:** an error image (no file system).
    ///
    /// ```no_run
    /// use std::sync::Arc;
    /// use rune_image::ImageCache;
    ///
    /// let cache = ImageCache::new(Arc::new(|| {}));
    /// let preview = cache.thumbnail("report.pdf", 64.0, 2.0);
    /// let _pixels = preview.pixels().clone(); // El::pixels(...)
    /// ```
    pub fn thumbnail(&self, path: impl AsRef<std::path::Path>, size_pt: f32, scale: f32) -> Image {
        let path = path.as_ref().to_path_buf();
        let (nominal_px, scale_int, raster_px) = super::freedesktop::themed_icon_dims(size_pt, scale);
        let mut hash = blake3::Hasher::new();
        hash.update(b"rune-thumbnail\0");
        hash.update(path.as_os_str().as_encoded_bytes());
        hash.update(&[0]);
        hash.update(&size_pt.to_bits().to_le_bytes());
        hash.update(&scale.to_bits().to_le_bytes());
        let size = Thumb { size_pt, scale, nominal_px, scale_int, raster_px };
        self.request(*hash.finalize().as_bytes(), Input::Thumbnail(path, size))
    }
}

/// The size a thumbnail was asked for, and the icon dimensions its fallback uses.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Thumb {
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    size_pt: f32,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    scale: f32,
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    nominal_px: u32,
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    scale_int: u32,
    raster_px: u32,
}

/// The preview, else the icon.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn thumbnail_decoded(path: &std::path::Path, size: Thumb, alive: &dyn Fn() -> bool) -> Option<Result<Decoded, DecodeFailure>> {
    #[cfg(target_os = "macos")]
    if let Some((w, h, rgba)) = macos::preview(path, size.size_pt, size.scale, size.raster_px) {
        if !alive() { return None; }
        return Some(crate::mips::mip_chain(w, h, &rgba).map_err(DecodeFailure::from));
    }
    #[cfg(not(target_os = "macos"))]
    if previews_as_image(path) {
        let decoded = Input::FileScaled(path.to_path_buf(), size.raster_px, crate::ImageLimits::new()).decode(alive)?;
        if decoded.is_ok() { return Some(decoded); }
    }
    if !alive() { return None; }
    Some(crate::app_icon::app_icon_decoded(path, size.nominal_px, size.scale_int, size.raster_px))
}

/// Whether `path`'s extension names an image format the cache decodes.
#[cfg_attr(any(target_os = "macos", target_arch = "wasm32"), allow(dead_code))]
pub(crate) fn previews_as_image(path: &std::path::Path) -> bool {
    const IMAGES: [&str; 13] = ["png", "apng", "jpg", "jpeg", "gif", "webp", "bmp", "ico", "svg", "svgz", "avif", "jxl", "icns"];
    path.extension().and_then(|e| e.to_str()).is_some_and(|e| IMAGES.iter().any(|i| e.eq_ignore_ascii_case(i)))
}

#[cfg(target_os = "macos")]
mod macos {
    use std::ffi::c_void;
    use std::sync::mpsc;
    use std::time::Duration;

    use objc2::rc::{Allocated, Retained};
    use objc2::runtime::{AnyClass, AnyObject, Bool};
    use objc2::msg_send;
    use objc2_foundation::{NSSize, NSString};

    /// How long a slow generator (a large video, a network volume) gets before the icon is used.
    const WAIT: Duration = Duration::from_secs(20);
    /// `QLThumbnailGenerationRequestRepresentationTypeThumbnail`: the content preview, not the icon.
    const THUMBNAIL: usize = 1 << 2;

    #[link(name = "QuickLookThumbnailing", kind = "framework")]
    unsafe extern "C" {}

    #[link(name = "Foundation", kind = "framework")]
    unsafe extern "C" {
        static NSURLIsDirectoryKey: &'static NSString;
        static NSURLIsPackageKey: &'static NSString;
        static NSURLIsUbiquitousItemKey: &'static NSString;
        static NSURLUbiquitousItemDownloadingStatusKey: &'static NSString;
        static NSURLUbiquitousItemDownloadingStatusNotDownloaded: &'static NSString;
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct CGRect { x: f64, y: f64, w: f64, h: f64 }

    /// An opaque `CGImageRef` target, encoded as AppKit declares it (`^{CGImage=}`).
    #[repr(C)]
    struct CGImage { _opaque: [u8; 0] }
    // SAFETY: the encoding matches CoreGraphics' opaque `struct CGImage`.
    unsafe impl objc2::encode::RefEncode for CGImage {
        const ENCODING_REF: objc2::encode::Encoding = objc2::encode::Encoding::Pointer(&objc2::encode::Encoding::Struct("CGImage", &[]));
    }

    #[link(name = "CoreGraphics", kind = "framework")]
    unsafe extern "C" {
        static kCGColorSpaceSRGB: *const c_void;
        fn CGColorSpaceCreateWithName(name: *const c_void) -> *mut c_void;
        fn CGColorSpaceRelease(space: *mut c_void);
        fn CGImageGetWidth(image: *const c_void) -> usize;
        fn CGImageGetHeight(image: *const c_void) -> usize;
        fn CGBitmapContextCreate(data: *mut c_void, w: usize, h: usize, bits: usize, stride: usize, space: *mut c_void, info: u32) -> *mut c_void;
        fn CGBitmapContextGetData(context: *mut c_void) -> *mut u8;
        fn CGContextSetInterpolationQuality(context: *mut c_void, quality: i32);
        fn CGContextDrawImage(context: *mut c_void, rect: CGRect, image: *const c_void);
        fn CGContextRelease(context: *mut c_void);
    }

    /// A retained `QLThumbnailRepresentation`, handed from the generator's queue to the worker.
    struct Rep(Retained<AnyObject>);
    // SAFETY: `QLThumbnailRepresentation` is immutable once delivered; only its `CGImage` is read.
    unsafe impl Send for Rep {}

    /// A file-URL resource value as an object, or `None`.
    unsafe fn resource(url: &AnyObject, key: &NSString) -> Option<Retained<AnyObject>> {
        let mut value: *mut AnyObject = std::ptr::null_mut();
        let none: *mut *mut AnyObject = std::ptr::null_mut();
        // SAFETY: `url` is a file `NSURL`; the out-pointer is valid for the call and receives an
        // autoreleased object (or nil), retained here.
        unsafe {
            let out: *mut *mut AnyObject = &mut value;
            let ok: Bool = msg_send![url, getResourceValue: out, forKey: key, error: none];
            if !ok.as_bool() { return None; }
            Retained::retain(value)
        }
    }

    unsafe fn is_true(url: &AnyObject, key: &NSString) -> bool {
        // SAFETY: as `resource`; an `NSNumber` answers `boolValue`.
        unsafe { resource(url, key).is_some_and(|n| { let b: Bool = msg_send![&n, boolValue]; b.as_bool() }) }
    }

    /// The content preview of `path` fitting `max_px`, as straight-alpha sRGB RGBA8, or `None`
    /// for the icon instead.
    pub(super) fn preview(path: &std::path::Path, size_pt: f32, scale: f32, max_px: u32) -> Option<(u32, u32, Vec<u8>)> {
        let path = path.to_str()?;
        let (generator, request) = (AnyClass::get(c"QLThumbnailGenerator")?, AnyClass::get(c"QLThumbnailGenerationRequest")?);
        let (tx, rx) = mpsc::channel::<Option<Rep>>();
        objc2::rc::autoreleasepool(|_| {
            // SAFETY: Foundation and QuickLookThumbnailing calls with live objects; the
            // completion block owns its sender and is copied by the generator.
            unsafe {
                let url: Retained<AnyObject> = msg_send![objc2::class!(NSURL), fileURLWithPath: &*NSString::from_str(path)];
                if is_true(&url, NSURLIsDirectoryKey) && !is_true(&url, NSURLIsPackageKey) { return None; }
                if is_true(&url, NSURLIsUbiquitousItemKey)
                    && resource(&url, NSURLUbiquitousItemDownloadingStatusKey).is_some_and(|s| {
                        let same: Bool = msg_send![&s, isEqual: NSURLUbiquitousItemDownloadingStatusNotDownloaded];
                        same.as_bool()
                    })
                {
                    return None;
                }
                let side = f64::from(size_pt.max(1.0));
                let allocated: Allocated<AnyObject> = msg_send![request, alloc];
                let request: Option<Retained<AnyObject>> = msg_send![allocated, initWithFileAtURL: &*url, size: NSSize::new(side, side),
                    scale: f64::from(scale.max(1.0)), representationTypes: THUMBNAIL];
                let request = request?;
                let shared: Retained<AnyObject> = msg_send![generator, sharedGenerator];
                let block = block2::RcBlock::new(move |rep: *mut AnyObject, _error: *mut AnyObject| {
                    // The generator passes a live representation or nil (`unsafe` from the
                    // enclosing block).
                    let rep = Retained::retain(rep).map(Rep);
                    tx.send(rep).ok();
                });
                let _: () = msg_send![&shared, generateBestRepresentationForRequest: &*request, completionHandler: &*block];
                Some(())
            }
        })?;
        let rep = rx.recv_timeout(WAIT).ok()??;
        objc2::rc::autoreleasepool(|_| {
            // SAFETY: `CGImage` is owned by the retained representation, which outlives the draw.
            let image: *const CGImage = unsafe { msg_send![&rep.0, CGImage] };
            if image.is_null() { return None; }
            // SAFETY: a CoreGraphics image owned by `rep`.
            unsafe { draw(image.cast(), max_px) }
        })
    }

    /// `image` drawn to fit `max_px`, as straight-alpha sRGB RGBA8 rows from the top.
    unsafe fn draw(image: *const c_void, max_px: u32) -> Option<(u32, u32, Vec<u8>)> {
        // SAFETY: CoreGraphics calls on a live image and a context this function creates and
        // releases; the context's buffer holds `h` rows of `w * 4` bytes.
        unsafe {
            let (iw, ih) = (CGImageGetWidth(image), CGImageGetHeight(image));
            let (iw, ih) = (u32::try_from(iw).ok()?, u32::try_from(ih).ok()?);
            if iw == 0 || ih == 0 { return None; }
            let (w, h) = crate::mips::scaled_dimensions(iw, ih, max_px.max(1));
            let space = CGColorSpaceCreateWithName(kCGColorSpaceSRGB);
            if space.is_null() { return None; }
            // kCGImageAlphaPremultipliedLast | kCGBitmapByteOrder32Big: RGBA bytes in order.
            let ctx = CGBitmapContextCreate(std::ptr::null_mut(), w as usize, h as usize, 8, w as usize * 4, space, 1 | (4 << 12));
            CGColorSpaceRelease(space);
            if ctx.is_null() { return None; }
            CGContextSetInterpolationQuality(ctx, 3); // kCGInterpolationHigh
            CGContextDrawImage(ctx, CGRect { x: 0.0, y: 0.0, w: f64::from(w), h: f64::from(h) }, image);
            let data = CGBitmapContextGetData(ctx);
            let out = (!data.is_null()).then(|| {
                let bytes = std::slice::from_raw_parts(data, w as usize * h as usize * 4);
                let mut out = Vec::with_capacity(bytes.len());
                for p in bytes.as_chunks::<4>().0 {
                    let a = p[3];
                    let straight = |c: u8| if a == 0 { 0 } else { ((c as u32 * 255 + a as u32 / 2) / a as u32).min(255) as u8 };
                    out.extend_from_slice(&[straight(p[0]), straight(p[1]), straight(p[2]), a]);
                }
                (w, h, out)
            });
            CGContextRelease(ctx);
            out
        }
    }
}
