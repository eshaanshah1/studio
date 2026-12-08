//! A stepper: a number stepped in place (days to keep, emulators at once). − and + as row tools
//! either side of the value, inside the flat field's hairline, as tall as a button. The app
//! words the value ("30 days", "no cap") and says what a step does.

use std::rc::Rc;

use rune::{El, row, text};

use super::RowTool;
use super::button::HEIGHT;
use crate::color::Colors;
use crate::{icons, radius, space, text as ty};

/// `value` as the app words it; `step` runs with −1 or +1. An end that cannot go further is
/// `at_least` / `at_most`, and its tool is faint.
pub fn stepper<S: 'static>(c: &Colors, key: &str, label: &str, value: &str, at_least: bool, at_most: bool, step: impl Fn(&mut S, i32) + 'static) -> El {
    let step = Rc::new(step);
    let (less, more) = (step.clone(), step);
    let tool = |k: &str, icon: &'static rune::Icon, name: &str, end: bool| RowTool::new(format!("{key}/{k}"), icon, name.to_owned()).build(c).opacity(if end { 0.35 } else { 1.0 });
    row()
        .key(key.to_owned())
        .role("spinbutton")
        .label(label.to_owned())
        .h(HEIGHT)
        .px(space::s0_5())
        .gap(space::s1())
        .items_center()
        .radius(radius::sm())
        .border(1.0, c.border)
        .child(tool("less", &icons::SUBTRACT, "Less", at_least).on_press(move |s: &mut S| if !at_least { less(s, -1) }))
        .child(text(value.to_owned()).font(ty::body()).color(c.text).single_line().px(space::s1()))
        .child(tool("more", &icons::ADD, "More", at_most).on_press(move |s: &mut S| if !at_most { more(s, 1) }))
}
