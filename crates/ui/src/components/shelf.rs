//! A shelf: the one surface that opens above the composer, its full width, for what is being
//! typed (a `/` command, an `@` mention, a mod's suggestion) or was set aside (the stash). Built
//! as rune-kit's [`PopupList`] (focus stays in the field; the app moves the lit row and takes a
//! row on Return or Tab), drawn in the menu's look: the surface with the page's hairline, the soft
//! shadow, the large radius, rows with the menu's radius. Build the list with rune-kit's builder,
//! anchored to the composer, then hand it here.

use rune::{El, Shadow, Span, rich};
pub use rune_kit::{PopupItem, PopupList};
use rune_kit::{Placement, PopupRowMetrics};

use crate::color::Colors;
use crate::kit::kit;
use crate::{radius, space, text as ty};

/// How tall a shelf grows before it scrolls.
pub const MAX_HEIGHT: f32 = 280.0;

/// Mounts `list` in `layer`, `width` wide (the composer's) over its anchor. `row_height` is for
/// rows of two lines (a stashed draft and what it carries); None keeps the kit's.
pub fn shelf<S: 'static>(c: &Colors, list: PopupList<S>, width: f32, row_height: Option<f32>, layer: &mut Vec<El>) {
    let mut k = kit(c);
    k.radius.md = radius::lg();
    k.radius.sm = radius::md();
    k.ring = None;
    k.elevation.floating = vec![
        Shadow { spread: 1.0, color: c.border, inset: true, ..Shadow::default() },
        Shadow { y: 8.0, blur: 24.0, color: c.shadow, ..Shadow::default() },
    ];
    if let Some(h) = row_height {
        k.metrics.popup_row = Some(PopupRowMetrics { height: h, radius: radius::md() });
    }
    list.placement(Placement::TopStart)
        .gutter(space::s2())
        .width(width)
        .max_height(MAX_HEIGHT)
        .padding(space::s1())
        .row_radius(radius::md())
        .surface_fill(c.surface)
        .build(&k, layer);
}

/// A row's words with the characters a query found (`hits`, byte offsets) in the text's ink and
/// the rest muted; with nothing found, all of it in the text's ink. The answer to what was typed,
/// in ink rather than a colour.
pub fn marked(c: &Colors, words: &str, hits: &[usize]) -> El {
    let spans = hits.iter().filter(|&&h| h < words.len() && words.is_char_boundary(h)).map(|&h| {
        let end = (h + 1..=words.len()).find(|&e| words.is_char_boundary(e)).unwrap_or(words.len());
        Span::new(h, end).color(c.text)
    });
    rich(words.to_owned(), spans.collect()).font(ty::body()).color(if hits.is_empty() { c.text } else { c.text_muted }).single_line()
}
