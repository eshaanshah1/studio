//! A diff: rune-kit's diff view (unified or split, word changes, syntax colours, folded
//! unchanged runs, selection) in the Studio's look. [`diff`] is the page of cards a review
//! reads; [`diff_bare`] is one change inside something that already names its file, and
//! [`diff_lines`] one under a row that also says how much changed.

use rune::{El, TextStyle, col, row, text};
use rune_kit::diff::{DiffState, DiffView, EmptySide, FoldRow};

use crate::color::{Colors, Oklch};
use crate::kit::kit;
use crate::radius;
use crate::space;
use crate::text as ty;

/// Green for added, red for removed, a step apart in lightness as well as hue.
fn classic(c: &Colors) -> (rune::Color, rune::Color) {
    if c.dark {
        (Oklch::new(0.76, 0.17, 150.0).color(), Oklch::new(0.70, 0.19, 25.0).color())
    } else {
        (Oklch::new(0.56, 0.16, 150.0).color(), Oklch::new(0.56, 0.20, 27.0).color())
    }
}

/// Draws the diff in `get(s)` (kept in the app's state; `get_mut` for its scroll, folds and
/// selection): each file a card on the page, a bar down the gutter of each changed line, the
/// line tinted and the changed words a step further.
pub fn diff<S: 'static>(s: &S, c: &Colors, key: &str, get: impl Fn(&S) -> &DiffState + 'static, get_mut: impl Fn(&mut S) -> &mut DiffState + 'static) -> El {
    let mut k = kit(c);
    let (added, removed) = classic(c);
    k.c.success.icon = added;
    k.c.success.fg = added;
    k.c.danger.icon = removed;
    k.c.danger.fg = removed;
    // One panel on the palette: the header on the body's step, folds and gaps a step down.
    k.c.layer_01 = c.surface;
    let view = DiffView::new(get, get_mut)
        .key(key.to_owned())
        .code_font(TextStyle { line_height: 20.0, ..ty::mono() })
        .empty_side(EmptySide::Hatched)
        .fold_row(FoldRow::LineInfo)
        .diffstat(true)
        .cards(radius::lg())
        .file_gap(space::s4())
        .tint_strength(if c.dark { 0.22 } else { 0.16 }, if c.dark { 0.42 } else { 0.34 })
        .band_fill(c.background)
        .empty_fill(c.background)
        .build(s, &k);
    col().w_full().grow(1.0).min_h(0.0).fill(c.background).padding(space::s4()).child(view)
}

/// The diff in `get(s)` with nothing of its own around it: no card, no padding, no page fill,
/// and no name in its file's row, which holds only the counts, quiet at its end. For a change
/// shown inside something that already says which file it is (a card asking to make the edit).
/// It has no line numbers, only the bar: such a change is known by its text, not where it
/// sits. It fills the height it is given and scrolls.
pub fn diff_bare<S: 'static>(s: &S, c: &Colors, key: &str, get: impl Fn(&S) -> &DiffState + Clone + 'static, get_mut: impl Fn(&mut S) -> &mut DiffState + 'static) -> El {
    let mut k = kit(c);
    let (added, removed) = classic(c);
    k.c.success.icon = added;
    k.c.success.fg = added;
    k.c.danger.icon = removed;
    k.c.danger.fg = removed;
    k.c.layer_01 = c.surface;
    let files = get.clone();
    DiffView::new(get, get_mut)
        .key(key.to_owned())
        .code_font(TextStyle { line_height: 20.0, ..ty::mono() })
        .empty_side(EmptySide::Hatched)
        .fold_row(FoldRow::LineInfo)
        .line_numbers(false)
        .tint_strength(if c.dark { 0.22 } else { 0.16 }, if c.dark { 0.42 } else { 0.34 })
        .band_fill(c.surface)
        .empty_fill(c.surface)
        // Rune keeps the file's row; here it says only how much changed.
        .file_header(move |s: &S, file, _| {
            let Some(f) = files(s).files().get(file) else { return rune::el() };
            row().w_full().h_full().px(space::s3()).items_center().justify_end().child(counts_in(added, removed, f.additions(), f.deletions()))
        })
        .build(s, &k)
}

/// How tall Rune draws a file's row in a diff (`HEADER_H` in `rune-kit`'s diff state).
const FILE_ROW: f32 = 44.0;

/// Only the lines: [`diff_bare`] without even its file's row, for a change under a row that
/// already says which file it is and how much changed ([`counts`]), as a tool's row in a
/// transcript does. Its file's row is drawn above the box it is given and clipped off, so
/// nothing sits over the first line. It fills the height it is given and scrolls.
pub fn diff_lines<S: 'static>(s: &S, c: &Colors, key: &str, get: impl Fn(&S) -> &DiffState + Clone + 'static, get_mut: impl Fn(&mut S) -> &mut DiffState + 'static) -> El {
    let view = diff_bare(s, c, key, get, get_mut);
    col().w_full().h_full().clip_rounded(0.0).child(view.pin(Some(0.0), Some(-FILE_ROW), Some(0.0), Some(0.0)))
}

/// How much a change adds and takes away, in the diff's own green and red: "+81 −0".
pub fn counts(c: &Colors, added: usize, removed: usize) -> El {
    let (add, del) = classic(c);
    counts_in(add, del, added, removed)
}

fn counts_in(add: rune::Color, del: rune::Color, added: usize, removed: usize) -> El {
    row().gap(space::s2()).items_center().child(text(format!("+{added}")).font(ty::mono()).color(add)).child(text(format!("\u{2212}{removed}")).font(ty::mono()).color(del))
}
