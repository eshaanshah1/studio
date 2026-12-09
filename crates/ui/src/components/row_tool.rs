//! A row tool: an icon that acts on the row it sits in (snooze it, settle it), in a square a
//! little smaller than a button so it fits a list row without making it taller. Quiet ink until
//! the pointer is on it; lit while what it opened is open, or while it is being dragged.

use rune::{Color, Cursor, El, Icon, el};

use crate::color::Colors;
use crate::{icons, radius};

/// The square a row tool takes: four under a button, so a 32 point row holds it with room.
pub const SIZE: f32 = 24.0;

pub struct RowTool {
    key: String,
    label: String,
    icon: &'static Icon,
    lit: bool,
}

impl RowTool {
    /// `label` is read out and shown as the tooltip.
    pub fn new(key: impl Into<String>, icon: &'static Icon, label: impl Into<String>) -> RowTool {
        RowTool { key: key.into(), label: label.into(), icon, lit: false }
    }

    /// Lit: what it opened is open, or it is being dragged.
    pub fn lit(mut self, on: bool) -> Self {
        self.lit = on;
        self
    }

    pub fn build(self, c: &Colors) -> El {
        el().key(self.key)
            .role("button")
            .label(self.label.clone())
            .help(self.label)
            .focusable(true)
            .size(SIZE, SIZE)
            .center()
            .radius(radius::sm())
            .cursor(Cursor::Pointer)
            .fill(if self.lit { c.selected } else { Color::TRANSPARENT })
            .hover(c.selected)
            .child(icons::balanced(self.icon, 14.0, if self.lit { c.text } else { c.text_muted }))
    }
}
