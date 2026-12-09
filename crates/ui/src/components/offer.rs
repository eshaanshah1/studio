//! An offer: one thing to do next, in the row over the composer ("Review the diff", a reply the
//! agent suggested, "2 agents · 1 shell"). A round pill on the page's ground with the page's
//! hairline. One that opens something leads with its glyph, muted, its words strong; one that
//! says words leads with a small disc holding Send's arrow. Its key (⌃⇧1) rides on a tab over its
//! top right corner, shown only while it helps: Control held, or the pointer on the row.

use rune::{Color, Cursor, El, Icon, el, row, text};

use crate::color::Colors;
use crate::components::button::HEIGHT;
use crate::{icons, radius, space, text as ty};

pub struct Offer {
    key: String,
    label: String,
    icon: Option<&'static Icon>,
    place: Option<String>,
    chord: Option<String>,
    on: bool,
}

impl Offer {
    /// One that says `label` when pressed, unless given an icon.
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Offer {
        Offer { key: key.into(), label: label.into(), icon: None, place: None, chord: None, on: false }
    }

    /// One that opens something: led by its glyph, its words strong.
    pub fn icon(mut self, i: &'static Icon) -> Self {
        self.icon = Some(i);
        self
    }

    /// Faint words before the label: where it is ("3/7").
    pub fn place(mut self, s: impl Into<String>) -> Self {
        self.place = Some(s.into());
        self
    }

    /// Its key, on the tab over its corner; None hides the tab.
    pub fn chord(mut self, k: Option<String>) -> Self {
        self.chord = k;
        self
    }

    /// A choice that is on (a send-later time Send will obey): lit, its edge firmer.
    pub fn on(mut self, on: bool) -> Self {
        self.on = on;
        self
    }

    pub fn build(self, c: &Colors) -> El {
        let lead = match self.icon {
            Some(i) => icons::balanced(i, 14.0, c.text_muted),
            None => el().size(18.0, 18.0).radius(9.0).fill(c.text).center().child(icons::balanced(&icons::ARROW_UP, 12.0, c.background)),
        };
        let strong = self.icon.is_some() && self.place.is_none();
        let mut p = row()
            .key(self.key)
            .role("button")
            .label(self.label.clone())
            .focusable(true)
            .h(HEIGHT)
            .min_w(0.0)
            .pl(space::s2())
            .pr(space::s3())
            .gap(space::s1_5())
            .items_center()
            .radius(HEIGHT / 2.0)
            .fill(if self.on { c.selected } else { c.background })
            .border(1.0, if self.on { c.text_muted } else { c.border })
            .hover(c.hover)
            .cursor(Cursor::Pointer)
            .child(lead);
        if let Some(at) = self.place {
            p = p.child(text(at).font(ty::body()).color(c.text_faint).single_line());
        }
        p = p.child(text(self.label).font(if strong { ty::body_strong() } else { ty::body() }).color(c.text).truncate().min_w(0.0));
        if let Some(k) = self.chord {
            p = p.child(
                row()
                    .key("key")
                    .pin(None, Some(-space::s2()), Some(space::s2()), None)
                    .h(space::s4())
                    .px(space::s1())
                    .items_center()
                    .radius(radius::sm())
                    .fill(c.background)
                    .border(1.0, c.border)
                    .child(text(k).font(ty::small()).color(c.text_faint).single_line()),
            );
        }
        p
    }
}

/// One half of a joined pair at the row's end (your messages, and the way to the end): `lit`
/// while what it opened is open.
pub fn half(c: &Colors, key: impl Into<String>, icon: &'static Icon, label: &str, lit: bool) -> El {
    row()
        .key(key.into())
        .role("button")
        .label(label.to_owned())
        .help(label.to_owned())
        .focusable(true)
        .size(space::s8(), HEIGHT - 2.0)
        .center()
        .cursor(Cursor::Pointer)
        .fill(if lit { c.selected } else { Color::TRANSPARENT })
        .hover(c.hover)
        .child(icons::balanced(icon, 14.0, if lit { c.text } else { c.text_muted }))
}

/// Two halves joined into one pill, a hairline between them.
pub fn pair(c: &Colors, key: impl Into<String>, first: El, second: El) -> El {
    row()
        .key(key.into())
        .radius(HEIGHT / 2.0)
        .clip_rounded(HEIGHT / 2.0)
        .fill(c.background)
        .border(1.0, c.border)
        .child(first.border_sides([0.0, 1.0, 0.0, 0.0], c.border))
        .child(second)
}
