//! Where a browser host puts a page's `<iframe>`: its slot from the frame's painter stream
//! ([`WebDraw`]) in the overlay's CSS pixels, the box it is cut to, and what Rune paints over it
//! cut out of that box, so a popup drawn over the page stays on top and takes the pointer there.
#![cfg_attr(not(any(test, target_arch = "wasm32")), allow(dead_code))]

use super::WebDraw;

/// Most pieces the cut-out box splits into; past it, the rest of what paints over the page is
/// left under the frame.
const MAX_PIECES: usize = 48;

/// One page's frame in an overlay over the canvas, in CSS pixels.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Place {
    /// The page's own box, x, y, width, height: the frame lays the page out at this size.
    pub(crate) rect: [f32; 4],
    /// The part of it that shows (its clip), x, y, width, height: the frame's clipping box.
    pub(crate) clip: [f32; 4],
    /// What is left of `clip` once what Rune paints over it is cut out, as x, y, width, height
    /// relative to `clip`; empty when nothing paints over it.
    pub(crate) pieces: Vec<[f32; 4]>,
    pub(crate) opacity: f32,
}

/// `draw`'s place at `scale` device pixels per CSS pixel, moved down `dy` (a document page's
/// band top), or `None` when none of it shows.
pub(crate) fn place(draw: &WebDraw, scale: f32, dy: f32) -> Option<Place> {
    let v = draw.visible()?;
    let s = scale.max(1e-3);
    let r = draw.rect;
    let css = |x: f32| round(x / s);
    let clip = [css(v[0]), css(v[1]) + dy, css(v[2] - v[0]), css(v[3] - v[1])];
    if clip[2] <= 0.0 || clip[3] <= 0.0 { return None; }
    let local = |o: [f32; 4]| [css(o[0] - v[0]), css(o[1] - v[1]), css(o[2] - v[0]), css(o[3] - v[1])];
    let cuts: Vec<[f32; 4]> = draw.over.iter().map(|&o| local(o)).collect();
    let pieces = if cuts.is_empty() { Vec::new() } else {
        let left = subtract([0.0, 0.0, clip[2], clip[3]], &cuts);
        // All of it is under Rune's paint: one empty piece, which clips the whole frame away.
        if left.is_empty() { vec![[0.0, 0.0, 0.0, 0.0]] } else { left.into_iter().map(|p| [p[0], p[1], p[2] - p[0], p[3] - p[1]]).collect() }
    };
    Some(Place { rect: [css(r[0]), css(r[1]) + dy, css(r[2]), css(r[3])], clip, pieces, opacity: draw.opacity })
}

fn round(v: f32) -> f32 { (v * 100.0).round() / 100.0 }

/// `base` less each of `cuts` (all x0, y0, x1, y1), as rectangles that don't overlap.
pub(crate) fn subtract(base: [f32; 4], cuts: &[[f32; 4]]) -> Vec<[f32; 4]> {
    let mut out = vec![base];
    for c in cuts {
        let mut next = Vec::with_capacity(out.len() + 4);
        for r in &out {
            let m = [r[0].max(c[0]), r[1].max(c[1]), r[2].min(c[2]), r[3].min(c[3])];
            if m[2] <= m[0] || m[3] <= m[1] { next.push(*r); continue; }
            // Above, below, then left and right of the cut within its band.
            if m[1] > r[1] { next.push([r[0], r[1], r[2], m[1]]); }
            if m[3] < r[3] { next.push([r[0], m[3], r[2], r[3]]); }
            if m[0] > r[0] { next.push([r[0], m[1], m[0], m[3]]); }
            if m[2] < r[2] { next.push([m[2], m[1], r[2], m[3]]); }
        }
        if next.len() > MAX_PIECES { break; }
        out = next;
    }
    out
}

/// `pieces` as a CSS `clip-path` value, or empty for none.
pub(crate) fn clip_path(pieces: &[[f32; 4]]) -> String {
    use std::fmt::Write;
    if pieces.is_empty() { return String::new(); }
    let mut d = String::from("path('");
    for p in pieces {
        let _ = write!(d, "M{} {}h{}v{}h{}Z", p[0], p[1], p[2], p[3], -p[2]);
    }
    d.push_str("')");
    d
}
