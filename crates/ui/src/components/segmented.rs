//! A segmented control: a few options side by side, one chosen.

use std::rc::Rc;

use rune::{Cursor, El, row, text};

use super::MOTION;
use super::button::HEIGHT;
use crate::color::Colors;
use crate::{radius, space, text as ty};

/// `options` are the labels; `chosen` the index of the chosen one; `pick` runs with the index of
/// the one pressed. Segments fit their labels; [`segmented_fill`] shares a given width instead.
pub fn segmented<S: 'static>(c: &Colors, key: &str, label: &str, options: &[&str], chosen: usize, pick: impl Fn(&mut S, usize) + 'static) -> El {
    build(c, key, label, options, chosen, pick, false)
}

/// [`segmented`], filling its parent's width with equal segments.
pub fn segmented_fill<S: 'static>(c: &Colors, key: &str, label: &str, options: &[&str], chosen: usize, pick: impl Fn(&mut S, usize) + 'static) -> El {
    build(c, key, label, options, chosen, pick, true).w_full()
}

fn build<S: 'static>(c: &Colors, key: &str, label: &str, options: &[&str], chosen: usize, pick: impl Fn(&mut S, usize) + 'static, fill: bool) -> El {
    let pick = Rc::new(pick);
    let mut seg = row().key(key.to_owned()).role("radiogroup").label(label.to_owned()).h(HEIGHT).padding(space::s0_5()).gap(space::s0_5()).radius(radius::md()).fill(c.selected);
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
            .radius(radius::sm())
            .cursor(Cursor::Pointer)
            .motion(MOTION)
            .on_press(move |s: &mut S| pick(s, i))
            .child(text((*name).to_owned()).font(if on { ty::small_strong() } else { ty::small() }).color(if on { c.text } else { c.text_muted }));
        if fill {
            b = b.grow(1.0);
        }
        b = if on { b.fill(c.surface).shadow(1.0, 2.0, c.shadow) } else { b.hover(c.hover) };
        seg = seg.child(b);
    }
    seg
}
