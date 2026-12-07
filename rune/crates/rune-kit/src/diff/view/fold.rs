//! A run of changed lines folded for a reason: one row that names the kind, how many lines and,
//! for a move, the other end (a link there), and opens them in place (staying above them, so
//! the reason stays in sight).

use rune::{Cursor, El, TextStyle, col, icon, row, text};

use super::{DiffLabel, View};
use crate::diff::review::Reason;
use crate::diff::state::{DiffState, GAP_H};

impl View {
    pub(super) fn fold(&self, st: &DiffState, f: usize, run: usize) -> El {
        let l = &self.look;
        let Some(reason) = st.fold_reason(f, run) else { return row() };
        let open = st.fold_open(f, run);
        let lines = st.run_lines(f, run);
        let (path, line) = match reason {
            Reason::MovedTo { file, line, .. } | Reason::MovedFrom { file, line, .. } => (st.files().get(file).map_or("", |d| d.path()), line),
            _ => ("", 0),
        };
        let words = self.label(DiffLabel::Folded { lines, reason, path });
        let glyph = if open { l.triangle_down } else { l.triangle_right };
        // A move's edge in the colour of what it was on each side: removed here, added there.
        let edge = match reason {
            Reason::MovedTo { .. } => l.del.bar,
            Reason::MovedFrom { .. } => l.add.bar,
            _ => l.faint,
        };
        let strong = TextStyle { line_height: GAP_H, ..l.label };
        let mut content = row()
            .key("content")
            .h(GAP_H)
            .px(l.adv)
            .gap(8.0)
            .items_center()
            .child(text(self.label(DiffLabel::FoldKind(reason))).key("kind").font(strong).color(l.text))
            .child(text(self.label(DiffLabel::FoldCount { lines, reason })).key("count").font(l.separator_text).color(l.muted).group_color(l.text));
        if !path.is_empty() {
            let link = text(format!("{path}:{line}")).key("target").font(l.separator_text).color(l.accent).cursor(Cursor::Pointer).role("link");
            content = content.child(self.bind.bind_show_move(link, f, run));
        }
        let mut inner = row()
            .key("inner")
            .h(GAP_H)
            .items_center()
            .child(col().key("edge").w(3.0).h(GAP_H).fill(edge).absolute(0.0, 0.0).a11y_hidden())
            .child(row().key("chevron").w(self.gutter_w(st, f)).h(GAP_H).center().child(icon(glyph, 16.0).color(l.faint).group_color(l.text)))
            .child(content);
        if let Some(w) = self.view_w(st, false) {
            inner = inner.max_w(w).sticky_left(0.0);
        }
        let el = row()
            .w_full()
            .h(GAP_H)
            .fill(l.separator)
            .hover_group()
            .cursor(Cursor::Pointer)
            .role("button")
            .label(words)
            .expanded(open)
            .child(inner);
        self.bind.bind_fold(el, f, run, !open)
    }
}
