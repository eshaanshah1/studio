//! Settings: the sections in the rail's place, and a section as groups of settings.
//!
//! The sections column is the rail's width: the band the window's buttons sit in with the way
//! back at its end, a search, a row per section (glyph and name, the open one on the selected
//! fill, a page under it indented), and the build at the foot. A section is groups: a quiet
//! heading over a card (the surface, the hairline, the large radius) whose rows are split by
//! hairlines. A row is a setting's name, a short note, a fact when there is one (paths and names
//! in the code face) and its control at the end. One that only counts while the one above it is
//! on is indented, and faint while that is off. One that leads to a page of its own ends in a
//! chevron. Something shown rather than set (a code to scan) sits in an exhibit.

use rune::{Color, Cursor, El, Icon, col, row, text};

use crate::color::Colors;
use crate::{icons, radius, space, text as ty};

/// A group: `title` over a card of `rows`.
pub fn group(c: &Colors, key: &str, title: Option<&str>, rows: Vec<El>) -> El {
    let mut card = col().key(format!("{key}/card")).w_full().radius(radius::lg()).fill(c.surface).border(1.0, c.border);
    for (i, r) in rows.into_iter().enumerate() {
        card = card.child(if i == 0 { r } else { r.border_sides([1.0, 0.0, 0.0, 0.0], c.border) });
    }
    let mut out = col().key(key.to_owned()).w_full().gap(space::s2());
    if let Some(t) = title {
        out = out.child(text(t.to_owned()).font(ty::small_strong()).color(c.text_muted).px(space::s1()));
    }
    out.child(card)
}

/// What a setting's fact is: words, or a path or a name in the code face.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fact {
    Words,
    Code,
    /// Something wrong: in the accent.
    Wrong,
}

/// One setting: `name`, `note` under it, `fact` under that, and `control` at the end.
pub fn setting(c: &Colors, key: &str, name: &str, note: &str, fact: Option<(&str, Fact)>, control: Option<El>) -> El {
    let mut words = col().grow(1.0).min_w(0.0).gap(space::s0_5()).child(text(name.to_owned()).font(ty::body()).color(c.text));
    if !note.is_empty() {
        words = words.child(text(note.to_owned()).font(ty::small()).color(c.text_muted).wrap().w_full());
    }
    if let Some((f, kind)) = fact.filter(|(f, _)| !f.is_empty()) {
        let (font, ink) = match kind {
            Fact::Code => (ty::mono(), c.text_faint),
            Fact::Words => (ty::small(), c.text_faint),
            Fact::Wrong => (ty::small(), c.accent),
        };
        words = words.child(text(f.to_owned()).font(font).color(ink).wrap().w_full().selectable(true));
    }
    let mut r = row().key(key.to_owned()).w_full().min_h(52.0).px(space::s4()).py(space::s3()).gap(space::s4()).items_center().child(words);
    if let Some(ctl) = control {
        r = r.child(ctl);
    }
    r
}

/// A row inside a group's card that is not a setting (a form's buttons, a field across it).
pub fn row_in(key: &str, children: Vec<El>) -> El {
    row().key(key.to_owned()).w_full().px(space::s4()).py(space::s3()).gap(space::s2()).items_center().children(children)
}

/// A setting that only counts while the one above it is on.
pub fn under(r: El, live: bool) -> El {
    row().w_full().pl(space::s6()).child(r.opacity(if live { 1.0 } else { 0.4 }))
}

/// A setting that leads to a page of its own.
pub fn leads(c: &Colors, key: &str, name: &str, note: &str) -> El {
    setting(c, key, name, note, None, Some(icons::balanced(&icons::CHEVRON_RIGHT, 14.0, c.text_faint))).role("button").focusable(true).cursor(Cursor::Pointer).hover(c.hover)
}

/// Something shown, not set: on the page's ground inside a dashed hairline.
pub fn exhibit(c: &Colors, key: &str, inner: El) -> El {
    col().key(key.to_owned()).w_full().padding(space::s4()).gap(space::s3()).radius(radius::md()).border(1.0, c.border).border_dash(4.0, 3.0).fill(c.background).child(inner)
}

/// A section in the sections column.
pub fn section(c: &Colors, key: &str, icon: &'static Icon, name: &str, lit: bool) -> El {
    row()
        .key(key.to_owned())
        .role("button")
        .label(name.to_owned())
        .focusable(true)
        .w_full()
        .h(32.0)
        .px(space::s2())
        .gap(space::s2())
        .items_center()
        .radius(radius::md())
        .cursor(Cursor::Pointer)
        .fill(if lit { c.selected } else { Color::TRANSPARENT })
        .hover(c.hover)
        .child(icons::balanced(icon, 16.0, if lit { c.text } else { c.text_muted }))
        .child(text(name.to_owned()).font(ty::body()).color(if lit { c.text } else { c.text_muted }).truncate().min_w(0.0))
}

/// A page under a section (a repo, an environment), indented past the section's glyph.
pub fn page_row(c: &Colors, key: &str, name: &str, lit: bool) -> El {
    row()
        .key(key.to_owned())
        .role("button")
        .label(name.to_owned())
        .focusable(true)
        .w_full()
        .h(28.0)
        .pl(space::s8())
        .pr(space::s2())
        .items_center()
        .radius(radius::md())
        .cursor(Cursor::Pointer)
        .fill(if lit { c.selected } else { Color::TRANSPARENT })
        .hover(c.hover)
        .child(text(name.to_owned()).font(ty::body()).color(if lit { c.text } else { c.text_muted }).truncate().min_w(0.0))
}

/// A section's page: its title and what it is for, above its groups.
pub fn title(c: &Colors, name: &str, says: &str) -> El {
    let mut t = col().w_full().gap(space::s2()).child(text(name.to_owned()).font(ty::title()).color(c.text));
    if !says.is_empty() {
        t = t.child(text(says.to_owned()).font(ty::body()).color(c.text_muted).wrap().w_full());
    }
    t
}
