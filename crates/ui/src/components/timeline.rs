//! A timeline: a span of hours as one or more lanes of blocks, with now marked.
//!
//! One lane is a day at a glance (Cue's ribbon). Several, each labelled, compare people's days:
//! their busy time hatched, the slot being picked outlined across all of them.

use std::rc::Rc;

use rune::{Color, Cursor, Drag, El, LineCap, MagnifyEvent, Phase, Shape, WheelEvent, canvas_with, col, el, row, text};

use crate::color::Colors;
use crate::{radius, space, text as ty};

/// How a block is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockStyle {
    /// Filled: a meeting.
    Solid,
    /// Hatched: time that's taken, without saying by what.
    Busy,
    /// A dashed outline: where something would go.
    Ghost,
}

/// A stretch of time on a lane, in hours (10.5 is 10:30).
#[derive(Clone, Debug)]
pub struct Block {
    pub start: f32,
    pub end: f32,
    pub color: Color,
    pub style: BlockStyle,
}

impl Block {
    pub fn new(start: f32, end: f32, color: Color) -> Block {
        Block { start, end, color, style: BlockStyle::Solid }
    }

    pub fn style(mut self, style: BlockStyle) -> Block {
        self.style = style;
        self
    }
}

/// One row of blocks, with an optional label before it.
#[derive(Clone, Debug, Default)]
pub struct Lane {
    pub label: Option<String>,
    pub blocks: Vec<Block>,
}

impl Lane {
    pub fn new(blocks: Vec<Block>) -> Lane {
        Lane { label: None, blocks }
    }

    pub fn label(mut self, label: impl Into<String>) -> Lane {
        self.label = Some(label.into());
        self
    }
}

pub struct Timeline {
    key: String,
    from: f32,
    to: f32,
    width: f32,
    lanes: Vec<Lane>,
    now: Option<f32>,
    pick: Option<(f32, f32)>,
    free: Vec<(f32, f32)>,
    view: Option<(f32, f32)>,
    overview: bool,
    markers: bool,
}

/// The height of a lone lane, and of each lane among several.
const ONE: f32 = 16.0;
const EACH: f32 = 12.0;
/// The width labels get when lanes have them.
const LABEL: f32 = 48.0;
/// The narrowest span a timeline zooms to, in hours.
const MIN_SPAN: f32 = 0.5;
/// Room above the lanes for the time on the now line.
const NOW_ROOM: f32 = 18.0;

impl Timeline {
    /// Hours `from` to `to` across `width` points (labels included).
    pub fn new(key: impl Into<String>, from: f32, to: f32, width: f32) -> Timeline {
        Timeline { key: key.into(), from, to, width, lanes: Vec::new(), now: None, pick: None, free: Vec::new(), view: None, overview: false, markers: true }
    }

    pub fn lane(mut self, lane: Lane) -> Self {
        self.lanes.push(lane);
        self
    }

    /// Marks the time now, with the time printed above it.
    pub fn now(mut self, at: f32) -> Self {
        self.now = Some(at);
        self
    }

    /// Outlines a slot across every lane: the time being picked.
    pub fn pick(mut self, start: f32, end: f32) -> Self {
        self.pick = Some((start, end));
        self
    }

    /// Marks, under the lanes, the stretches when everyone is free.
    pub fn free(mut self, spans: Vec<(f32, f32)>) -> Self {
        self.free = spans;
        self
    }

    /// Shows only `from` to `to` of the timeline's hours: zoomed in. [`Timeline::build_zoomable`]
    /// reports changes to it.
    pub fn view(mut self, from: f32, to: f32) -> Self {
        self.view = Some((from, to));
        self
    }

    /// Shows the time: a line and label at each step, ticks between (on by default). Off leaves
    /// just the lanes.
    pub fn markers(mut self, on: bool) -> Self {
        self.markers = on;
        self
    }

    /// Adds, while zoomed in, a strip under the lanes with every hour in miniature and the
    /// visible ones outlined, like a browser's network overview: drag the outline to scroll, its
    /// edges to zoom.
    pub fn overview(mut self, on: bool) -> Self {
        self.overview = on;
        self
    }

