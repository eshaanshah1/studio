use super::annexb::{avcc, kind, units};

#[test]
fn units_split_at_either_start_code_and_drop_trailing_zeros() {
    let stream = [0xff, 0, 0, 0, 1, 0x67, 1, 2, 0, 0, 1, 0x68, 3, 0, 0, 0, 0, 1, 0x65, 4, 5];
    let got = units(&stream);
    assert_eq!(got, vec![&[0x67, 1, 2][..], &[0x68, 3][..], &[0x65, 4, 5][..]]);
    assert_eq!(got.iter().map(|u| kind(u)).collect::<Vec<_>>(), vec![7, 8, 5]);
}

#[test]
fn avcc_prefixes_lengths_and_leaves_out_parameter_sets_and_delimiters() {
    let parts: [&[u8]; 4] = [&[0x09, 0x10], &[0x67, 1], &[0x68, 2], &[0x65, 7, 8, 9]];
    assert_eq!(avcc(&parts), vec![0, 0, 0, 4, 0x65, 7, 8, 9]);
    assert!(avcc(&parts[..3]).is_empty());
}

/// A 64×48 clip of two frames, each after an access unit delimiter: a key frame of one colour,
/// then a delta that draws a square of another at (16, 16).
#[cfg(target_os = "macos")]
const TWO_FRAMES: &[u8] = include_bytes!("../../tests/h264/two-frames.h264");

/// The fixture's access units: each starts at a delimiter.
#[cfg(target_os = "macos")]
fn access_units(stream: &[u8]) -> Vec<&[u8]> {
    let mut starts: Vec<usize> = (0..stream.len().saturating_sub(4)).filter(|&i| stream[i..i + 5] == [0, 0, 0, 1, 0x09]).collect();
    starts.push(stream.len());
    starts.windows(2).map(|w| &stream[w[0]..w[1]]).collect()
}

#[cfg(target_os = "macos")]
fn pixel(picture: &super::Picture, x: usize, y: usize) -> [u8; 4] {
    picture.read_bgra(|bytes, stride| {
        let at = y * stride + x * 4;
        [bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]
    })
    .expect("readable")
}

#[cfg(target_os = "macos")]
fn near(got: [u8; 4], bgr: [u8; 3]) -> bool {
    got[..3].iter().zip(bgr).all(|(a, b)| a.abs_diff(b) <= 12) && got[3] == 255
}

#[cfg(target_os = "macos")]
#[test]
fn decodes_a_key_frame_then_a_delta_on_it() {
    let aus = access_units(TWO_FRAMES);
    assert_eq!(aus.len(), 2);
    let mut decoder = super::Decoder::new();
    // A delta before any key frame has nothing to decode against.
    assert!(decoder.decode(aus[1]).expect("waits").is_none());
    let key = decoder.decode(aus[0]).expect("decodes").expect("a picture");
    assert_eq!(key.size(), [64, 48]);
    assert!(near(pixel(&key, 20, 20), [0x28, 0x32, 0xc8]), "{:?}", pixel(&key, 20, 20));
    let delta = decoder.decode(aus[1]).expect("decodes").expect("a picture");
    assert!(near(pixel(&delta, 20, 20), [0xc8, 0x50, 0x28]), "{:?}", pixel(&delta, 20, 20));
    assert!(near(pixel(&delta, 50, 40), [0x28, 0x32, 0xc8]), "{:?}", pixel(&delta, 50, 40));
}
