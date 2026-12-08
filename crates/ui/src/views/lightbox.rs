//! A lightbox: a picture over the window. Across the top its name and facts, where it is among
//! the others (‹ 2 of 5 ›), the zoom with its readout (pressed, back to the whole picture), the
//! app's moves and the close; then the picture in its well; under it the others, the one shown
//! outlined. Drawn on the dark ground whatever the appearance, so the picture reads as itself.

use rune::{Color, El, col, el, row, text};

use super::super::components::button::{Button, Kind};
use crate::color::Colors;
use crate::{icons, radius, space, text as ty};

pub struct Lightbox {
    key: String,
    name: String,
    facts: String,
    at: Option<(usize, usize)>,
    zoom: Option<u32>,
    moves: Vec<El>,
    well: El,
    strip: Vec<(El, bool)>,
}

/// What a press in the lightbox's own bar asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    Previous,
    Next,
    ZoomIn,
    ZoomOut,
    Fit,
    Close,
}

impl Lightbox {
    /// `well` is the picture, sized and placed by the app (it pans and zooms it).
    pub fn new(key: impl Into<String>, name: impl Into<String>, well: El) -> Lightbox {
        Lightbox { key: key.into(), name: name.into(), facts: String::new(), at: None, zoom: None, moves: Vec::new(), well, strip: Vec::new() }
    }

    pub fn facts(mut self, s: impl Into<String>) -> Self {
        self.facts = s.into();
        self
    }

    /// Which of how many, zero-based; one alone shows no count.
    pub fn at(mut self, index: usize, count: usize) -> Self {
        self.at = (count > 1).then_some((index, count));
        self
    }

    /// The zoom in percent; none while it fits.
    pub fn zoom(mut self, percent: Option<u32>) -> Self {
        self.zoom = percent;
        self
    }

    pub fn action(mut self, e: El) -> Self {
        self.moves.push(e);
        self
    }

    /// The others, each a thumbnail, and whether it is the one shown.
    pub fn thumb(mut self, e: El, shown: bool) -> Self {
        self.strip.push((e, shown));
        self
    }

    pub fn build<S: 'static>(self, on: impl Fn(&mut S, Ask) + Clone + 'static) -> El {
        let c = &Colors::new(true);
        let key = self.key;
        let tool = |k: &str, icon: &'static rune::Icon, label: &str, ask: Ask| {
            let on = on.clone();
            Button::new(format!("{key}/{k}"), label.to_owned()).icon(icon).icon_only().kind(Kind::Ghost).build(c).on_press(move |s: &mut S| on(s, ask))
        };
        let rule = || el().w(1.0).h(20.0).fill(c.border);
        let mut bar = row()
            .w_full()
            .h(40.0)
            .gap(space::s2())
            .items_center()
            .child(text(self.name).font(ty::body_strong()).color(c.text).truncate().min_w(0.0))
            .child(text(self.facts).font(ty::small()).color(c.text_faint).single_line())
            .child(el().grow(1.0));
        if let Some((i, n)) = self.at {
            bar = bar.child(tool("previous", &icons::CHEVRON_LEFT, "Previous  ←", Ask::Previous)).child(text(format!("{} of {n}", i + 1)).font(ty::small()).color(c.text_muted).single_line()).child(tool("next", &icons::CHEVRON_RIGHT, "Next  →", Ask::Next)).child(rule());
        }
        let fit = on.clone();
        let readout = text(self.zoom.map_or("Fit".to_owned(), |z| format!("{z}%")))
            .key(format!("{key}/zoom"))
            .role("button")
            .label("Back to the whole picture")
            .help("Back to the whole picture  0")
            .font(ty::small())
            .color(if self.zoom.is_some() { c.text } else { c.text_muted })
            .single_line()
            .px(space::s1())
            .on_press(move |s: &mut S| fit(s, Ask::Fit));
        bar = bar.child(tool("out", &icons::ZOOM_OUT, "Zoom out  −", Ask::ZoomOut)).child(readout).child(tool("in", &icons::ZOOM_IN, "Zoom in  +", Ask::ZoomIn)).child(rule()).children(self.moves).child(tool("close", &icons::CLOSE, "Close  ⎋", Ask::Close));
        let well = el().key(format!("{key}/well")).w_full().grow(1.0).min_h(0.0).clip_rounded(radius::md()).child(self.well);
        let mut out = col().key(key.clone()).absolute(0.0, 0.0).w_full().h_full().padding(space::s6()).gap(space::s3()).fill(Color::BLACK.alpha(0.85)).child(bar).child(well);
        if self.strip.len() > 1 {
            out = out.child(row().w_full().h(56.0).gap(space::s2()).justify_center().children(self.strip.into_iter().map(|(e, shown)| {
                el().radius(radius::sm()).border(if shown { 2.0 } else { 1.0 }, if shown { c.text } else { c.border }).opacity(if shown { 1.0 } else { 0.6 }).clip_rounded(radius::sm()).child(e)
            })));
        }
        out
    }
}
