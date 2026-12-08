//! A text area: the flat input grown to several lines, its words wrapping, in the body or the
//! code face (a description, a prompt, a script, CSS). At least `lines` tall; it grows with what
//! is written.

use rune::{El, TextEdit, col, text_input};

use crate::color::Colors;
use crate::{radius, space, text as ty};

/// `field` adds what the app needs to the field itself, as with [`input`](super::input).
pub fn text_area(c: &Colors, key: &str, edit: &TextEdit, placeholder: &str, lines: usize, mono: bool, field: impl FnOnce(El) -> El) -> El {
    let font = if mono { ty::mono() } else { ty::body() };
    let f = text_input(edit, font)
        .key(format!("{key}/field"))
        .label(placeholder)
        .w_full()
        .min_h(font.line_height * lines as f32)
        .color(c.text)
        .placeholder(placeholder, c.text_faint)
        .caret(c.caret, c.accent.alpha(0.4));
    let a = |dark: f32, light: f32| if c.dark { dark } else { light };
    col()
        .key(key.to_owned())
        .w_full()
        .px(space::s3())
        .py(space::s2())
        .radius(radius::sm())
        .border(1.0, c.text.alpha(a(0.14, 0.16)))
        .hover_border(c.text.alpha(a(0.26, 0.3)))
        .focus_within_ring(2.0, 0.0, c.accent)
        .child(field(f))
}
