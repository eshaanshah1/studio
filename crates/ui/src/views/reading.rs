//! A reading: what the app answered a command with itself (`/context`, `/usage`), as a region of
//! the transcript. Its name and figure, a line under them, then a picture: a [`field`] of dots
//! handed out to what fills a budget, and its [`legend`]. Parts are told apart by how bright
//! they are, never by hue.

use rune::shape::Shape;
use rune::{Color, El, canvas, col, el, row, text};

use crate::color::Colors;
use crate::{radius, space, text as ty};

/// How wide a reading is.
pub const WIDTH: f32 = 560.0;
/// How wide what sits inside a reading is.
pub const INNER: f32 = WIDTH - 2.0 * space::S3;
/// How bright a cell nothing fills is.
pub const EMPTY: f32 = 0.07;

/// A budget as a field of dots, `cols` by `rows` in `w` by `h`, each a slice of it: `runs` are
/// each part's cells and tone (0–1, how bright), filled column by column from the left; the
/// rest are empty. `hot` inks the parts in a colour of their own (a window nearly spent).
pub fn field(c: &Colors, runs: &[(usize, f32)], cols: usize, rows: usize, w: f32, h: f32, hot: Option<Color>) -> El {
    let (px, py, dot) = (w / cols as f32, h / rows as f32, 3.4_f32.min(w / cols as f32 - 1.0));
    let ink = hot.unwrap_or(c.text);
    let mut tones: Vec<(f32, Color)> = runs.iter().flat_map(|&(n, t)| std::iter::repeat_n((t, ink), n)).collect();
    tones.resize(cols * rows, (EMPTY, c.text));
    let mut shape = Shape::new().view_box(w, h);
    for (i, (t, ink)) in tones.into_iter().enumerate().take(cols * rows) {
        let (x, y) = ((i / rows) as f32, (i % rows) as f32);
        shape = shape.rounded_rect([x * px, y * py, dot, dot], 0.6, ink.alpha(t));
    }
    canvas(shape).size(w, h)
}

/// The legend under a field: each part's tone, name and figure, two to a line.
pub fn legend(c: &Colors, items: &[(String, String, f32)]) -> El {
    let half = (INNER - space::s5()) / 2.0;
    let cell = |(name, value, tone): &(String, String, f32)| {
        row()
            .w(half)
            .gap(space::s2())
            .items_center()
            .child(el().size(6.0, 6.0).radius(1.0).fill(c.text.alpha(*tone)))
            .child(text(name.clone()).font(ty::small()).color(c.text_muted).grow(1.0).min_w(0.0).truncate())
            .child(text(value.clone()).font(ty::small()).color(c.text_faint).single_line())
    };
    col().gap(space::s0_5()).children(items.chunks(2).map(|pair| row().gap(space::s5()).children(pair.iter().map(cell))))
}

/// A window of a budget: its name, how much is spent and when it resets, and a strip of dots.
pub fn window(c: &Colors, name: &str, words: &str, full: f32, hot: Option<Color>) -> El {
    let cells = (full.clamp(0.0, 1.0) * 144.0).round() as usize;
    col()
        .gap(space::s1())
        .child(row().child(text(name.to_owned()).font(ty::small()).color(c.text_muted)).child(el().grow(1.0)).child(text(words.to_owned()).font(ty::small()).color(hot.unwrap_or(c.text_faint))))
        .child(field(c, &[(cells, 0.8)], 72, 2, INNER, 10.0, hot))
}

/// A line of small facts under a hairline, closing a reading.
pub fn foot(c: &Colors, facts: Vec<String>) -> El {
    row().w_full().pt(space::s2()).gap(space::s4()).flex_wrap().border_sides([1.0, 0.0, 0.0, 0.0], c.border).children(facts.into_iter().map(|f| text(f).font(ty::small()).color(c.text_faint).single_line()))
}

/// The card: `name` and its `figure`, `meta` under them, then `body`.
pub fn reading(c: &Colors, key: impl Into<String>, name: &str, figure: &str, meta: &str, body: Vec<El>) -> El {
    col()
        .key(key.into())
        .w(WIDTH)
        .padding(space::s3())
        .gap(space::s3())
        .radius(radius::lg())
        .fill(c.surface)
        .border(1.0, c.border)
        .child(
            col()
                .gap(space::s0_5())
                .child(row().items_end().child(text(name.to_owned()).font(ty::lead()).color(c.text)).child(el().grow(1.0)).child(text(figure.to_owned()).font(ty::body()).color(c.text)))
                .child(text(meta.to_owned()).font(ty::small()).color(c.text_faint)),
        )
        .children(body)
}

/// What a command answered as plain facts (`/status`, `/permissions`): its name in the code
/// face, then each fact's name and value, a list rather than a paragraph.
pub fn facts(c: &Colors, key: impl Into<String>, command: &str, facts: &[(String, String)]) -> El {
    col()
        .key(key.into())
        .w_full()
        .gap(space::s1_5())
        .child(text(command.to_owned()).font(ty::mono()).color(c.text_faint))
        .child(col().gap(space::s1()).children(facts.iter().map(|(k, v)| {
            row().gap(space::s3()).child(text(k.clone()).font(ty::body()).color(c.text_muted).w(space::s16() + space::s8())).child(text(v.clone()).font(ty::body()).color(c.text).wrap().grow(1.0).min_w(0.0).selectable(true))
        })))
}

/// A command the app could not answer: its name, and why, quietly.
pub fn refused(c: &Colors, key: impl Into<String>, command: &str, why: &str) -> El {
    col().key(key.into()).w_full().gap(space::s1()).child(text(command.to_owned()).font(ty::mono()).color(c.text_faint)).child(text(why.to_owned()).font(ty::body()).color(c.text_muted).wrap())
}
