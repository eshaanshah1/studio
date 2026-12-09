//! Diff palette, colours, typography, and gutter metrics derived from [`Kit`].

use std::hash::{Hash, Hasher};

use rune::{Anim, Color, El, Icon, TextStyle};

use super::DiffView;
use crate::Kit;
use crate::diff::model::LineKind;
use crate::diff::state::{GAP_H, LINE_H};
use crate::syntax::SyntaxTheme;
use crate::tokens::palette::tint;

/// Colours and type, from the kit's palette so themes restyle them.
pub(super) struct Look {
    pub(super) font: TextStyle,
    pub(super) label: TextStyle,
    pub(super) small: TextStyle,
    /// [`FoldRow::LineInfo`]'s count: the interface face at the code's size, on the row's height.
    pub(super) separator_text: TextStyle,
    /// [`FoldRow::LineInfo`]'s row: the background 2% toward black, 5% toward white in dark
    /// (OpenCode's `--diffs-bg-separator-override`).
    pub(super) separator: Color,
    /// The advance of a mono column.
    pub(super) adv: f32,
    pub(super) bg: Color,
    pub(super) text: Color,
    pub(super) muted: Color,
    pub(super) faint: Color,
    pub(super) border: Color,
    pub(super) header_bg: Color,
    pub(super) hover: Color,
    pub(super) hover_motion: Option<(Anim, Anim)>,
    pub(super) add: Tints,
    pub(super) del: Tints,
    pub(super) gap_bg: Color,
    pub(super) empty_bg: Color,
    pub(super) selected: Color,
    pub(super) selected_gutter: Color,
    pub(super) selection: Color,
    pub(super) accent: Color,
    pub(super) on_accent: Color,
    pub(super) triangle_down: &'static Icon,
    pub(super) triangle_right: &'static Icon,
    pub(super) syntax: SyntaxTheme,
    pub(super) indicator: Indicator,
    pub(super) empty_side: EmptySide,
    /// The stripes on an [`EmptySide::Hatched`] side.
    pub(super) hatch: Color,
    pub(super) diffstat: bool,
    /// Whether the gutter holds line numbers.
    pub(super) numbers: bool,
    /// Space between one file and the next, in the page's colour.
    pub(super) file_gap: f32,
    pub(super) page: Color,
    /// Each file drawn as its own card with corners this round, on the page's colour.
    pub(super) card: Option<f32>,
    /// Changes when anything above does, for memoised rows.
    pub(super) version: u64,
}

/// What an app overrides in a [`Look`] through [`DiffView`]'s builder.
#[derive(Default)]
pub(super) struct LookSpec {
    syntax_theme: Option<SyntaxTheme>,
    code_font: Option<TextStyle>,
    indicator: Indicator,
    emphasis: Emphasis,
    empty_side: EmptySide,
    diffstat: bool,
    no_numbers: bool,
    band: Option<Color>,
    empty: Option<Color>,
    strength: Option<(f32, f32)>,
    file_gap: f32,
    card: Option<f32>,
}

/// What marks a line as added or removed, besides its tint.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Indicator {
    /// A coloured bar down the gutter's left edge.
    #[default]
    Bars,
    /// A `+` or `−` in the line's colour between the numbers and the code, as `diff` prints it.
    Signs,
    /// Only the tints.
    None,
}

/// Where a changed line's colour sits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Emphasis {
    /// The whole line tinted, the changed words a step further.
    #[default]
    Lines,
    /// The line tinted faintly and the changed words strongly, so the eye lands on the edit.
    Words,
}

/// How a split view fills the side a line doesn't have.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum EmptySide {
    /// A flat, slightly darker fill.
    #[default]
    Plain,
    /// Fine diagonal stripes, so the gap reads as "nothing here" rather than a blank line.
    Hatched,
}

/// A line height of 0 means 1.25 × size in [`TextStyle`]; rows need the number.
fn resolve_line_height(font: TextStyle) -> TextStyle {
    let line_height = if font.line_height > 0.0 { font.line_height } else { (font.size * 1.25).ceil() };
    TextStyle { line_height, ..font }
}

