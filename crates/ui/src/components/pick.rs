//! A pick: a choice made inside a sentence ("Commits as Personal ▾ · lands on main ▾"), as small
//! as the words around it. Its value muted, a chevron after it, a row tool's height so the line
//! keeps its rhythm; the app opens a menu from it, and it is lit while that menu is open.

use rune::{Color, Cursor, El, row, text};

use crate::color::Colors;
use crate::components::row_tool::SIZE;
use crate::{icons, radius, space, text as ty};

pub fn pick(c: &Colors, key: impl Into<String>, label: &str, value: &str, open: bool) -> El {
    row()
        .key(key.into())
        .role("button")
        .label(format!("{label}: {value}"))
        .focusable(true)
        .h(SIZE)
        .pl(space::s1_5())
        .pr(space::s1())
        .gap(space::s1())
        .center_y()
        .radius(radius::sm())
        .cursor(Cursor::Pointer)
        .fill(if open { c.selected } else { Color::TRANSPARENT })
        .hover(c.hover)
        .child(text(value.to_owned()).font(ty::small()).color(c.text_muted).single_line())
        .child(icons::balanced(&icons::CHEVRON_DOWN, 12.0, c.text_faint))
}
