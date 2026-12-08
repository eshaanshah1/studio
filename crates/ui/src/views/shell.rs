//! A shell command the person ran with `!`. Theirs, so on their side: the command in a bubble in
//! the code face with a firmer, neutral edge, so it reads as run rather than said; what it
//! printed in a code block across the width; while it runs, its clock and Stop; once done, how it
//! ended when that is worth saying.

use rune::{Color, El, Span, col, rich, row, text};

use crate::color::Colors;
use crate::components::button::Button;
use crate::components::meter::clock;
use crate::{icons, radius, space, text as ty};

pub enum Ran<'a> {
    /// Still running: how long for, its clock's hand (0–1), and its Stop (see [`stop`]).
    Running { took: &'a str, hand: f32, stop: El },
    /// Done; how it ended when that is worth saying ("exit 1", "stopped"), and the ink of a
    /// failure (None for an ending that is not one).
    Done { ending: Option<&'a str>, failed: Option<Color> },
}

/// A running shell's Stop, keyed `{key}/stop`: the app gives it its press.
pub fn stop(c: &Colors, key: &str) -> El {
    Button::new(format!("{key}/stop"), "Stop").build(c)
}

/// `command` and what it `printed` (its last screen).
pub fn shell(c: &Colors, key: &str, command: &str, printed: &str, ran: Ran) -> El {
    let r = radius::lg();
    let words = rich(format!("! {command}"), vec![Span::new(0, 1).color(c.text_faint)]).font(ty::mono()).color(c.text).wrap().selectable(true);
    let bubble = row().w_full().justify_end().child(col().max_w(560.0).px(space::s3()).py(space::s2()).fill(c.surface).border(1.0, c.text_faint).corners([r, r, radius::sm() / 2.0, r]).child(words));
    let mut out = col().key(key.to_owned()).w_full().gap(space::s2()).child(bubble);
    if !printed.is_empty() {
        out = out.child(col().w_full().padding(space::s3()).radius(r).fill(c.surface).border(1.0, c.border).child(text(printed.to_owned()).font(ty::mono()).color(c.text_muted).wrap().selectable(true)));
    } else if matches!(ran, Ran::Done { ending: None, .. }) {
        out = out.child(text("No output").font(ty::small()).color(c.text_muted));
    }
    match ran {
        Ran::Running { took, hand, stop } => out.child(
            row()
                .gap(space::s2())
                .items_center()
                .child(clock(c, hand, None, None))
                .child(text(took.to_owned()).font(ty::small()).color(c.text_muted))
                .child(stop),
        ),
        Ran::Done { ending: Some(how), failed } => {
            let ink = failed.unwrap_or(c.text_muted);
            let mut line = row().gap(space::s1()).items_center();
            if failed.is_some() {
                line = line.child(icons::balanced(&icons::CLOSE, 12.0, ink));
            }
            out.child(line.child(text(how.to_owned()).font(ty::small()).color(ink)))
        }
        Ran::Done { ending: None, .. } => out,
    }
}