impl<S: 'static> DiffView<S> {
    /// Override the syntax highlighting palette (by default [`SyntaxTheme::from_kit`]).
    ///
    /// ```
    /// # use rune_kit::{Kit, diff::{DiffState, DiffView}};
    /// # struct App { diff: DiffState }
    /// # let s = &App { diff: DiffState::default() };
    /// # let k = Kit::neutral(true);
    /// use rune::Color;
    /// use rune_kit::syntax::{Syntax, SyntaxTheme};
    ///
    /// let theme = SyntaxTheme::from_kit(&k).with(Syntax::Keyword, Color { r: 0.9, g: 0.3, b: 0.6, a: 1.0 });
    /// # let _ =
    /// DiffView::new(|s: &App| &s.diff, |s: &mut App| &mut s.diff)
    ///     .syntax_theme(theme)
    ///     .build(s, &k)
    /// # ;
    /// ```
    pub fn syntax_theme(mut self, theme: SyntaxTheme) -> Self {
        self.look.syntax_theme = Some(theme);
        self
    }

    /// The face code and line numbers draw in (by default the kit's mono at 13 pt on 20 pt
    /// lines). Each code line is the font's line height tall (1.25 × size when it is 0), and
    /// horizontal scroll extents and line-number gutters follow the font's measured glyph widths.
    ///
    /// ```
    /// # use rune_kit::{Kit, diff::{DiffState, DiffView}};
    /// # struct App { diff: DiffState }
    /// # let s = &App { diff: DiffState::default() };
    /// # let k = Kit::neutral(true);
    /// use rune::TextStyle;
    ///
    /// # let _ =
    /// DiffView::new(|s: &App| &s.diff, |s: &mut App| &mut s.diff)
    ///     .code_font(TextStyle { size: 12.0, line_height: 20.0, ..k.ty.mono })
    ///     .build(s, &k)
    /// # ;
    /// ```
    pub fn code_font(mut self, font: TextStyle) -> Self {
        self.look.code_font = Some(font);
        self
    }

    /// What marks an added or removed line besides its tint (by default [`Indicator::Bars`]).
    pub fn indicator(mut self, indicator: Indicator) -> Self {
        self.look.indicator = indicator;
        self
    }

    /// Whether the colour sits on whole lines or on the changed words (by default
    /// [`Emphasis::Lines`]).
    pub fn emphasis(mut self, emphasis: Emphasis) -> Self {
        self.look.emphasis = emphasis;
        self
    }

    /// How a split view fills the side a line doesn't have (by default [`EmptySide::Plain`]).
    pub fn empty_side(mut self, empty_side: EmptySide) -> Self {
        self.look.empty_side = empty_side;
        self
    }

    /// How far a changed line's fill moves from the background toward its green or red, and
    /// its changed words' fill (0 to 1; by default 0.13 and 0.32 in dark, 0.1 and 0.27 in
    /// light, less on lines under [`Emphasis::Words`]). The gutter sits halfway between the line
    /// and the words.
    pub fn tint_strength(mut self, line: f32, word: f32) -> Self {
        self.look.strength = Some((line, word));
        self
    }

    /// Space between one file and the next, in the page's colour, so each file reads as its own
    /// block (by default none: a hairline).
    pub fn file_gap(mut self, gap: f32) -> Self {
        self.look.file_gap = gap.max(0.0);
        self
    }

    /// Draw each file as its own card on the page's colour: the header's top corners and the
    /// file's last ones `radius` round, a hairline round it, and [`Self::file_gap`] between
    /// cards (by default files run on in one panel).
    pub fn cards(mut self, radius: f32) -> Self {
        self.look.card = Some(radius.max(0.0));
        self
    }

    /// The fill of folded unchanged lines (by default the background a step toward white in
    /// dark, black in light).
    pub fn band_fill(mut self, color: Color) -> Self {
        self.look.band = Some(color);
        self
    }

    /// The fill of the side a split line doesn't have (by default the background a step
    /// toward the text).
    pub fn empty_fill(mut self, color: Color) -> Self {
        self.look.empty = Some(color);
        self
    }

    /// Five squares after a file's counts, split between added and removed in proportion.
    pub fn diffstat(mut self, on: bool) -> Self {
        self.look.diffstat = on;
        self
    }

    /// Line numbers in the gutter (on by default). Off suits a change whose numbers mean
    /// nothing, such as an edit known only by its text: the gutter keeps its bar or signs.
    pub fn line_numbers(mut self, on: bool) -> Self {
        self.look.no_numbers = !on;
        self
    }
}

#[derive(Clone, Copy)]
pub(super) struct Tints {
    pub(super) line: Color,
    pub(super) gutter: Color,
    pub(super) word: Color,
    pub(super) number: Color,
    pub(super) bar: Color,
    pub(super) count: Color,
}

