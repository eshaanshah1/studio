//! A select: the chosen value with a chevron; pressed, its options open in a menu beneath it.
//!
//! The app owns whether it's open: `toggle` runs when the value is pressed, and `pick` with the
//! index of an option, which should also close it.

use std::rc::Rc;

use rune::{Align, Color, Cursor, El, Icon, Side, col, el, row, text};

use super::button::{HEIGHT, secondary};
use crate::color::Colors;
use crate::{radius, space, text as ty};

/// How the value sits. Settled 2026-12-05: Edges where the choice should draw attention, Ghost
/// (flat) everywhere else, like a properties panel; Sunk was tried and dropped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trigger {
    /// Raised, like a secondary button.
    Edges,
    /// Just the value and chevron; a fill on hover and while open.
    Ghost,
}

/// One option: its words, and an icon before them if it helps. A plain `&str` is an option too.
#[derive(Clone, Copy, Debug)]
pub struct Choice<'a> {
    pub label: &'a str,
    pub icon: Option<&'static Icon>,
}

impl<'a> Choice<'a> {
    pub fn new(label: &'a str) -> Choice<'a> {
        Choice { label, icon: None }
    }

    pub fn icon(mut self, i: &'static Icon) -> Self {
        self.icon = Some(i);
        self
    }
}

/// What [`select`] takes as its options: `&str`, or [`Choice`] for one with an icon.
pub trait AsChoice {
    fn choice(&self) -> Choice<'_>;
}

impl AsChoice for &str {
    fn choice(&self) -> Choice<'_> {
        Choice::new(self)
    }
}

impl AsChoice for Choice<'_> {
    fn choice(&self) -> Choice<'_> {
        *self
    }
}

/// An icon (if any) then the words, in one face and colour.
fn face(o: Choice, font: rune::TextStyle, color: Color) -> El {
    let mut r = row().gap(space::s1_5()).center_y();
    if let Some(i) = o.icon {
        r = r.child(crate::icons::balanced(i, crate::icons::SIZE, color));
    }
    r.child(text(o.label.to_owned()).font(font).color(color))
}


#[allow(clippy::too_many_arguments)]
pub fn select<S: 'static>(
    c: &Colors,
    key: &str,
    label: &str,
    options: &[impl AsChoice],
    chosen: usize,
    open: bool,
    trigger: Trigger,
    toggle: impl Fn(&mut S) + 'static,
    pick: impl Fn(&mut S, usize) + 'static,
) -> El {
    let shown = options.get(chosen).map(|o| o.choice()).unwrap_or(Choice::new(""));
    let value = row()
        .key(key.to_owned())
        .role("button")
        .label(label.to_owned())
        .expanded(open)
        .focusable(true)
        .h(HEIGHT)
        .pl(space::s3())
        .pr(space::s1_5())
        .gap(space::s1_5())
        .center_y()
        .radius(radius::sm())
        .cursor(Cursor::Pointer)
        .on_press(toggle)
        .child(face(shown, ty::body(), c.text))
        .child(crate::icons::balanced(&crate::icons::CHEVRON_DOWN, crate::icons::SIZE, c.text_muted));
    let value = match trigger {
        Trigger::Ghost => value.fill(if open { c.selected } else { Color::TRANSPARENT }).hover(c.hover),
        Trigger::Edges => secondary(value.fill(c.surface), c),
    };
    if !open {
        return value;
    }

    let mut menu = col()
        .key(format!("{key}/options"))
        .role("listbox")
        .min_w(160.0)
        .padding(space::s1())
        .gap(1.0)
        .radius(radius::lg())
        // Settled 2026-12-05: the surface with a hairline and a soft shadow, chosen over a
        // raised menu with lit edges.
        .fill(c.surface)
        .border(1.0, c.border)
        .shadow(8.0, 24.0, c.shadow)
        .anchored(key.to_owned(), Side::Bottom, Align::End, 4.0)
        .raise();
    let pick = Rc::new(pick);
    for (i, o) in options.iter().enumerate() {
        let o = o.choice();
        let on = i == chosen;
        let pick = pick.clone();
        menu = menu.child(
            row()
                .key(format!("{key}/{i}"))
                .role("option")
                .label(o.label.to_owned())
                .checked(on)
                .focusable(true)
                .w_full()
                .h(HEIGHT)
                .px(space::s2())
                .gap(space::s2())
                .center_y()
                .radius(radius::sm())
                .hover(c.hover)
                .cursor(Cursor::Pointer)
                .on_press(move |s: &mut S| pick(s, i))
                .child(face(o, ty::body(), c.text).grow(1.0))
                .child(if on { crate::icons::balanced(&crate::icons::CHECKMARK, crate::icons::SIZE, c.text_muted) } else { el().size(crate::icons::SIZE, crate::icons::SIZE) }),
        );
    }
    row().child(value).child(menu)
}
