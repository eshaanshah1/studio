//! A log read in place (a failed check's, a console): the code face on the page's ground inside
//! the page's hairline, scrolling both ways, held at its end while it grows.

use rune::{El, ScrollSpec, col, text};

use crate::color::Colors;
use crate::{radius, space, text as ty};

/// `lines` as read so far; none yet, `waiting` in their place.
pub fn log(c: &Colors, key: &str, lines: Option<&str>, waiting: &str, max_h: f32) -> El {
    let body = match lines {
        Some(l) => text(l.to_owned()).font(ty::mono()).color(c.text_muted).selectable(true),
        None => text(waiting.to_owned()).font(ty::small()).color(c.text_faint),
    };
    col()
        .key(key.to_owned())
        .w_full()
        .max_h(max_h)
        .scroll(ScrollSpec::stick_bottom())
        .px(space::s3())
        .py(space::s2())
        .radius(radius::md())
        .fill(c.background)
        .border(1.0, c.border)
        .child(body)
}
