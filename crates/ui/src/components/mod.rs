//! Components, each built only from the tokens. Each returns an [`rune::El`]; the app adds what
//! happens on press with `.on_press(..)` (Segmented takes a callback, since it has a press per
//! option).

pub mod button;
pub mod card;
pub mod caret;
pub mod input;
pub mod segmented;
pub mod switch;

pub use button::{Button, Kind};
pub use card::card;
pub use caret::{Shape, caret};
pub use input::{Look, input};
pub use segmented::{segmented, segmented_fill};
pub use switch::switch;

use rune::Spring;

/// How controls move between states.
pub const MOTION: Spring = rune::tok::motion::SNAPPY;
