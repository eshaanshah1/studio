//! H.264 on macOS: a VideoToolbox decompression session per pair of parameter sets, decoding
//! synchronously into BGRA pixel buffers.

#![allow(unsafe_code)]

use std::ffi::c_void;
use std::ptr::{NonNull, null, null_mut};

use objc2_core_foundation::{CFDictionary, CFNumber, CFRetained, CFString, CFType};
use objc2_core_media::{CMBlockBuffer, CMFormatDescription, CMSampleBuffer, CMTime, CMVideoFormatDescriptionCreateFromH264ParameterSets, kCMBlockBufferAssureMemoryNowFlag};
use objc2_core_video::{
    CVImageBuffer, CVPixelBuffer, CVPixelBufferGetBaseAddress, CVPixelBufferGetBytesPerRow, CVPixelBufferGetHeight, CVPixelBufferGetWidth, CVPixelBufferLockBaseAddress,
    CVPixelBufferLockFlags, CVPixelBufferUnlockBaseAddress, kCVPixelBufferPixelFormatTypeKey, kCVPixelFormatType_32BGRA,
};
use objc2_video_toolbox::{VTDecodeFrameFlags, VTDecodeInfoFlags, VTDecompressionOutputCallbackRecord, VTDecompressionSession};

use super::annexb::{self, PPS, SPS};

#[derive(Default)]
pub(super) struct Decoder {
    /// The session for the parameter sets last sent, and those sets, to tell a new pair.
    session: Option<(Session, Vec<u8>, Vec<u8>)>,
}

impl Decoder {
    pub(super) fn decode(&mut self, units: &[&[u8]]) -> Result<Option<Picture>, String> {
        let sps = units.iter().find(|u| annexb::kind(u) == SPS);
        let pps = units.iter().find(|u| annexb::kind(u) == PPS);
        if let (Some(sps), Some(pps)) = (sps, pps)
            && !self.session.as_ref().is_some_and(|(_, s, p)| s == sps && p == pps)
        {
            // The old session goes first: a decoder holds hardware.
            self.session = None;
            self.session = Some((Session::new(sps, pps)?, sps.to_vec(), pps.to_vec()));
        }
        let Some((session, _, _)) = &self.session else { return Ok(None) };
        let data = annexb::avcc(units);
        if data.is_empty() {
            return Ok(None);
        }
        let out = session.decode(&data);
        if out.is_err() {
            self.session = None;
        }
        out
    }
}

struct Session {
    format: CFRetained<CMFormatDescription>,
    vt: CFRetained<VTDecompressionSession>,
}

/// What the output callback hands back to the decode that is waiting on it: the picture, or the
/// status it failed with.
type Slot = Option<Result<CFRetained<CVPixelBuffer>, i32>>;

/// VideoToolbox's output: decoding is synchronous, so `frame` is the waiting decode's [`Slot`].
unsafe extern "C-unwind" fn output(_: *mut c_void, frame: *mut c_void, status: i32, _: VTDecodeInfoFlags, image: *mut CVImageBuffer, _: CMTime, _: CMTime) {
    // SAFETY: `frame` is the `&mut Slot` `Session::decode` passed as the frame's refcon, alive and
    // unaliased until `decode_frame` returns, which is after this synchronous callback.
    let slot = unsafe { &mut *frame.cast::<Slot>() };
    *slot = Some(match NonNull::new(image) {
        // SAFETY: a non-null image buffer from a successful decode is a live `CVPixelBuffer` the
        // callback borrows; `retain` takes a reference of our own.
        Some(image) if status == 0 => Ok(unsafe { CFRetained::retain(image) }),
        _ => Err(if status == 0 { -1 } else { status }),
    });
}

impl Session {
    fn new(sps: &[u8], pps: &[u8]) -> Result<Session, String> {
        let pointers = [NonNull::from(sps).cast::<u8>(), NonNull::from(pps).cast::<u8>()];
        let sizes = [sps.len(), pps.len()];
        let mut format: *const CMFormatDescription = null();
        // SAFETY: two parameter sets, each pointer valid for its size for the call; 4-byte length
        // prefixes, as `annexb::avcc` writes them; `format` is a valid out-pointer.
        let status = unsafe {
            CMVideoFormatDescriptionCreateFromH264ParameterSets(None, 2, NonNull::from(&pointers).cast(), NonNull::from(&sizes).cast(), 4, NonNull::from(&mut format))
        };
        check(status, "the stream's parameter sets")?;
        // SAFETY: the create succeeded and handed over a retained format description.
        let format = unsafe { CFRetained::from_raw(NonNull::new(format.cast_mut()).ok_or("no format description")?) };
        let bgra = CFNumber::new_i32(kCVPixelFormatType_32BGRA as i32);
        // SAFETY: `kCVPixelBufferPixelFormatTypeKey` is an immutable static `CFString`.
        let attributes = unsafe { CFDictionary::<CFString, CFType>::from_slices(&[kCVPixelBufferPixelFormatTypeKey], &[bgra.as_ref()]) };
        let callback = VTDecompressionOutputCallbackRecord { decompressionOutputCallback: Some(output), decompressionOutputRefCon: null_mut() };
        let mut vt: *mut VTDecompressionSession = null_mut();
        // SAFETY: `format` and `attributes` are live, `callback` outlives the call (VideoToolbox
        // copies the record), and `vt` is a valid out-pointer.
        let status = unsafe { VTDecompressionSession::create(None, &format, None, Some(attributes.as_opaque()), &callback, NonNull::from(&mut vt)) };
        check(status, "a decompression session")?;
        // SAFETY: the create succeeded and handed over a retained session.
        let vt = unsafe { CFRetained::from_raw(NonNull::new(vt).ok_or("no decompression session")?) };
        Ok(Session { format, vt })
    }

