//! A date and a time typed or stepped in place: rune-kit's [`DateTimeField`] (segments you type
//! into or step with the arrows, bounds, a calendar if asked for) in the Studio's look, as tall as
//! a button and in the Body face. Build the field with rune-kit's builder (its state, bounds,
//! order and hour cycle), then hand it here.

use rune::El;
pub use rune_kit::{DateOrder, DateTimeField, DateTimeFieldState, DateTimeValue, DateValue, TimeValue};

use super::button::HEIGHT;
use crate::color::Colors;
use crate::kit::kit;
use crate::{radius, text as ty};

/// `f`, drawn in the Studio's look.
pub fn date_time(c: &Colors, f: DateTimeField) -> El {
    let mut k = kit(c);
    k.radius.sm = radius::sm();
    k.radius.md = radius::sm();
    f.height(HEIGHT).text_style(ty::body()).build(&k)
}
