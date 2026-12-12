//! H.264 where Rune has no decoder for it yet: every access unit fails, saying so.

#[derive(Default)]
pub(super) struct Decoder;

impl Decoder {
    pub(super) fn decode(&mut self, _: &[&[u8]]) -> Result<Option<Picture>, String> {
        Err("H.264 decoding is not supported on this platform".into())
    }
}

/// Never made: nothing decodes here.
pub(super) enum Picture {}

impl Picture {
    pub(super) fn size(&self) -> [u32; 2] {
        match *self {}
    }

    pub(super) fn read_bgra<R>(&self, _: impl FnOnce(&[u8], usize) -> R) -> Result<R, String> {
        match *self {}
    }
}
