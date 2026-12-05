//! A caret the app draws over a text field, in place of the field's own, so it can take a shape
//! and glide from place to place as you type. Rune's own caret can only change colour.
//!
//! Hide the field's caret (`.caret_color(Color::TRANSPARENT)` on the field), then add this as a
//! child of the window's root element, placed from `cx.caret(key)`.

use rune::{El, Spring, el};

use crate::color::Colors;

/// The caret's shape. Each app picks the one that suits it; without a drawn caret, a field
/// shows the system's, in the `caret` colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    /// A 2 pt bar.
    Bar,
    /// A 1 pt line, like the system's.
    Thin,
    /// A block the width of a character, see-through so the letter under it shows.
    Block,
    /// A line under the next character.
    Underline,
}

/// About the width of a character in the body size, for the block and the underline.
const CHAR: f32 = 7.5;

/// `at` is the caret line in window points, from `cx.caret(key)`. `glide` springs it from its
/// last place rather than jumping.
pub fn caret(c: &Colors, at: [f32; 4], shape: Shape, glide: bool) -> El {
    let [x, y, _, h] = at;
    let (left, top, w, height, fill) = match shape {
        Shape::Bar => (x - 1.0, y, 2.0, h, c.caret),
        Shape::Thin => (x - 0.5, y, 1.0, h, c.caret),
        Shape::Block => (x, y, CHAR, h, c.caret.alpha(0.45)),
        Shape::Underline => (x, y + h - 2.0, CHAR, 2.0, c.caret),
    };
    el().key("caret")
        .absolute(left, top)
        .size(w, height)
        .radius(if shape == Shape::Block { 2.0 } else { 1.0 })
        .fill(fill)
        .motion(if glide { rune::tok::motion::SNAPPY } else { Spring::NONE })
}
