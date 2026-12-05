//! A segmented control: a few options side by side, one chosen.

use std::rc::Rc;

use rune::{Cursor, El, el, row, text};

use super::button::HEIGHT;
use crate::color::Colors;
use crate::{radius, space, text as ty};

/// How the control looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    /// A hairline frame; a solid pill in the text colour slides inside it, its label cut out.
    /// For a control that stands on its own.
    Ink,
    /// No frame: an accent line slides under the chosen label. For a control among others.
    Line,
}

/// `options` are the labels; `chosen` the index of the chosen one; `pick` runs with the index of
/// the one pressed. Segments fit their labels; [`segmented_fill`] shares a given width instead.
pub fn segmented<S: 'static>(c: &Colors, key: &str, label: &str, options: &[&str], chosen: usize, look: Look, pick: impl Fn(&mut S, usize) + 'static) -> El {
    build(c, key, label, options, chosen, look, pick, false)
}

/// [`segmented`], filling its parent's width with equal segments.
pub fn segmented_fill<S: 'static>(c: &Colors, key: &str, label: &str, options: &[&str], chosen: usize, look: Look, pick: impl Fn(&mut S, usize) + 'static) -> El {
    build(c, key, label, options, chosen, look, pick, true).w_full()
}

#[allow(clippy::too_many_arguments)]
fn build<S: 'static>(c: &Colors, key: &str, label: &str, options: &[&str], chosen: usize, look: Look, pick: impl Fn(&mut S, usize) + 'static, fill: bool) -> El {
    let pick = Rc::new(pick);
    let inset = 2.0;
    let mut seg = row().key(key.to_owned()).role("radiogroup").label(label.to_owned()).h(HEIGHT).gap(inset);
    if look == Look::Ink {
        seg = seg.padding(inset).radius(radius::md()).border(1.0, c.border);
    }
    let inner = match look {
        Look::Ink => (radius::md() - inset).max(2.0),
        Look::Line => radius::sm(),
    };
    // The chosen option's marker: one element that moves from option to option as the choice
    // changes, behind the label.
    let marker = || el().key(format!("{key}/marker")).matched(format!("{key}/marker")).matched_in_place().matched_motion(crate::motion::control());
    for (i, name) in options.iter().enumerate() {
        let on = i == chosen;
        let pick = pick.clone();
        let mut b = row()
            .key(format!("{key}/{name}"))
            .role("radio")
            .label((*name).to_owned())
            .checked(on)
            .focusable(true)
            .h_full()
            .px(space::s3())
            .center()
            .radius(inner)
            .cursor(Cursor::Pointer)
            .motion(crate::motion::control())
            .on_press(move |s: &mut S| pick(s, i));
        if fill {
            b = b.grow(1.0);
        }
        let ink = match (on, look) {
            (true, Look::Ink) => c.background,
            (true, Look::Line) => c.text,
            (false, _) => c.text_muted,
        };
        if on {
            let all = Some(0.0);
            b = b.child(match look {
                Look::Ink => marker().pin(all, all, all, all).radius(inner).fill(c.text),
                Look::Line => marker().pin(Some(space::s3()), None, Some(space::s3()), Some(0.0)).h(2.0).radius(1.0).fill(c.caret),
            });
        } else if look == Look::Ink {
            b = b.hover(c.hover);
        }
        b = b.child(text((*name).to_owned()).font(if on { ty::small_strong() } else { ty::small() }).color(ink));
        seg = seg.child(b);
    }
    seg
}
