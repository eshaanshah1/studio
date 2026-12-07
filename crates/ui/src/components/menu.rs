//! A menu: rune-kit's [`Menu`] (keyboard, typeahead, submenus, flipping to the side with room,
//! focus returning to its trigger) drawn in the Studio's look. Settled 2026-12-07: checks sit
//! before the label as on macOS, and destructive items keep the red. Build the menu with
//! rune-kit's builders, then hand it here.

use rune::{El, Shadow};
pub use rune_kit::{Menu, MenuItem, Placement};

use crate::color::Colors;
use crate::kit::kit;
use crate::{radius, space};

/// `m`'s trigger. The open menu (and any open submenu) goes into `layer`, which the app mounts
/// at its root so nothing between clips it.
pub fn menu(c: &Colors, m: Menu, layer: &mut Vec<El>) -> El {
    let mut k = kit(c);
    k.radius.md = radius::lg();
    k.radius.sm = radius::sm();
    // As the select's menu: the surface with the page's hairline (drawn as an inner ring, since
    // the kit's own border is fixed at half opacity) and a soft shadow.
    k.ring = None;
    k.elevation.floating = vec![
        Shadow { spread: 1.0, color: c.border, inset: true, ..Shadow::default() },
        Shadow { y: 8.0, blur: 24.0, color: c.shadow, ..Shadow::default() },
    ];
    let m = m.surface_fill(c.surface).inner_border(0.0).padding(space::s1()).leading_checks(true);
    m.build(&k, layer)
}
