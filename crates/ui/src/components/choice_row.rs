//! A choice in a list the person picks from: a question's options, one row each, or one tile each
//! when the options carry a picture. Settled 2026-12-08 (Foundry's answer cards): bare at rest,
//! on the popup rows' metrics; the one the pointer or the keys are on takes the hover fill and a
//! picked one the selected fill. A small square before the words stands in for a radio or a
//! check, filled once picked, and the key that picks it sits quiet at the end.

use rune::{Cursor, El, col, el, row, text};

use super::button::HEIGHT;
use crate::color::Colors;
use crate::{radius, space, text as ty};

/// How tall a tile's picture is drawn.
pub const PREVIEW: f32 = 112.0;

/// The square before a choice's words: filled when picked, set on the first line's middle.
fn mark(c: &Colors, picked: bool) -> El {
    let m = el().key("mark").size(space::s2(), space::s2());
    let m = if picked { m.fill(c.text) } else { m.border(1.0, c.text_faint) };
    el().h(ty::body().line_height).center().child(m)
}

/// The key that picks it, on the first line.
fn hint(c: &Colors, key: &str) -> El {
    el().h(ty::body().line_height).center().child(text(key.to_owned()).font(ty::small()).color(c.text_faint).single_line()).key("hint")
}

/// The tag ("Suggested"): a pill in the accent's brighter step on a wash of it, set on the first
/// line's middle beside the words, so the choice it marks is seen before any is read.
fn tag_pill(c: &Colors, tag: &str) -> El {
    let pill = el().key("tag").px(space::s1_5()).py(space::s0_5()).radius(radius::sm()).fill(c.caret.alpha(if c.dark { 0.18 } else { 0.12 })).child(text(tag.to_owned()).font(ty::small_strong()).color(c.caret).single_line());
    el().h(ty::body().line_height).center().child(pill)
}

/// The choice's words with its tag beside them, then what picking it means in a quiet line under them.
fn lines(c: &Colors, label: &str, detail: Option<&str>, tag: Option<&str>) -> El {
    let words = text(label.to_owned()).font(ty::body()).color(c.text).wrap();
    let first = match tag {
        Some(t) => row().w_full().gap(space::s2()).items_start().child(words.min_w(0.0).shrink()).child(tag_pill(c, t)),
        None => words,
    };
    let mut out = col().key("lines").grow(1.0).min_w(0.0).child(first);
    if let Some(d) = detail {
        out = out.child(text(d.to_owned()).font(ty::small()).color(c.text_muted).wrap());
    }
    out
}

/// One choice as a row. The app adds what a press does with `.on_press(..)`.
pub struct ChoiceRow {
    key: String,
    label: String,
    detail: Option<String>,
    tag: Option<String>,
    hint: Option<String>,
    picked: bool,
    lit: bool,
    disabled: bool,
}

impl ChoiceRow {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> ChoiceRow {
        ChoiceRow { key: key.into(), label: label.into(), detail: None, tag: None, hint: None, picked: false, lit: false, disabled: false }
    }

    /// What picking it means, in a line under it.
    pub fn detail(mut self, s: impl Into<String>) -> Self {
        self.detail = Some(s.into()).filter(|s: &String| !s.trim().is_empty());
        self
    }

    /// A word about it, in a pill beside its words ("Suggested").
    pub fn tag(mut self, s: impl Into<String>) -> Self {
        self.tag = Some(s.into());
        self
    }

    /// The key that picks it.
    pub fn hint(mut self, key: impl Into<String>) -> Self {
        self.hint = Some(key.into());
        self
    }

    pub fn picked(mut self, on: bool) -> Self {
        self.picked = on;
        self
    }

    /// Where the keys are: lifted as the pointer would lift it.
    pub fn lit(mut self, on: bool) -> Self {
        self.lit = on;
        self
    }

    /// Answered and on its way: it stays as it is and takes no press.
    pub fn disabled(mut self, on: bool) -> Self {
        self.disabled = on;
        self
    }

    pub fn build(self, c: &Colors) -> El {
        let mut r = row()
            .key(self.key)
            .role("button")
            .label(self.label.clone())
            .checked(self.picked)
            .focusable(!self.disabled)
            .w_full()
            .min_h(HEIGHT)
            .pl(space::s3())
            .pr(space::s1_5())
            .py(space::s1())
            .gap(space::s2())
            .items_start()
            .radius(radius::sm())
            .child(mark(c, self.picked))
            .child(lines(c, &self.label, self.detail.as_deref(), self.tag.as_deref()));
        if let Some(h) = &self.hint {
            r = r.child(hint(c, h));
        }
        r = fill(r, c, self.picked, self.lit, self.disabled);
        if self.disabled { r.disabled(true) } else { r.cursor(Cursor::Pointer) }
    }
}

fn fill(r: El, c: &Colors, picked: bool, lit: bool, disabled: bool) -> El {
    if picked {
        r.fill(c.selected)
    } else if lit {
        r.fill(c.hover)
    } else if disabled {
        r
    } else {
        r.hover(c.hover)
    }
}

/// One choice as a tile: its picture over its lines, so it is picked by looking at it. Lay
/// tiles in a row, each growing to an equal share. The app adds what a press does.
pub struct ChoiceTile {
    key: String,
    label: String,
    preview: El,
    tag: Option<String>,
    hint: Option<String>,
    picked: bool,
    lit: bool,
    disabled: bool,
}

impl ChoiceTile {
    /// `preview` fills the picture's frame: a picture, usually, set to fill it.
    pub fn new(key: impl Into<String>, label: impl Into<String>, preview: El) -> ChoiceTile {
        ChoiceTile { key: key.into(), label: label.into(), preview, tag: None, hint: None, picked: false, lit: false, disabled: false }
    }

    pub fn tag(mut self, s: impl Into<String>) -> Self {
        self.tag = Some(s.into());
        self
    }

    pub fn hint(mut self, key: impl Into<String>) -> Self {
        self.hint = Some(key.into());
        self
    }

    pub fn picked(mut self, on: bool) -> Self {
        self.picked = on;
        self
    }

    pub fn lit(mut self, on: bool) -> Self {
        self.lit = on;
        self
    }

    pub fn disabled(mut self, on: bool) -> Self {
        self.disabled = on;
        self
    }

    pub fn build(self, c: &Colors) -> El {
        let frame = el().key("preview").w_full().h(PREVIEW).radius(radius::sm()).clip_rounded(radius::sm()).fill(c.background).child(self.preview.w_full().h_full());
        let mut foot = row().w_full().gap(space::s2()).items_start().child(mark(c, self.picked)).child(lines(c, &self.label, None, self.tag.as_deref()));
        if let Some(h) = &self.hint {
            foot = foot.child(hint(c, h));
        }
        let t = col()
            .key(self.key)
            .role("button")
            .label(self.label.clone())
            .checked(self.picked)
            .focusable(!self.disabled)
            .grow(1.0)
            .min_w(0.0)
            .padding(space::s2())
            .gap(space::s2())
            .radius(radius::md())
            .child(frame)
            .child(foot);
        let t = fill(t, c, self.picked, self.lit, self.disabled);
        if self.disabled { t.disabled(true) } else { t.cursor(Cursor::Pointer) }
    }
}
