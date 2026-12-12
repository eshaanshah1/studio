//! Annex B, the byte stream H.264 is sent as: NAL units each after a start code (`00 00 01`, or
//! `00 00 00 01`). Decoders on the platforms take units length-prefixed instead (AVCC), with the
//! parameter sets apart.

/// A NAL unit's type, from its first byte.
pub(super) fn kind(unit: &[u8]) -> u8 {
    unit.first().map_or(0, |b| b & 0x1f)
}

/// The sequence parameter set: the stream's profile, level and size.
pub(super) const SPS: u8 = 7;
/// The picture parameter set.
pub(super) const PPS: u8 = 8;
/// An access unit delimiter, which says nothing a decoder needs.
const AUD: u8 = 9;

/// The NAL units of `stream`, without their start codes or the zero bytes trailing them. Bytes
/// before the first start code are not a unit.
pub(super) fn units(stream: &[u8]) -> Vec<&[u8]> {
    let mut starts = Vec::new();
    let mut i = 0;
    while i + 3 <= stream.len() {
        if stream[i] == 0 && stream[i + 1] == 0 && stream[i + 2] == 1 {
            starts.push(i + 3);
            i += 3;
        } else {
            i += 1;
        }
    }
    starts
        .iter()
        .enumerate()
        .map(|(n, &from)| {
            // The next start code's own leading zero (a four-byte one) trims off with the rest.
            let to = starts.get(n + 1).map_or(stream.len(), |next| next - 3);
            let unit = &stream[from..to];
            let end = unit.iter().rposition(|b| *b != 0).map_or(0, |p| p + 1);
            &unit[..end]
        })
        .filter(|u| !u.is_empty())
        .collect()
}

/// The units a picture is decoded from, each after its length as four big-endian bytes; the
/// parameter sets and delimiters left out. Empty when there are none.
pub(super) fn avcc(units: &[&[u8]]) -> Vec<u8> {
    let mut out = Vec::with_capacity(units.iter().map(|u| u.len() + 4).sum());
    for unit in units.iter().filter(|u| !matches!(kind(u), SPS | PPS | AUD)) {
        out.extend_from_slice(&(unit.len() as u32).to_be_bytes());
        out.extend_from_slice(unit);
    }
    out
}
