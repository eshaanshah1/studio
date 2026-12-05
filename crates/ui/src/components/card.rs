//! A card: a surface one step above the page, with a hairline edge.

use rune::{El, col};

use crate::color::Colors;
use crate::{radius, space};

/// An empty card; add children and change its padding as the content needs.
pub fn card(c: &Colors, key: impl Into<String>) -> El {
    col().key(key.into()).padding(space::s5()).gap(space::s2()).radius(radius::xl()).fill(c.surface).border(1.0, c.border)
}
