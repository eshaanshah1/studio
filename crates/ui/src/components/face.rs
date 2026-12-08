//! A face: a person's picture, round, or their initial on a category's colour when there is no
//! picture yet; a bot's corners squarer. The colour comes from the name, so a person keeps theirs.

use rune::{Color, El, Pixels, TextStyle, el, text};

use crate::color::Colors;
use crate::text as ty;

/// `name`'s face, `size` points across.
pub fn face(c: &Colors, name: &str, size: f32, picture: Option<&Pixels>, bot: bool) -> El {
    let round = if bot { size * 0.28 } else { size / 2.0 };
    if let Some(px) = picture {
        return el().size(size, size).radius(round).pixels(px);
    }
    let hash = name.bytes().fold(7u32, |h, b| h.wrapping_mul(31).wrapping_add(u32::from(b)));
    let fill = c.categories[(hash as usize) % c.categories.len()];
    let initial: String = name.chars().find(|ch| ch.is_alphanumeric()).map_or("?".into(), |ch| ch.to_uppercase().collect());
    el().size(size, size)
        .radius(round)
        .fill(fill)
        .center()
        .child(text(initial).font(TextStyle { size: size * 0.55, line_height: size, ..ty::small_strong() }).color(Color::WHITE))
}