    /// Decodes one picture's units, in AVCC form, and waits for it.
    fn decode(&self, data: &[u8]) -> Result<Option<Picture>, String> {
        let mut block: *mut CMBlockBuffer = null_mut();
        // SAFETY: a block CoreMedia allocates now, `data.len()` long; `block` is a valid out-pointer.
        let status = unsafe { CMBlockBuffer::create_with_memory_block(None, null_mut(), data.len(), None, null(), 0, data.len(), kCMBlockBufferAssureMemoryNowFlag, NonNull::from(&mut block)) };
        check(status, "a block buffer")?;
        // SAFETY: the create succeeded and handed over a retained block buffer.
        let block = unsafe { CFRetained::from_raw(NonNull::new(block).ok_or("no block buffer")?) };
        // SAFETY: `data` is valid for `data.len()` bytes, which the block holds from offset 0.
        let status = unsafe { CMBlockBuffer::replace_data_bytes(NonNull::from(data).cast(), &block, 0, data.len()) };
        check(status, "copying the picture")?;
        let mut sample: *mut CMSampleBuffer = null_mut();
        let sizes = [data.len()];
        // SAFETY: one sample of `data.len()` bytes in `block`, described by `format`, no timing;
        // `sample` is a valid out-pointer.
        let status = unsafe { CMSampleBuffer::create_ready(None, Some(&block), Some(&self.format), 1, 0, null(), 1, sizes.as_ptr(), NonNull::from(&mut sample)) };
        check(status, "a sample buffer")?;
        // SAFETY: the create succeeded and handed over a retained sample buffer.
        let sample = unsafe { CFRetained::from_raw(NonNull::new(sample).ok_or("no sample buffer")?) };
        let mut slot: Slot = None;
        // SAFETY: no asynchronous or temporal flags, so the output callback runs before this
        // returns, while `slot` is alive; nothing else reads `slot` meanwhile.
        let status = unsafe { self.vt.decode_frame(&sample, VTDecodeFrameFlags(0), (&raw mut slot).cast(), null_mut()) };
        check(status, "decoding")?;
        match slot {
            Some(Ok(buffer)) => Ok(Some(Picture { buffer })),
            Some(Err(status)) => Err(format!("decoding: VideoToolbox status {status}")),
            // Decoded, and nothing to show: a frame the decoder dropped.
            None => Ok(None),
        }
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        // SAFETY: the session is live and nothing decodes on it after this.
        unsafe { self.vt.invalidate() };
    }
}

pub(super) struct Picture {
    buffer: CFRetained<CVPixelBuffer>,
}

impl Picture {
    pub(super) fn size(&self) -> [u32; 2] {
        [CVPixelBufferGetWidth(&self.buffer) as u32, CVPixelBufferGetHeight(&self.buffer) as u32]
    }

    pub(super) fn read_bgra<R>(&self, read: impl FnOnce(&[u8], usize) -> R) -> Result<R, String> {
        let b = &self.buffer;
        // SAFETY: a live pixel buffer, locked for reading until the unlock below.
        check(unsafe { CVPixelBufferLockBaseAddress(b, CVPixelBufferLockFlags::ReadOnly) }, "reading the picture")?;
        let base = CVPixelBufferGetBaseAddress(b).cast::<u8>();
        let stride = CVPixelBufferGetBytesPerRow(b);
        let rows = CVPixelBufferGetHeight(b);
        let out = if base.is_null() {
            Err("the picture has no pixels".to_owned())
        } else {
            // SAFETY: while locked, a single-plane BGRA buffer's base address points at `rows`
            // rows of `stride` bytes, which nothing writes to.
            Ok(read(unsafe { std::slice::from_raw_parts(base, stride * rows) }, stride))
        };
        // SAFETY: unlocks the lock taken above, with the same flags.
        unsafe { CVPixelBufferUnlockBaseAddress(b, CVPixelBufferLockFlags::ReadOnly) };
        out
    }
}

fn check(status: i32, what: &str) -> Result<(), String> {
    if status == 0 { Ok(()) } else { Err(format!("{what}: status {status}")) }
}
