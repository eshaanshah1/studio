//! A notice: what holds every session up (signed out, a restart under way), at the foot of the
//! rail, its width. Its glyph in the accent while it is the person's to do, its words, one line
//! under them; pressed, it opens what to do about it. While something is under way it pulses.

use rune::{Cursor, El, Icon, col, row, text};

use crate::color::Colors;
use crate::{icons, space, text as ty};

pub const HEIGHT: f32 = 44.0;

pub fn notice(c: &Colors, key: impl Into<String>, icon: &'static Icon, words: &str, says: &str, hot: bool, lit: bool) -> El {
    row()
        .key(key.into())
        .role("button")
        .label(words.to_owned())
        .focusable(true)
        .w_full()
        .h(HEIGHT)
        .px(space::s4())
        .gap(space::s2())
        .items_center()
        .cursor(Cursor::Pointer)
        .fill(if lit { c.selected } else { c.hover })
        .hover(c.selected)
        .border_sides([1.0, 0.0, 0.0, 0.0], c.border)
        .child(icons::balanced(icon, 16.0, if hot { c.accent } else { c.text_muted }))
        .child(col().grow(1.0).min_w(0.0).child(text(words.to_owned()).font(ty::body_strong()).color(c.text).truncate()).child(text(says.to_owned()).font(ty::small()).color(c.text_faint).truncate()))
}
