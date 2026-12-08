//! Where a frame draws its pages, read from its painter stream: each web slot's rect, clip,
//! opacity and paint position, and what Rune paints over it afterwards, which keeps the pointer
//! from reaching the page there.
#![cfg_attr(not(any(test, target_os = "macos")), allow(dead_code))]

use crate::render::{Instance, Kind};

/// What Rune paints over one page, at most: more merge into their bounds.
const MAX_OVER: usize = 16;

/// One page's slot in a frame, in window device pixels.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct WebDraw {
    /// The page's id (`WebView::url` numbers them).
    pub(crate) id: u32,
    /// x, y, width, height.
    pub(crate) rect: [f32; 4],
    /// x0, y0, x1, y1 the slot is cut to.
    pub(crate) clip: [f32; 4],
    /// Paint opacity the hole erases with.
    pub(crate) opacity: f32,
    /// Inside an isolated layer, where no hole reaches the window.
    pub(crate) layered: bool,
    /// x0, y0, x1, y1 of what Rune paints over the visible part afterwards.
    pub(crate) over: Vec<[f32; 4]>,
}

impl WebDraw {
    /// The part of the page that shows, x0, y0, x1, y1, or `None`.
    pub(crate) fn visible(&self) -> Option<[f32; 4]> {
        let r = self.rect;
        let v = [r[0].max(self.clip[0]), r[1].max(self.clip[1]), (r[0] + r[2]).min(self.clip[2]), (r[1] + r[3]).min(self.clip[3])];
        (v[2] > v[0] && v[3] > v[1] && self.opacity > 0.001).then_some(v)
    }
}

fn meet(a: [f32; 4], b: [f32; 4]) -> Option<[f32; 4]> {
    let m = [a[0].max(b[0]), a[1].max(b[1]), a[2].min(b[2]), a[3].min(b[3])];
    (m[2] > m[0] && m[3] > m[1]).then_some(m)
}

/// Whether an instance paints pixels that hide what is under it: fills, text, images and shadows,
/// not empty boxes or rings (a page's own focus ring stays clickable through).
fn covers(i: &Instance) -> bool {
    match i.kind() {
        Some(Kind::Image) => true,
        Some(Kind::Layer | Kind::LayerEnd | Kind::Effect | Kind::BackdropBlur) | None => false,
        Some(_) => i.fill[3] > 0.02,
    }
}

/// The pages a frame's `instances` draw, in paint order, with what paints over each.
pub(crate) fn scan(instances: &[Instance]) -> Vec<WebDraw> {
    let mut out: Vec<(usize, WebDraw)> = Vec::new();
    let mut depth = 0u32;
    for (at, i) in instances.iter().enumerate() {
        match i.kind() {
            Some(Kind::Layer) => depth += 1,
            Some(Kind::LayerEnd) => depth = depth.saturating_sub(1),
            Some(Kind::Effect) if i.effect_mark() == Some(super::WEB_MARK) => out.push((at, WebDraw {
                id: i.uv[0] as u32,
                rect: i.rect,
                clip: i.clip,
                opacity: i.fill[3].clamp(0.0, 1.0),
                layered: depth > 0,
                over: Vec::new(),
            })),
            _ => {}
        }
    }
    if out.is_empty() { return Vec::new(); }
    let first = out[0].0;
    for (at, i) in instances.iter().enumerate().skip(first + 1) {
        if !covers(i) { continue; }
        let b = i.layer_bounds();
        for (slot, draw) in out.iter_mut() {
            if at <= *slot { break; }
            let Some(v) = draw.visible() else { continue };
            let Some(m) = meet(b, v) else { continue };
            if draw.over.len() < MAX_OVER {
                draw.over.push(m);
            } else if let Some(last) = draw.over.last_mut() {
                *last = [last[0].min(m[0]), last[1].min(m[1]), last[2].max(m[2]), last[3].max(m[3])];
            }
        }
    }
    out.into_iter().map(|(_, d)| d).collect()
}

/// Where a pointer reaches a page, in window points: each shown page's visible part, less what
/// Rune paints over it.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Gate {
    pub(crate) pages: Vec<([f64; 4], Vec<[f64; 4]>)>,
}

impl Gate {
    /// The gate for `draws` whose pages show (`shows`), at `scale` device pixels per point.
    pub(crate) fn new(draws: &[WebDraw], scale: f32, shows: impl Fn(u32) -> bool) -> Gate {
        let s = f64::from(scale.max(1e-3));
        let pt = |r: [f32; 4]| r.map(|v| f64::from(v) / s);
        let pages = draws.iter()
            .filter(|d| !d.layered && shows(d.id))
            .filter_map(|d| Some((pt(d.visible()?), d.over.iter().map(|&o| pt(o)).collect())))
            .collect();
        Gate { pages }
    }

    /// Whether a page takes the pointer at `p` (window points from the top left).
    pub(crate) fn takes(&self, p: [f64; 2]) -> bool {
        let inside = |r: &[f64; 4]| p[0] >= r[0] && p[0] < r[2] && p[1] >= r[1] && p[1] < r[3];
        self.pages.iter().any(|(page, over)| inside(page) && !over.iter().any(inside))
    }
}