    /// A timeline that doesn't move.
    pub fn build(self, c: &Colors) -> El {
        self.render::<()>(c, None)
    }

    /// A timeline you zoom (pinch, or ⌘-scroll) and scroll (a sideways swipe, or drag). `on_view`
    /// gets the hours to show next; keep them and pass them back through [`Timeline::view`].
    pub fn build_zoomable<S: 'static>(self, c: &Colors, on_view: impl Fn(&mut S, f32, f32) + 'static) -> El {
        self.render(c, Some(Rc::new(on_view) as Rc<dyn Fn(&mut S, f32, f32)>))
    }

    fn render<S: 'static>(self, c: &Colors, on_view: Option<Rc<dyn Fn(&mut S, f32, f32)>>) -> El {
        let labelled = self.lanes.iter().any(|l| l.label.is_some());
        let track_w = if labelled { self.width - LABEL } else { self.width };
        let (full_a, full_b) = (self.from, self.to);
        let (va, vb) = self.view.map_or((full_a, full_b), |(a, b)| clamp_view(a, b, full_a, full_b));
        let span = vb - va;
        let x = move |h: f32| ((h - va) / span).clamp(0.0, 1.0) * track_w;
        let lane_h = if self.lanes.len() > 1 { EACH } else { ONE };
        let gap = space::s1();
        let top = if self.now.is_some() { NOW_ROOM } else { 0.0 };
        let (major, minor) = steps(track_w / span);

        let lanes_h = self.lanes.len().max(1) as f32 * (lane_h + gap) - gap;
        let mut area = el().key(format!("{}/area", self.key)).w(track_w).h(top + lanes_h);
        // Hour lines behind the lanes.
        for h in marks(va, vb, major).filter(|_| self.markers) {
            area = area.child(el().absolute(x(h), top - 2.0).size(1.0, lanes_h + 4.0).fill(c.text.alpha(0.1)));
        }
        for (i, lane) in self.lanes.iter().enumerate() {
            let mut track = el().key(format!("{}/lane/{i}", self.key)).w(track_w).h(lane_h).radius(radius::sm()).fill(c.text.alpha(0.06));
            for b in lane.blocks.iter().filter(|b| b.end > va && b.start < vb) {
                let (bx, bw) = (x(b.start) + 1.0, (x(b.end) - x(b.start) - 2.0).max(4.0));
                track = track.child(block(b, bw, lane_h - 4.0).absolute(bx, 2.0));
            }
            area = area.child(track.absolute(0.0, top + i as f32 * (lane_h + gap)));
        }
        if let Some((a, b)) = self.pick.filter(|(a, b)| *b > va && *a < vb) {
            area = area.child(el().absolute(x(a), top - 3.0).size(x(b) - x(a), lanes_h + 6.0).radius(radius::sm()).fill(c.caret.alpha(0.12)).border(1.0, c.caret).border_dash(3.0, 3.0));
        }
        if let Some(now) = self.now.filter(|n| *n >= va && *n <= vb) {
            let label = clock(now, true);
            let lw = label.len() as f32 * 6.5 + 8.0;
            area = area
                .child(el().absolute((x(now) - lw / 2.0).clamp(0.0, track_w - lw), 0.0).size(lw, 14.0).radius(radius::sm()).fill(c.caret).center().child(text(label).font(ty::small_strong()).color(c.on_accent)))
                .child(el().absolute(x(now) - 1.0, 12.0).size(2.0, top - 12.0 + lanes_h + 4.0).radius(1.0).fill(c.caret));
        }

        // The ruler: a tick at every minor step, a longer one and the time at every major step.
        let mut ruler = el().w(track_w).h(20.0);
        if let Some(minor) = minor {
            for h in marks(va, vb, minor) {
                ruler = ruler.child(el().absolute(x(h), 0.0).size(1.0, 3.0).fill(c.text.alpha(0.2)));
            }
        }
        for h in marks(va, vb, major) {
            let label = clock(h, false);
            let lw = label.len() as f32 * 6.0;
            ruler = ruler.child(el().absolute(x(h), 0.0).size(1.0, 5.0).fill(c.text.alpha(0.35))).child(text(label).font(ty::small()).color(c.text_faint).absolute((x(h) - lw / 2.0).clamp(0.0, track_w - lw), 6.0));
        }

        let mut free = el().w(track_w).h(3.0);
        for (a, b) in self.free.iter().filter(|(a, b)| *b > va && *a < vb) {
            free = free.child(el().absolute(x(*a), 0.0).size(x(*b) - x(*a), 3.0).radius(1.5).fill(c.caret));
        }

        if let Some(on_view) = &on_view {
            area = zoomable(area, track_w, (va, vb), (full_a, full_b), on_view.clone());
        }

        let mut body = col().gap(space::s1()).child(area);
        if !self.free.is_empty() {
            body = body.child(free);
        }
        if self.markers {
            body = body.child(ruler);
        }
        let zoomed = span < full_b - full_a - 1e-3;
        if self.overview && zoomed {
            body = body.child(overview(c, &self.key, &self.lanes, track_w, (va, vb), (full_a, full_b), on_view));
        }

        if !labelled {
            return body.key(self.key);
        }
        let mut labels = col().w(LABEL).gap(gap).pt(top);
        for lane in &self.lanes {
            labels = labels.child(row().h(lane_h).center_y().child(text(lane.label.clone().unwrap_or_default()).font(ty::small()).color(c.text_muted)));
        }
        row().key(self.key).w(self.width).items_start().child(labels).child(body)
    }
}

