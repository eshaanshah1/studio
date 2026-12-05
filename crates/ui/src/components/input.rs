//! A text field: one line, the height of a button, so the two sit in a row.

use rune::{Color, El, Shadow, TextEdit, row, text_input};

use super::button::HEIGHT;
use crate::color::Colors;
use crate::{radius, space, text as ty};

/// How the field sits on the page. Settled 2026-12-05: Sunk by default, Flat where a field
/// should stay quiet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    /// Pressed into the page: the buttons' edges turned inside out, lit at the bottom and shaded
    /// at the top, with a shadow falling inside.
    Sunk,
    /// The quietest: no fill, only a hairline, which firms up on hover.
    Flat,
}

/// `field` adds what the app needs to the text field itself, usually where its edits go:
/// `|f| f.on_edit(|s: &mut App| &mut s.name)`.
pub fn input(c: &Colors, key: &str, edit: &TextEdit, placeholder: &str, look: Look, field: impl FnOnce(El) -> El) -> El {
    let f = text_input(edit, ty::body())
        .key(format!("{key}/field"))
        .label(placeholder)
        .single_line()
        .grow(1.0)
        .min_w(0.0)
        .color(c.text)
        .placeholder(placeholder, c.text_faint)
        .caret(c.caret, c.accent.alpha(0.4));
    let frame = row().key(key.to_owned()).h(HEIGHT).px(space::s3()).center_y().radius(radius::sm()).focus_within_ring(2.0, 0.0, c.accent).child(field(f));
    let a = |dark: f32, light: f32| if c.dark { dark } else { light };
    match look {
        Look::Sunk => sunk(frame, c),
        Look::Flat => frame
            .border(1.0, c.text.alpha(a(0.14, 0.16)))
            .hover_border(c.text.alpha(a(0.26, 0.3))),
    }
}

/// Pressed into the page: a fill below the page's, a rim shaded at the top and lit at the
/// bottom, and a shadow falling inside. Shared with anything that sits in the page like a field.
pub(crate) fn sunk(b: El, c: &Colors) -> El {
    let a = |dark: f32, light: f32| if c.dark { dark } else { light };
    b.fill(if c.dark { c.background.mix(Color::BLACK, 0.3) } else { c.surface })
        .border_gradient(1.0, Color::BLACK.alpha(a(0.6, 0.2)), Color::WHITE.alpha(a(0.09, 0.9)))
        .box_shadow(Shadow { y: 1.0, blur: 3.0, color: Color::BLACK.alpha(a(0.45, 0.1)), inset: true, ..Shadow::default() })
}
