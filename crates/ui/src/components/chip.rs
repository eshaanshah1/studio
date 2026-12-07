//! A chip: a value you press to change (a day, a time, a person, a call), quiet until the
//! pointer is on it. Settled 2026-12-07 (Cue's compose, "D"): no fill or edge at rest, the value
//! in the body face and text colour, its icon muted; a fill on hover. Lay chips of one kind in a
//! row, with the icon on the first, so the icon labels the row.

use rune::{Cursor, El, Icon, row, text};

use super::button::HEIGHT;
use crate::color::Colors;
use crate::{icons, radius, space, text as ty};

pub struct Chip {
    key: String,
    label: String,
    icon: Option<&'static Icon>,
    muted: bool,
}

impl Chip {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Chip {
        Chip { key: key.into(), label: label.into(), icon: None, muted: false }
    }

    pub fn icon(mut self, i: &'static Icon) -> Self {
        self.icon = Some(i);
        self
    }

    /// The words muted too, for one that adds rather than shows ("Add").
    pub fn muted(mut self, on: bool) -> Self {
        self.muted = on;
        self
    }

    pub fn build(self, c: &Colors) -> El {
        let ink = if self.muted { c.text_muted } else { c.text };
        let mut b = row()
            .key(self.key)
            .role("button")
            .label(self.label.clone())
            .focusable(true)
            .h(HEIGHT)
            .px(space::s2())
            .gap(if self.muted { space::s1() } else { space::s2() })
            .center_y()
            .radius(radius::sm())
            .hover(c.hover)
            .cursor(Cursor::Pointer);
        if let Some(i) = self.icon {
            b = b.child(icons::balanced(i, icons::SIZE, c.text_muted));
        }
        b.child(text(self.label).font(ty::body()).color(ink))
    }
}
