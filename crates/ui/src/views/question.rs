//! A round of questions an agent asks, one at a time. Settled 2026-12-08 (Foundry's answer
//! cards): a head that says it is a question, the moves through the round when there are
//! several, Skip, whether it takes one answer or any, where in the round you are, and the fold;
//! then the question, what it is for, and its choices
//! ([`ChoiceRow`](crate::components::ChoiceRow)s, or [`ChoiceTile`](crate::components::ChoiceTile)s
//! when they carry pictures); then Next or Send when picking alone doesn't answer it. It docks
//! in the composer ([`Composer::dock`](super::composer::Composer::dock)), whose field is the
//! person's own answer. Folded, it is the question's one line, so the reply it asks about can be
//! read above it.

use rune::{El, Tx, col, el, row, text};

use crate::color::Colors;
use crate::components::{Button, Kind};
use crate::components::button::HEIGHT;
use crate::{icons, space, text as ty};

/// A move the card's head offers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move {
    Previous,
    Next,
    /// Pass on the question on screen, leaving it to the agent.
    Skip,
    Fold,
    Unfold,
}

/// How many tiles share a row.
const TILES: usize = 3;

pub struct Question {
    key: String,
    text: String,
    context: Option<String>,
    multi: bool,
    at: Option<(usize, usize)>,
    skipped: bool,
    folded: bool,
    rows: Vec<El>,
    tiles: Vec<El>,
    send: Option<El>,
    failed: Option<String>,
}

impl Question {
    pub fn new(key: impl Into<String>, text: impl Into<String>) -> Question {
        Question { key: key.into(), text: text.into(), context: None, multi: false, at: None, skipped: false, folded: false, rows: Vec::new(), tiles: Vec::new(), send: None, failed: None }
    }

    /// What the answer is for, in a quiet line under the question.
    pub fn context(mut self, s: impl Into<String>) -> Self {
        self.context = Some(s.into()).filter(|s: &String| !s.trim().is_empty());
        self
    }

    /// Takes any number of choices rather than one.
    pub fn multi(mut self, on: bool) -> Self {
        self.multi = on;
        self
    }

    /// Question `index` (from 0) of `count`, when the round has more than one.
    pub fn at(mut self, index: usize, count: usize) -> Self {
        self.at = (count > 1).then_some((index, count));
        self
    }

    /// Passed on, and nothing given on it since.
    pub fn skipped(mut self, on: bool) -> Self {
        self.skipped = on;
        self
    }

    pub fn folded(mut self, on: bool) -> Self {
        self.folded = on;
        self
    }

    /// A choice as a row.
    pub fn choice(mut self, e: El) -> Self {
        self.rows.push(e);
        self
    }

    /// A choice as a tile, [`TILES`] to a row.
    pub fn tile(mut self, e: El) -> Self {
        self.tiles.push(e);
        self
    }

    /// What sends the round when picking alone can't: Next, or Send.
    pub fn send(mut self, b: El) -> Self {
        self.send = Some(b);
        self
    }

    /// The sentence when the answer did not arrive; the round is live again.
    pub fn failed(mut self, s: impl Into<String>) -> Self {
        self.failed = Some(s.into());
        self
    }

    /// `on_move` hears the head's moves.
    pub fn build<S: 'static>(self, c: &Colors, on_move: impl Fn(&mut S, Move, &mut Tx) + Clone + 'static) -> El {
        let ghost = |key: &str, label: &str, icon: &'static rune::Icon, m: Move, on: bool| {
            let go = on_move.clone();
            let b = Button::new(format!("ask/{key}"), label).icon(icon).icon_only().kind(Kind::Ghost).build(c);
            if on { b.on_press_tx(move |s: &mut S, tx: &mut Tx| go(s, m, tx)) } else { b.opacity(0.4).disabled(true) }
        };
        let step = |at: (usize, usize)| text(format!("{}/{}", at.0 + 1, at.1)).font(ty::small()).color(c.text_faint).single_line().px(space::s1()).key("count");
        let group = col().key(self.key.clone()).role("group").label(format!("Answer the question: {}", self.text)).w_full();
        if self.folded {
            let mut line = row()
                .key("folded")
                .w_full()
                .h(HEIGHT)
                .gap(space::s2())
                .items_center()
                .child(text(self.text).font(ty::body_strong()).color(c.text).truncate().grow(1.0).min_w(0.0));
            if let Some(at) = self.at {
                line = line.child(step(at));
            }
            return group.child(line.child(ghost("unfold", "Open the question", &rune_kit::glyphs::CHEVRON_UP, Move::Unfold, true)));
        }
        let mut head = row().key("head").w_full().h(HEIGHT).gap(space::s1()).items_center().child(text("Question").font(ty::small_strong()).color(c.text_muted)).child(el().grow(1.0));
        if let Some((i, n)) = self.at {
            head = head.child(ghost("previous", "Previous question", &rune_kit::glyphs::CHEVRON_LEFT, Move::Previous, i > 0)).child(ghost("next", "Next question", &rune_kit::glyphs::CHEVRON_RIGHT, Move::Next, i + 1 < n));
        }
        let skip = on_move.clone();
        head = head
            .child(Button::new("ask/skip", if self.skipped { "Skipped" } else { "Skip" }).kind(Kind::Ghost).build(c).help("Leave this one to the agent").on_press_tx(move |s: &mut S, tx: &mut Tx| skip(s, Move::Skip, tx)))
            .child(text(if self.multi { "any" } else { "one" }).font(ty::small()).color(c.text_faint).single_line().px(space::s1()));
        if let Some(at) = self.at {
            head = head.child(step(at));
        }
        head = head.child(ghost("fold", "Fold the question", &icons::CHEVRON_DOWN, Move::Fold, true));
        let mut out = group.gap(space::s2()).child(head).child(text(self.text).font(ty::body_strong()).color(c.text).wrap().key("asked"));
        if let Some(x) = self.context {
            out = out.child(text(x).font(ty::small()).color(c.text_muted).wrap().key("context"));
        }
        if !self.rows.is_empty() {
            out = out.child(col().key("choices").w_full().gap(space::s0_5()).children(self.rows));
        }
        if !self.tiles.is_empty() {
            let mut tiles = self.tiles.into_iter().peekable();
            let mut grid = col().key("tiles").w_full().gap(space::s1_5());
            let mut i = 0;
            while tiles.peek().is_some() {
                let mut line = row().key(format!("tiles/{i}")).w_full().gap(space::s1_5());
                let mut n = 0;
                for t in tiles.by_ref().take(TILES) {
                    line = line.child(t);
                    n += 1;
                }
                // A short last row keeps the tiles the width of the rows above.
                for _ in n..TILES {
                    line = line.child(el().grow(1.0).min_w(0.0));
                }
                grid = grid.child(line);
                i += 1;
            }
            out = out.child(grid);
        }
        if let Some(b) = self.send {
            out = out.child(row().key("send").pt(space::s1()).child(b));
        }
        if let Some(f) = self.failed {
            out = out.child(text(f).font(ty::body()).color(c.text).wrap().key("failed"));
        }
        out
    }
}
