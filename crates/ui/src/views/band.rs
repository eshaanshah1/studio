//! A band: what a mod says over the composer. Folded, one line on the composer's top edge (its
//! words, its moves as small buttons with their keys, the fold and the close); open, a card over
//! the composer holding what the mod drew, with the fold at its top.

use rune::{El, col, el, row, text};

use super::super::components::RowTool;
use crate::color::Colors;
use crate::{icons, radius, space, text as ty};

pub const LIP: f32 = 32.0;

/// The folded line: `name` (the mod), `words`, then `moves`, the open and the close.
pub fn lip(c: &Colors, key: &str, words: &str, more: usize, moves: Vec<El>, open: El, close: El) -> El {
    let mut r = row()
        .key(key.to_owned())
        .w_full()
        .h(LIP)
        .px(space::s3())
        .gap(space::s2())
        .items_center()
        .corners([radius::lg(), radius::lg(), 0.0, 0.0])
        .fill(c.background)
        .border_sides([1.0, 1.0, 0.0, 1.0], c.border)
        .child(icons::balanced(&icons::PLUG, 12.0, c.text_faint))
        .child(text(words.to_owned()).font(ty::small()).color(c.text_muted).truncate().grow(1.0).min_w(0.0));
    if more > 0 {
        r = r.child(text(format!("+{more}")).font(ty::small()).color(c.text_faint));
    }
    r.children(moves).child(open).child(close)
}

/// The open card: each mod's name and what it drew, the fold at the top.
pub fn card(c: &Colors, key: &str, fold: El, parts: Vec<(String, Vec<El>)>) -> El {
    let mut out = col().key(key.to_owned()).w_full().max_h(360.0).padding(space::s3()).gap(space::s3()).radius(radius::lg()).fill(c.surface).border(1.0, c.border);
    for (i, (name, drawn)) in parts.into_iter().enumerate() {
        let mut head = row().w_full().gap(space::s2()).items_center().child(icons::balanced(&icons::PLUG, 12.0, c.text_faint)).child(text(name).font(ty::small()).color(c.text_faint)).child(el().grow(1.0));
        if i == 0 {
            head = head.child(fold.clone());
        }
        out = out.child(col().w_full().gap(space::s2()).child(head).children(drawn));
    }
    out
}

/// A row tool that folds or opens the band.
pub fn fold(c: &Colors, key: &str, open: bool) -> El {
    RowTool::new(key.to_owned(), if open { &icons::CHEVRON_DOWN } else { &icons::CHEVRON_UP }, if open { "Fold to one line" } else { "Open it" }).build(c)
}
