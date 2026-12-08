//! A hover card: a few lines about something small (a glyph in the composer's strip), on the
//! menu's surface, shown while the pointer is on it. A heading with its figure at the end, then
//! lines a step back. The app anchors it (`rune_kit::popover::anchored`).

use rune::{El, col, el, row, text};

use crate::color::Colors;
use crate::{radius, space, text as ty};

/// How wide a hover card is.
pub const WIDTH: f32 = 280.0;

/// `head` and its `figure`, then each of `lines`, the last faint.
pub fn hover_card(c: &Colors, key: impl Into<String>, head: &str, figure: Option<&str>, lines: &[&str]) -> El {
    let mut top = row().w_full().gap(space::s3()).child(text(head.to_owned()).font(ty::body()).color(c.text).grow(1.0).min_w(0.0).wrap());
    if let Some(f) = figure {
        top = top.child(el().child(text(f.to_owned()).font(ty::small()).color(c.text).single_line()));
    }
    let n = lines.len();
    col()
        .key(key.into())
        .role("tooltip")
        .w(WIDTH)
        .padding(space::s3())
        .gap(space::s2())
        .radius(radius::lg())
        .fill(c.surface)
        .border(1.0, c.border)
        .shadow(8.0, 24.0, c.shadow)
        .child(top)
        .children(lines.iter().enumerate().map(|(i, l)| text((*l).to_owned()).font(ty::small()).color(if i + 1 == n { c.text_faint } else { c.text_muted }).w_full().wrap()))
}