/// Keeps a view inside the timeline's hours and no narrower than [`MIN_SPAN`].
fn clamp_view(a: f32, b: f32, lo: f32, hi: f32) -> (f32, f32) {
    let span = (b - a).clamp(MIN_SPAN.min(hi - lo), hi - lo);
    let a = a.clamp(lo, hi - span);
    (a, a + span)
}

/// The steps between labelled times and between small ticks, in hours, for `per_hour` points
/// an hour: labels at least 56 points apart, ticks at least 10.
fn steps(per_hour: f32) -> (f32, Option<f32>) {
    let major = [0.25, 0.5, 1.0, 2.0, 3.0, 6.0].into_iter().find(|s| s * per_hour >= 56.0).unwrap_or(6.0);
    let minor = [0.25, 0.5, 1.0].into_iter().find(|s| *s < major && s * per_hour >= 10.0);
    (major, minor)
}

/// Every multiple of `step` from `a` to `b`.
fn marks(a: f32, b: f32, step: f32) -> impl Iterator<Item = f32> {
    let first = (a / step).ceil() as i32;
    let last = (b / step).floor() as i32;
    (first..=last).map(move |i| i as f32 * step)
}

/// "9 AM", "9:30", or with `exact` "9:18".
fn clock(h: f32, exact: bool) -> String {
    let total = (h * 60.0).round() as i32;
    let (hr, min) = (total.div_euclid(60).rem_euclid(24), total.rem_euclid(60));
    let h12 = if hr % 12 == 0 { 12 } else { hr % 12 };
    if min == 0 && !exact {
        format!("{h12} {}", if hr < 12 { "AM" } else { "PM" })
    } else {
        format!("{h12}:{min:02}")
    }
}

/// Zooms around the pointer on pinch or ⌘-scroll, scrolls on a sideways swipe or a drag.
fn zoomable<S: 'static>(area: El, track_w: f32, (va, vb): (f32, f32), (lo, hi): (f32, f32), on_view: Rc<dyn Fn(&mut S, f32, f32)>) -> El {
    let span = vb - va;
    let zoom = move |s: &mut S, at_x: f32, factor: f32, on_view: &Rc<dyn Fn(&mut S, f32, f32)>| {
        let at = va + at_x / track_w * span;
        let next = (span / factor).clamp(MIN_SPAN.min(hi - lo), hi - lo);
        let a = at - at_x / track_w * next;
        let (a, b) = clamp_view(a, a + next, lo, hi);
        on_view(s, a, b);
    };
    let (wheel_view, pinch_view, drag_view) = (on_view.clone(), on_view.clone(), on_view);
    area.cursor(Cursor::Grab)
        .on_wheel(move |s: &mut S, w: WheelEvent, _| {
            if w.mods.cmd {
                zoom(s, w.x, (1.0 + w.dy / 200.0).max(0.2), &wheel_view);
                true
            } else if w.dx.abs() > w.dy.abs() {
                let (a, b) = clamp_view(va - w.dx / track_w * span, vb - w.dx / track_w * span, lo, hi);
                wheel_view(s, a, b);
                true
            } else {
                false
            }
        })
        .on_magnify(move |s: &mut S, m: MagnifyEvent, _| {
            zoom(s, m.x, 1.0 + m.delta, &pinch_view);
            true
        })
        .on_drag(move |s: &mut S, d: &mut Drag, _| {
            if d.phase == Phase::Down {
                d.data = va;
            }
            let a = d.data - d.dx / track_w * span;
            let (a, b) = clamp_view(a, a + span, lo, hi);
            drag_view(s, a, b);
        })
}

