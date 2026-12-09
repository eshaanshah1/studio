//! A report: what went wrong, over the window at the top, while the page behind it is pointed
//! at. Its name, a field the marks drop into as numbered tokens, then a line: how to mark, how
//! much is recorded, Esc, and Report. A mark is a dashed outline on what was pointed at, with its
//! number and the part's name at its end.

use rune::{El, col, el, row, text};

use super::super::components::button::{Button, Kind};
use crate::color::Colors;
use crate::{icons, radius, space, text as ty};

pub const WIDTH: f32 = 600.0;

/// `field` is where the words go (the app's text field, its tokens in it); `hint` how to mark;
/// `recorded` what goes with it. `sent` replaces the field with what happened.
pub fn report<S: 'static>(c: &Colors, key: &str, field: El, hint: &str, recorded: &str, on_report: impl Fn(&mut S) + 'static) -> El {
    let foot = row()
        .w_full()
        .gap(space::s2())
        .items_center()
        .child(icons::balanced(&icons::CROSSHAIR, 14.0, c.text_faint))
        .child(text(hint.to_owned()).font(ty::small()).color(c.text_faint).truncate().min_w(0.0))
        .child(el().grow(1.0))
        .child(text(recorded.to_owned()).font(ty::small()).color(c.text_faint).single_line())
        .child(text("esc").font(ty::small()).color(c.text_faint))
        .child(Button::new(format!("{key}/send"), "Report").kind(Kind::Primary).hint("↩").build(c).on_press(on_report));
    col()
        .key(key.to_owned())
        .role("dialog")
        .label("Report a glitch")
        .w(WIDTH)
        .padding(space::s4())
        .gap(space::s4())
        .radius(radius::xl())
        .fill(c.surface)
        .border(1.0, c.border)
        .shadow(12.0, 32.0, c.shadow)
        .child(row().w_full().gap(space::s2()).items_center().child(icons::balanced(&icons::BUG, 16.0, c.text_muted)).child(text("Report a glitch").font(ty::body_strong()).color(c.text)))
        .child(col().w_full().min_h(64.0).child(field))
        .child(foot)
}

/// Once sent: what happened, and a way to what it started.
pub fn reported(c: &Colors, key: &str, words: &str, open: Option<El>) -> El {
    col()
        .key(key.to_owned())
        .w(WIDTH)
        .padding(space::s4())
        .radius(radius::xl())
        .fill(c.surface)
        .border(1.0, c.border)
        .shadow(12.0, 32.0, c.shadow)
        .child(row().w_full().gap(space::s2()).items_center().child(text(words.to_owned()).font(ty::body()).color(c.text).grow(1.0)).children(open))
}

/// A numbered token, where a mark was dropped into the words.
pub fn token(c: &Colors, n: usize) -> El {
    text(n.to_string()).font(ty::small_strong()).color(c.text).px(space::s1()).radius(radius::sm()).fill(c.selected)
}

/// A mark over what it names: lay it over the marked thing, its size.
pub fn mark(c: &Colors, n: usize, name: &str) -> El {
    el().w_full()
        .h_full()
        .absolute(0.0, 0.0)
        .radius(radius::md())
        .border(1.0, c.text)
        .border_dash(4.0, 3.0)
        .child(row().w_full().h_full().justify_end().items_center().pr(space::s1()).child(row().px(space::s1()).radius(radius::sm()).fill(c.text).child(text(format!("{n} · {name}")).font(ty::small()).color(c.background))))
}
