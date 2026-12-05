//! A switch: on or off, applied at once.

use rune::{Cursor, El, el};

use crate::color::Colors;

const W: f32 = 32.0;
const H: f32 = 18.0;
const THUMB: f32 = 14.0;
/// Squarer than a pill, for a hardware feel: a slider in a slot rather than a bead in a groove.
const THUMB_RADIUS: f32 = 3.0;

pub fn switch(c: &Colors, key: impl Into<String>, on: bool, label: impl Into<String>) -> El {
    let inset = (H - THUMB) / 2.0;
    let thumb = el()
        .size(THUMB, THUMB)
        .radius(THUMB_RADIUS)
        .fill(c.thumb)
        .shadow(1.0, 2.0, c.shadow)
        .absolute(if on { W - THUMB - inset } else { inset }, inset)
        .motion(crate::motion::control());
    el()
        .key(key.into())
        .role("switch")
        .label(label.into())
        .checked(on)
        .focusable(true)
        .size(W, H)
        .radius(crate::radius::sm())
        .fill(if on { c.accent } else { c.control })
        .motion(crate::motion::control())
        .cursor(Cursor::Pointer)
        .child(thumb)
}
