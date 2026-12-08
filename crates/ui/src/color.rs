//! Colour tokens: semantic names for what a colour is for, never what it looks like. Components
//! and apps use [`Colors`] and never write a colour of their own.
//!
//! These are the tokens the Studio actually uses, no more. The values start as Rune's neutral
//! theme (what the Studio already looked like) and get tuned from here.

use rune::{Color, oklcha};

/// A colour in OKLCH: lightness `0..1`, chroma, hue in degrees, and alpha.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Oklch {
    pub l: f32,
    pub c: f32,
    pub h: f32,
    pub a: f32,
}

impl Oklch {
    pub const fn new(l: f32, c: f32, h: f32) -> Oklch {
        Oklch { l, c, h, a: 1.0 }
    }

    pub const fn alpha(self, a: f32) -> Oklch {
        Oklch { a, ..self }
    }

    pub fn color(self) -> Color {
        oklcha(self.l, self.c, self.h, self.a)
    }

    /// As CSS writes it, `oklch(14.5% 0 0)` or `oklch(100% 0 0 / 0.05)`.
    pub fn css(self) -> String {
        let num = |v: f32, places: usize| {
            let s = format!("{v:.places$}");
            let s = if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_owned() } else { s };
            if s == "-0" { "0".to_owned() } else { s }
        };
        let body = if self.c < 0.0005 {
            format!("{}% 0 0", num(self.l * 100.0, 1))
        } else {
            format!("{}% {} {}", num(self.l * 100.0, 1), num(self.c, 3), num(self.h.rem_euclid(360.0), 0))
        };
        if self.a < 1.0 { format!("oklch({body} / {})", num(self.a, 3)) } else { format!("oklch({body})") }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Surfaces,
    Text,
    Lines,
    States,
    Accent,
    Controls,
    Overlays,
    Categories,
}

impl Group {
    pub const ALL: [Group; 8] = [Group::Surfaces, Group::Text, Group::Lines, Group::States, Group::Accent, Group::Controls, Group::Overlays, Group::Categories];

    pub fn title(self) -> &'static str {
        match self {
            Group::Surfaces => "Surfaces",
            Group::Text => "Text",
            Group::Lines => "Lines",
            Group::States => "States",
            Group::Accent => "Accent",
            Group::Controls => "Controls",
            Group::Overlays => "Overlays",
            Group::Categories => "Categories",
        }
    }

    pub fn note(self) -> &'static str {
        match self {
            Group::Surfaces => "The page, and what sits one step above it: cards, panels, menus.",
            Group::Text => "Text and icons, from reading ink down to quiet hints.",
            Group::Lines => "Hairlines and dividers.",
            Group::States => "Fills laid over a row or button while it is hovered or selected, and behind the words a search found.",
            Group::Accent => "The one colour: the primary button, switches, the caret, focus. And what goes on it. Beside it, hot: the ink of something about to cost more than it looks.",
            Group::Controls => "A control's track when off, and the thumb that slides on it.",
            Group::Overlays => "What dims the page under a dialog, and the shadow under raised things.",
            Group::Categories => "Six colours that tell things apart without ranking them: calendars, timeline blocks, people. Never for actions or state.",
        }
    }
}

/// One token: its name, its group, and its value in each appearance.
#[derive(Clone, Copy, Debug)]
pub struct Token {
    pub id: &'static str,
    pub group: Group,
    pub dark: Oklch,
    pub light: Oklch,
}

impl Token {
    pub fn value(&self, dark: bool) -> Oklch {
        if dark { self.dark } else { self.light }
    }
}

const fn t(id: &'static str, group: Group, dark: Oklch, light: Oklch) -> Token {
    Token { id, group, dark, light }
}

const fn ok(l: f32, c: f32, h: f32) -> Oklch {
    Oklch::new(l, c, h)
}

const WHITE: Oklch = ok(1.0, 0.0, 0.0);
const BLACK: Oklch = ok(0.0, 0.0, 0.0);

