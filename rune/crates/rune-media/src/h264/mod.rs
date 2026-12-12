//! A live H.264 stream decoded a picture at a time, as it arrives: what a screen share, a remote
//! browser or an emulator sends, as Annex B access units (start codes, the parameter sets in each
//! key frame). [`crate::Player`] plays a file or a URL on its own clock; a [`Decoder`] decodes
//! exactly what it is fed, synchronously on the caller's thread, so the caller paints each picture
//! as it lands, in the order it was sent.
//!
//! Nothing decodes until a key frame whose SPS and PPS say what the stream is: a socket joined
//! mid-stream waits for one rather than painting garbage. A new pair starts the decoder again from
//! that frame, at its size, and so does the next pair after an error. Pictures are BGRA for the
//! CPU to read ([`Picture::read_bgra`]).
//!
//! macOS decodes with VideoToolbox, in hardware where the Mac has it. Elsewhere every access unit
//! fails with an error that says so.

mod annexb;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
use macos as backend;
#[cfg(test)]
mod tests;
#[cfg(not(target_os = "macos"))]
mod unsupported;
#[cfg(not(target_os = "macos"))]
use unsupported as backend;

/// A stream's decoder. Make one per stream, and a new one when the stream starts over (a socket
/// dialled again), since what came before is no reference for what comes next.
pub struct Decoder(backend::Decoder);

/// One decoded picture.
pub struct Picture(backend::Picture);

impl Default for Decoder {
    fn default() -> Self {
        Self::new()
    }
}

impl Decoder {
    pub fn new() -> Self {
        Decoder(backend::Decoder::default())
    }

    /// Decodes one access unit (Annex B: each NAL unit after a start code). `Ok(None)` while it
    /// waits for a key frame with parameter sets, and for a unit with no picture in it. An error
    /// forgets the stream's parameter sets, so it waits for the next key frame.
    pub fn decode(&mut self, access_unit: &[u8]) -> Result<Option<Picture>, String> {
        let units = annexb::units(access_unit);
        self.0.decode(&units).map(|p| p.map(Picture))
    }
}

impl Picture {
    /// Its width and height in pixels.
    pub fn size(&self) -> [u32; 2] {
        self.0.size()
    }

    /// Reads its pixels: `read` is handed them as BGRA, rows top first, each row starting
    /// `stride` bytes after the last (a row may be padded past `width * 4`), and what it returns
    /// comes back.
    pub fn read_bgra<R>(&self, read: impl FnOnce(&[u8], usize) -> R) -> Result<R, String> {
        self.0.read_bgra(read)
    }
}
