//! A list row: one thing in a page's list (a pull request, an automation): a glyph, its name,
//! one quiet fact where it is the question, what sits at the end (a reference, when it is next),
//! and a dot while it is unseen. Bare at rest, the hover fill under the pointer.

use rune::{Color, Cursor, El, el, row, text};

use crate::color::Colors;
use crate::{radius, space, text as ty};

pub const HEIGHT: f32 = 32.0;

pub struct ListRow {
    key: String,
    name: String,
    lead: Option<El>,
    fact: Option<String>,
    words: Option<String>,
    end: Vec<El>,
    quiet: bool,
    unseen: bool,
}

impl ListRow {
    pub fn new(key: impl Into<String>, name: impl Into<String>) -> ListRow {
        ListRow { key: key.into(), name: name.into(), lead: None, fact: None, words: None, end: Vec::new(), quiet: false, unseen: false }
    }

    /// The glyph before the name, 14 points.
    pub fn lead(mut self, e: El) -> Self {
        self.lead = Some(e);
        self
    }

    /// One fact after the name, faint, cut short when the row is narrow.
    pub fn fact(mut self, s: impl Into<String>) -> Self {
        let s = s.into();
        self.fact = (!s.is_empty()).then_some(s);
        self
    }

    /// Words at the end, small and faint: a reference, when it is next.
    pub fn end_words(mut self, s: impl Into<String>) -> Self {
        let s = s.into();
        self.words = (!s.is_empty()).then_some(s);
        self
    }

    /// Anything else at the end (a row tool, a switch).
    pub fn end(mut self, e: El) -> Self {
        self.end.push(e);
        self
    }

    /// Done with: the name a step back.
    pub fn quiet(mut self, on: bool) -> Self {
        self.quiet = on;
        self
    }

    /// Not looked at since it changed: a small dot in the text's ink at the very end.
    pub fn unseen(mut self, on: bool) -> Self {
        self.unseen = on;
        self
    }

    pub fn build(self, c: &Colors) -> El {
        let mut r = row()
            .key(self.key)
            .role("button")
            .label(self.name.clone())
            .focusable(true)
            .w_full()
            .h(HEIGHT)
            .px(space::s2())
            .gap(space::s2())
            .items_center()
            .radius(radius::md())
            .cursor(Cursor::Pointer)
            .hover(c.hover);
        if let Some(l) = self.lead {
            r = r.child(el().size(14.0, 14.0).center().child(l));
        }
        r = r.child(text(self.name).font(ty::body()).color(if self.quiet { c.text_muted } else { c.text }).truncate().min_w(0.0));
        r = r.child(match self.fact {
            Some(f) => text(f).font(ty::body()).color(c.text_faint).truncate().min_w(0.0).grow(1.0),
            None => el().grow(1.0),
        });
        if let Some(w) = self.words {
            r = r.child(text(w).font(ty::small()).color(c.text_faint).single_line());
        }
        r = r.children(self.end);
        r.child(el().size(6.0, 6.0).radius(3.0).fill(if self.unseen { c.text } else { Color::TRANSPARENT }))
    }
}

/// A list's heading: its name (in the accent when what is under it wants the person) and how
/// many.
pub fn list_heading(c: &Colors, label: &str, count: Option<usize>, hot: bool) -> El {
    let mut r = row().h(24.0).px(space::s2()).gap(space::s2()).items_center().child(text(label.to_owned()).font(ty::small_strong()).color(if hot { c.accent } else { c.text_muted }));
    if let Some(n) = count {
        r = r.child(text(n.to_string()).font(ty::small()).color(c.text_faint));
    }
    r
}