pub const TOKENS: [Token; 23] = [
    // Settled 2026-12-05 (dark): cool grey, chosen over neutral, near-black and black.
    t("background", Group::Surfaces, ok(0.185, 0.004, 265.0), ok(0.958, 0.004, 265.0)),
    // Settled 2026-12-05 (dark): the current step, chosen over flat, subtle and lifted.
    t("surface", Group::Surfaces, ok(0.232, 0.005, 265.0), WHITE),
    t("text", Group::Text, ok(0.955, 0.003, 265.0), ok(0.225, 0.006, 265.0)),
    // Settled 2026-12-05 (dark): current, chosen over brighter, dimmer and dim.
    t("text-muted", Group::Text, ok(0.72, 0.008, 265.0), ok(0.5, 0.01, 265.0)),
    t("text-faint", Group::Text, ok(0.72, 0.008, 265.0).alpha(0.7), ok(0.5, 0.01, 265.0).alpha(0.7)),
    t("border", Group::Lines, WHITE.alpha(0.055), BLACK.alpha(0.13)),
    t("hover", Group::States, WHITE.alpha(0.05), BLACK.alpha(0.045)),
    t("selected", Group::States, WHITE.alpha(0.075), BLACK.alpha(0.065)),
    // Proposed 2026-12-08, as the person asked ("make it yellow so it's obvious"): the fill behind
    // the words a search found, as a find bar marks them. A clear yellow, greener than `hot`'s
    // amber, that the reading ink stays sharp on: see-through on the dark page, near solid on the light.
    t("found", Group::States, ok(0.86, 0.165, 100.0).alpha(0.4), ok(0.91, 0.17, 102.0).alpha(0.85)),
    // Settled 2026-12-05: navy with 20% beige mixed in (oklab), so a softened navy rather than a
    // bright blue. The same value reads on both backgrounds.
    t("accent", Group::Accent, ok(0.42, 0.073, 262.0), ok(0.42, 0.073, 262.0)),
    // Settled 2026-12-05 (dark): a brighter step of the accent, which the navy is too dim for
    // on a dark page. Light mode keeps the accent itself.
    t("caret", Group::Accent, ok(0.72, 0.12, 262.0), ok(0.42, 0.073, 262.0)),
    // Text and icons on an accent fill: the primary button's label.
    t("on-accent", Group::Accent, WHITE, WHITE),
    // Proposed 2026-12-08, for the composer's cold cache, as the person asked ("keep its colour"):
    // the web's `--hot` (#db9300 dark, #a86e00 light), the ink of something about to cost more
    // than it looks. Not a status: nothing else wears it yet.
    t("hot", Group::Accent, ok(0.718, 0.152, 74.2), ok(0.585, 0.125, 72.9)),
    t("control", Group::Controls, WHITE.alpha(0.085), ok(0.2, 0.01, 265.0).alpha(0.24)),
    t("thumb", Group::Controls, ok(0.985, 0.0, 0.0), WHITE),
    t("scrim", Group::Overlays, BLACK.alpha(0.45), BLACK.alpha(0.2)),
    t("shadow", Group::Overlays, BLACK.alpha(0.42), ok(0.2, 0.02, 265.0).alpha(0.16)),
    // Settled 2026-12-06, from Fable's proposal: between the accent's and the caret's lightness at
    // about the accent's chroma, no hue near the navy, and three lightness steps (Clay and Teal
    // low, Moss and Plum mid, Ochre and Rose high) so they stay apart for colour-blind eyes.
    t("clay", Group::Categories, ok(0.55, 0.090, 48.0), ok(0.50, 0.105, 48.0)),
    t("ochre", Group::Categories, ok(0.67, 0.090, 90.0), ok(0.62, 0.105, 90.0)),
    t("moss", Group::Categories, ok(0.61, 0.080, 145.0), ok(0.56, 0.095, 145.0)),
    t("teal", Group::Categories, ok(0.55, 0.075, 200.0), ok(0.50, 0.072, 200.0)),
    t("plum", Group::Categories, ok(0.61, 0.090, 318.0), ok(0.56, 0.105, 318.0)),
    t("rose", Group::Categories, ok(0.67, 0.085, 2.0), ok(0.62, 0.100, 2.0)),
];

/// The category colours' names, in order: [`Colors::categories`] holds their values.
pub const CATEGORIES: [&str; 6] = ["clay", "ochre", "moss", "teal", "plum", "rose"];

std::thread_local! {
    static TRIALS: std::cell::RefCell<Vec<(String, bool, Oklch)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Tries a value for a token without changing the library, for comparing options side by side
/// (the Studio sets these from `STUDIO_TRY`). Applies to colours made after it on this thread.
pub fn try_value(id: &str, dark: bool, v: Oklch) {
    TRIALS.with(|t| t.borrow_mut().push((id.to_owned(), dark, v)));
}

/// A token's value in one appearance, with any value being tried in its place.
pub fn value(id: &str, dark: bool) -> Oklch {
    let trial = TRIALS.with(|t| t.borrow().iter().rev().find(|(i, d, _)| i == id && *d == dark).map(|(_, _, v)| *v));
    trial.unwrap_or_else(|| token(id).value(dark))
}

pub fn token(id: &str) -> &'static Token {
    TOKENS.iter().find(|t| t.id == id).unwrap_or_else(|| panic!("no colour token `{id}`"))
}

/// Every token resolved for one appearance, for drawing.
#[derive(Clone, Copy, Debug)]
pub struct Colors {
    pub dark: bool,
    pub background: Color,
    pub surface: Color,
    pub text: Color,
    pub text_muted: Color,
    pub text_faint: Color,
    pub border: Color,
    pub hover: Color,
    pub selected: Color,
    /// Behind the words a search found, while the search is open.
    pub found: Color,
    pub accent: Color,
    pub on_accent: Color,
    pub caret: Color,
    /// Something about to cost more than it looks: the cold cache.
    pub hot: Color,
    pub control: Color,
    pub thumb: Color,
    pub scrim: Color,
    pub shadow: Color,
    /// Clay, Ochre, Moss, Teal, Plum, Rose: see [`CATEGORIES`].
    pub categories: [Color; 6],
}

impl Colors {
    pub fn new(dark: bool) -> Colors {
        let v = |id: &str| value(id, dark).color();
        Colors {
            dark,
            background: v("background"),
            surface: v("surface"),
            text: v("text"),
            text_muted: v("text-muted"),
            text_faint: v("text-faint"),
            border: v("border"),
            hover: v("hover"),
            selected: v("selected"),
            found: v("found"),
            accent: v("accent"),
            on_accent: v("on-accent"),
            caret: v("caret"),
            hot: v("hot"),
            control: v("control"),
            thumb: v("thumb"),
            scrim: v("scrim"),
            shadow: v("shadow"),
            categories: CATEGORIES.map(v),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn css_reads_like_css() {
        assert_eq!(Oklch::new(0.145, 0.0, 0.0).css(), "oklch(14.5% 0 0)");
        assert_eq!(Oklch::new(0.585, 0.215, 32.0).css(), "oklch(58.5% 0.215 32)");
        assert_eq!(WHITE.alpha(0.05).css(), "oklch(100% 0 0 / 0.05)");
    }

    #[test]
    fn every_token_resolves_in_both_appearances() {
        for dark in [true, false] {
            let _ = Colors::new(dark);
        }
        let mut ids: Vec<_> = TOKENS.iter().map(|t| t.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), TOKENS.len(), "token names are unique");
    }
}