impl Look {
    pub(super) fn new(k: &Kit, spec: LookSpec) -> Look {
        let c = &k.c;
        let bg = c.bg_base;
        let dark = k.dark;
        // (line, gutter, word) strengths toward the hue, dark and light.
        let (line, gutter, word) = match (spec.emphasis, dark) {
            (Emphasis::Lines, true) => (0.13, 0.2, 0.32),
            (Emphasis::Lines, false) => (0.1, 0.17, 0.27),
            (Emphasis::Words, true) => (0.06, 0.1, 0.4),
            (Emphasis::Words, false) => (0.05, 0.08, 0.32),
        };
        let (line, gutter, word) = match spec.strength {
            Some((line, word)) => (line, (line + word) / 2.0, word),
            None => (line, gutter, word),
        };
        let tints = |hue: Color, fg: Color| Tints {
            line: tint(bg, hue, line),
            gutter: tint(bg, hue, gutter),
            word: tint(bg, hue, word),
            number: tint(c.text_muted, hue, 0.7),
            bar: hue,
            count: fg,
        };
        let font = spec.code_font.map_or(TextStyle { size: 13.0, line_height: LINE_H, ..k.ty.mono }, resolve_line_height);
        let info = c.info.icon;
        let mut look = Look {
            font,
            label: TextStyle { size: 13.0, line_height: 20.0, ..k.ty.ui_medium },
            small: TextStyle { size: 12.0, line_height: 16.0, ..k.ty.mono },
            separator_text: TextStyle { size: font.size, line_height: GAP_H, ..k.ty.ui },
            separator: spec.band.unwrap_or_else(|| tint(bg, if dark { c.white } else { Color::BLACK }, if dark { 0.05 } else { 0.02 })),
            adv: crate::diff::state::mono_advance(font),
            bg,
            text: c.text_base,
            muted: c.text_muted,
            faint: c.text_faint,
            border: c.border_weak,
            header_bg: c.layer_01,
            hover: k.alpha(c.text_base, if dark { 0.06 } else { 0.035 }),
            hover_motion: k.motion.hover,
            add: tints(c.success.icon, c.success.fg),
            del: tints(c.danger.icon, c.danger.fg),
            gap_bg: spec.band.unwrap_or_else(|| tint(bg, info, if dark { 0.1 } else { 0.06 })),
            empty_bg: spec.empty.unwrap_or_else(|| tint(bg, c.text_base, if dark { 0.03 } else { 0.025 })),
            selected: tint(bg, info, if dark { 0.2 } else { 0.14 }),
            selected_gutter: tint(bg, info, if dark { 0.32 } else { 0.26 }),
            selection: k.selection(),
            accent: info,
            on_accent: c.white,
            triangle_down: k.glyph.triangle_down,
            triangle_right: k.glyph.triangle_right,
            syntax: spec.syntax_theme.unwrap_or_else(|| SyntaxTheme::from_kit(k)),
            indicator: spec.indicator,
            empty_side: spec.empty_side,
            hatch: Color::TRANSPARENT,
            diffstat: spec.diffstat,
            numbers: !spec.no_numbers,
            file_gap: spec.file_gap,
            page: c.page,
            card: spec.card,
            version: 0,
        };
        look.hatch = tint(look.empty_bg, c.text_base, if dark { 0.08 } else { 0.07 });
        let mut h = std::hash::DefaultHasher::new();
        for c in [look.bg, look.text, look.add.bar, look.del.bar, look.add.line, look.accent, look.header_bg, look.separator, look.gap_bg, look.empty_bg] {
            [c.r, c.g, c.b, c.a].map(f32::to_bits).hash(&mut h);
        }
        look.font.hash(&mut h);
        look.adv.to_bits().hash(&mut h);
        look.syntax.hash(&mut h);
        (look.indicator, look.empty_side, look.diffstat, look.numbers, look.file_gap.to_bits(), look.card.map(f32::to_bits)).hash(&mut h);
        [look.page.r, look.page.g, look.page.b, look.page.a].map(f32::to_bits).hash(&mut h);
        crate::tokens::kit::hash_anim_pair(look.hover_motion, &mut h);
        look.version = h.finish();
        look
    }

    pub(super) fn apply_hover_motion(&self, e: El) -> El {
        match self.hover_motion {
            Some((enter, exit)) => e.token_hover_motion(enter, exit),
            None => e,
        }
    }

    pub(super) fn tints(&self, kind: LineKind) -> Option<&Tints> {
        match kind {
            LineKind::Added => Some(&self.add),
            LineKind::Removed => Some(&self.del),
            LineKind::Context => None,
        }
    }

    pub(super) fn gutter_fill(&self, kind: LineKind, selected: bool) -> Color {
        match (selected, self.tints(kind)) {
            (true, _) => self.selected_gutter,
            (false, Some(t)) => t.gutter,
            (false, None) => self.bg,
        }
    }

    /// Width of the bar at the gutter's left edge: none unless [`Indicator::Bars`].
    pub(super) fn lead(&self) -> f32 {
        if self.indicator == Indicator::Bars { super::BAR } else { 0.0 }
    }

    /// Width of the sign column after the numbers: none unless [`Indicator::Signs`].
    pub(super) fn sign_w(&self) -> f32 {
        if self.indicator == Indicator::Signs { (self.adv + 8.0).ceil() } else { 0.0 }
    }

    /// The height of [`Row::End`](crate::diff::state::Row): the card's foot, and the gap when
    /// another file follows.
    pub(super) fn end_h(&self, last: bool) -> f32 {
        self.card.unwrap_or(0.0) + if last { 0.0 } else { self.file_gap }
    }

    /// The height of a code line: the code font's line height.
    pub(super) fn line_h(&self) -> f32 { self.font.line_height }

    /// Where the 16 pt comment button sits in a line's gutter: centred on the first line.
    pub(super) fn plus_y(&self) -> f32 { ((self.line_h() - 16.0) / 2.0).max(0.0) }

    /// One line-number column for numbers of `digits` digits; none without numbers.
    pub(super) fn number_w(&self, digits: u32) -> f32 {
        if self.numbers { (digits as f32 * self.adv + 16.0).ceil() } else { 0.0 }
    }
}