/// Every lane squeezed into one thin strip at full range, the visible hours outlined.
fn overview<S: 'static>(c: &Colors, key: &str, lanes: &[Lane], w: f32, (va, vb): (f32, f32), (lo, hi): (f32, f32), on_view: Option<Rc<dyn Fn(&mut S, f32, f32)>>) -> El {
    let h = 20.0;
    let x = |t: f32| (t - lo) / (hi - lo) * w;
    let mut strip = el().key(format!("{key}/overview")).w(w).h(h).radius(radius::sm()).fill(c.text.alpha(0.04));
    for (i, lane) in lanes.iter().enumerate() {
        let row_h = (h - 4.0) / lanes.len().max(1) as f32;
        for b in &lane.blocks {
            let color = if b.style == BlockStyle::Solid { b.color } else { b.color.alpha(0.4) };
            strip = strip.child(el().absolute(x(b.start), 2.0 + i as f32 * row_h).size((x(b.end) - x(b.start)).max(2.0), (row_h - 1.0).max(1.0)).radius(1.0).fill(color));
        }
    }
    let mut window = el().key(format!("{key}/overview/window")).absolute(x(va), 0.0).size((x(vb) - x(va)).max(6.0), h).radius(radius::sm()).fill(c.text.alpha(0.08)).border(1.0, c.text_muted);
    if let Some(on_view) = on_view {
        let per_pt = (hi - lo) / w;
        let span = vb - va;
        let (pan, left, right) = (on_view.clone(), on_view.clone(), on_view);
        let edge = |at: f32| el().absolute(at, 0.0).size(6.0, h).cursor(Cursor::ResizeColumn);
        window = window
            .cursor(Cursor::Grab)
            .on_drag(move |s: &mut S, d: &mut Drag, _| {
                if d.phase == Phase::Down {
                    d.data = va;
                }
                let a = d.data + d.dx * per_pt;
                let (a, b) = clamp_view(a, a + span, lo, hi);
                pan(s, a, b);
            })
            .child(edge(-3.0).on_drag(move |s: &mut S, d: &mut Drag, _| {
                if d.phase == Phase::Down {
                    d.data = va;
                }
                let a = (d.data + d.dx * per_pt).clamp(lo, vb - MIN_SPAN);
                left(s, a, vb);
            }))
            .child(edge((x(vb) - x(va)).max(6.0) - 3.0).on_drag(move |s: &mut S, d: &mut Drag, _| {
                if d.phase == Phase::Down {
                    d.data = vb;
                }
                let b = (d.data + d.dx * per_pt).clamp(va + MIN_SPAN, hi);
                right(s, va, b);
            }));
    }
    strip.child(window)
}

fn block(b: &Block, w: f32, h: f32) -> El {
    let r = 3.0;
    match b.style {
        BlockStyle::Solid => el().size(w, h).radius(r).fill(b.color),
        BlockStyle::Ghost => el().size(w, h).radius(r).border(1.0, b.color).border_dash(3.0, 2.0),
        BlockStyle::Busy => {
            let color = b.color;
            el().size(w, h).radius(r).clip_rounded(r).fill(color.alpha(0.18)).child(
                canvas_with(move |[w, h], _| {
                    let mut s = Shape::new();
                    let mut x = -h;
                    while x < w {
                        s = s.line([x, h], [x + h, 0.0], 1.25, LineCap::Butt, color);
                        x += 4.0;
                    }
                    s
                })
                .size(w, h)
                .absolute(0.0, 0.0),
            )
        }
    }
}
