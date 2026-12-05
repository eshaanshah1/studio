//! Motion: Rune's springs, each with its job. A spring is a duration (seconds until it settles)
//! and a bounce (0 settles without overshoot; above 0 overshoots and comes back). Each has an
//! `_EXIT` partner for leaving, in `rune::tok::motion`.

use rune::Spring;
pub use rune::tok::motion::{DRIFT, GLIDE, INSTANT, MORPH, POP, REFLOW, SETTLE, SNAP};

/// Every spring with its job, for the Studio.
pub const SPRINGS: [(&str, Spring, &str); 8] = [
    ("INSTANT", INSTANT, "Tied to the pointer: takes the edge off a jump without lagging the hand."),
    ("SNAP", SNAP, "Small controls answering a click: switches, segmented markers, the caret."),
    ("SETTLE", SETTLE, "The default state change. Arrives and stops."),
    ("GLIDE", GLIDE, "Big surfaces travelling: drawers, sheets, pages."),
    ("REFLOW", REFLOW, "Layout moving out of the way: siblings into a gap, containers resizing."),
    ("MORPH", MORPH, "One shape becoming another: a menu out of its button."),
    ("POP", POP, "A release with a little life. Presses and confirmations only."),
    ("DRIFT", DRIFT, "Slow reveals the eye should follow. Never utility UI."),
];

/// The spring controls move on.
pub const CONTROL: Spring = SNAP;

/// [`CONTROL`]; kept as a function so components read it one way.
pub fn control() -> Spring {
    CONTROL
}
