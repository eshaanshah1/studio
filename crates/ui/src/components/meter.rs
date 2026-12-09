//! Meters: how much of something is used, small enough for a row of them in a side pane. A
//! budget is a clock (the arc is what is spent, a tick across the ring how far through its window it is); what
//! a process holds is a trace (its last minute as a line, so a build running reads as a raised
//! line and a spike as a peak). Each sits before its figure and its name, small. Neither is
//! coloured: a budget ahead of its pace takes the ink the app hands it for that.

use rune::shape::{LineCap, Path, Shape};
use rune::{Color, El, canvas, row, text};

use crate::color::Colors;
use crate::{radius, space, text as ty};

/// How big a clock is drawn.
const CLOCK: f32 = 18.0;
/// How wide a trace is drawn.
const TRACE: f32 = 44.0;

/// A budget as a clock: `spent` of it (0 to 1) as the arc, and how far `through` its window it
/// is as the hand, when it has one. `hot` is the ink for a budget ahead of its pace.
pub fn clock(c: &Colors, spent: f32, through: Option<f32>, hot: Option<Color>) -> El {
    let (r, m) = (7.0_f32, CLOCK / 2.0);
    let ink = hot.unwrap_or(c.text_muted);
    let at = |f: f32| {
        let a = std::f32::consts::TAU * f;
        (m + r * a.sin(), m - r * a.cos())
    };
    let spent = spent.clamp(0.0, 1.0);
    let track = format!("M{m} {} A{r} {r} 0 1 1 {m} {} A{r} {r} 0 1 1 {m} {}", m - r, m + r, m - r);
    let mut shape = Shape::new().view_box(CLOCK, CLOCK).stroke_path(&Path::from_svg(&track), 2.0, LineCap::Round, c.border);
    if spent > 0.0 {
        let (x1, y1) = at(spent.min(0.999));
        let large = if spent > 0.5 { 1 } else { 0 };
        let arc = format!("M{m} {} A{r} {r} 0 {large} 1 {x1} {y1}", m - r);
        shape = shape.stroke_path(&Path::from_svg(&arc), 2.0, LineCap::Round, ink);
    }
    if let Some(t) = through {
        // A tick across the ring where the window's clock is, in full ink: spent past it is ahead
        // of pace, as the web's `ART.clock` draws it.
        let (x, y) = at(t.clamp(0.0, 1.0));
        let along = |k: f32| (m + (x - m) * k, m + (y - m) * k);
        let ((x0, y0), (x1, y1)) = (along(0.55), along(1.25));
        shape = shape.stroke_path(&Path::from_svg(&format!("M{x0} {y0} L{x1} {y1}")), 1.25, LineCap::Round, c.text);
    }
    canvas(shape).size(CLOCK, CLOCK)
}

/// What a process held over its last minute, each sample 0 to 1 of the trace's height. Fewer
/// than two samples draw a flat line.
pub fn trace(c: &Colors, samples: &[f32]) -> El {
    let h = CLOCK;
    let pts: Vec<f32> = if samples.len() < 2 { vec![0.0, 0.0] } else { samples.to_vec() };
    let step = TRACE / (pts.len() as f32 - 1.0);
    let d: String = pts.iter().enumerate().map(|(i, v)| format!("{}{} {} ", if i == 0 { "M" } else { "L" }, i as f32 * step, h - 2.0 - v.clamp(0.0, 1.0) * (h - 4.0))).collect();
    canvas(Shape::new().view_box(TRACE, h).stroke_path(&Path::from_svg(&d), 1.25, LineCap::Round, c.text_muted)).size(TRACE, h)
}

/// A meter with its figure and its name after it: "42% Context". `hot` inks the figure as the
/// clock's arc.
pub fn reading(c: &Colors, key: impl Into<String>, meter: El, value: &str, name: &str, hot: Option<Color>) -> El {
    row()
        .key(key.into())
        .h(32.0)
        .px(space::s1_5())
        .gap(space::s1_5())
        .items_center()
        .radius(radius::md())
        .child(meter)
        .child(text(value.to_owned()).font(ty::small()).color(hot.unwrap_or(c.text_muted)).single_line())
        .child(text(name.to_owned()).font(ty::small()).color(c.text_faint).single_line())
}
