//! A button: a label, an optional icon before it, and one of three weights.

use rune::{Color, Cursor, El, Icon, Shadow, row, text};

use crate::color::{Colors, Oklch};
use crate::{radius, space, text as ty};

/// How much a button stands out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The one main action in view: the accent, with edges that make it stand up off the page.
    Primary,
    /// A normal action: the surface, with the primary's edges.
    Secondary,
    /// An action in a toolbar or list: no fill until hovered.
    Ghost,
}

/// The height of a button, and of the controls that sit in a row with it.
/// Settled 2026-12-05: kept at 28 with Small labels after trying 32 and Body-size labels.
pub const HEIGHT: f32 = 28.0;

/// A small button's face: the web's `size="sm"`, for a press inside a row of text (a pull
/// request's "Squash" beside its title), where the full height would outweigh the row.
pub const SMALL: f32 = 20.0;

/// What a small button answers to: its face and two points above and below, so it stays as easy
/// to press as it was before it shrank.
pub const SMALL_HIT: f32 = 24.0;

/// A small button's icon.
const SMALL_ICON: f32 = 14.0;

pub struct Button {
    key: String,
    label: String,
    icon: Option<&'static Icon>,
    kind: Kind,
    icon_only: bool,
    hint: Option<String>,
    small: bool,
    muted: bool,
}

impl Button {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Button {
        Button { key: key.into(), label: label.into(), icon: None, kind: Kind::Secondary, icon_only: false, hint: None, small: false, muted: false }
    }

    pub fn icon(mut self, icon: &'static Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Shows only the icon; the label is still read out.
    pub fn icon_only(mut self) -> Self {
        self.icon_only = true;
        self
    }

    /// The key that presses it, quiet after the label: a digit on one of several answers, say.
    pub fn hint(mut self, key: impl Into<String>) -> Self {
        self.hint = Some(key.into());
        self
    }

    /// The small size: a 20-point face with Small text and tight sides, inside a 24-point hit
    /// area. For a press that sits in a row of text rather than a toolbar or a footer.
    pub fn small(mut self) -> Self {
        self.small = true;
        self
    }

    /// A ghost whose label and icon read a step back, in the muted ink: moves that sit under
    /// words the eye should land on first (a comment's Edit, Reply, Resolve). Only for
    /// [`Kind::Ghost`]; the filled kinds keep their ink.
    pub fn muted(mut self) -> Self {
        self.muted = true;
        self
    }

    pub fn kind(mut self, kind: Kind) -> Self {
        self.kind = kind;
        self
    }

    pub fn build(self, c: &Colors) -> El {
        let (fill, ink, hover) = match self.kind {
            Kind::Primary => (Some(c.accent), c.on_accent, Color::TRANSPARENT),
            Kind::Secondary => (Some(c.surface), c.text, Color::TRANSPARENT),
            Kind::Ghost => (None, if self.muted { c.text_muted } else { c.text }, c.hover),
        };
        let small = self.small;
        let (height, icon) = if small { (SMALL, SMALL_ICON) } else { (HEIGHT, crate::icons::SIZE) };
        let mut b = row()
            .h(height)
            .gap(if small { space::s1() } else { space::s1_5() })
            .center()
            .radius(if small { radius::sm() } else { radius::md() })
            .hover(hover);
        b = if self.icon_only {
            b.w(height)
        } else if small {
            b.px(space::s1_5())
        } else {
            b.px(if self.icon.is_some() { space::s2() } else { space::s3() })
        };
        if let Some(f) = fill {
            b = b.fill(f);
        }
        if self.kind == Kind::Primary {
            b = primary(b, c);
        }
        if self.kind == Kind::Secondary {
            b = secondary(b, c);
        }
        if let Some(i) = self.icon {
            b = b.child(crate::icons::balanced(i, icon, ink));
        }
        if !self.icon_only {
            let label = text(self.label.clone()).color(ink);
            b = b.child(if small { label.font(ty::small()).single_line() } else { label.font(ty::small_strong()) });
            if let Some(h) = self.hint {
                // Quieter than the label: its ink at half strength on the accent, faint elsewhere.
                let hint = text(h).font(ty::small()).single_line();
                b = b.child(if self.kind == Kind::Primary { hint.color(ink).opacity(0.6) } else { hint.color(c.text_faint) });
            }
        }
        if !small {
            return press(b, self.key, self.label);
        }
        // The press goes on a clear band around the face, so the face keeps its own hover and
        // the band answers the two points above and below it. The sink and dim move from the face to
        // the band, so a press in its edges sinks the face as well.
        let face = b.press_offset(0.0, 0.0).press_brightness(f32::NAN);
        let band = row().h(SMALL_HIT).center().radius(radius::sm()).child(face);
        let band = press(band, self.key, self.label);
        match self.kind {
            Kind::Primary => band.press_offset(0.0, 1.0).press_brightness(0.92),
            Kind::Secondary => band.press_offset(0.0, 1.0).press_brightness(0.94),
            Kind::Ghost => band,
        }
    }
}

/// What makes an element a button: its key, its name, focus and the pointer.
fn press(b: El, key: String, label: String) -> El {
    b.key(key).role("button").label(label).focusable(true).cursor(Cursor::Pointer)
}

/// Settled 2026-12-05 ("Edges", from Machined): the face stays the accent, flat, and the depth
/// comes from its edges: a rim lit at the top and dark at the bottom, a highlight just inside the
/// top, and a close shadow under it. Small corners, like the switch, and it sinks when pressed.
pub(crate) fn primary(b: El, c: &Colors) -> El {
    let a = crate::color::value("accent", c.dark);
    b.radius(radius::sm())
        .border_gradient(1.0, Color::WHITE.alpha(0.28), Color::BLACK.alpha(0.55))
        .box_shadow(Shadow { y: 1.0, color: Color::WHITE.alpha(0.12), inset: true, ..Shadow::default() })
        .shadow(2.0, 4.0, Color::BLACK.alpha(0.35))
        .shadow(1.0, 1.0, Color::BLACK.alpha(0.3))
        .press_offset(0.0, 1.0)
        .press_brightness(0.92)
        // Settled 2026-12-05: on hover the accent gets a little lighter and more saturated
        // (chosen over lighter, darker and no change), so it never greys out.
        .hover_fill(Oklch { l: a.l + 0.04, c: a.c + 0.04, ..a }.color())
}

/// Settled 2026-12-05: the primary's edges on the surface colour, so the two read as one family
/// and the secondary stands up off the page without asking for attention. Light mode softens the
/// rim and shadow, which would be harsh on a light page.
pub(crate) fn secondary(b: El, c: &Colors) -> El {
    let (lit, shade) = if c.dark { (Color::WHITE.alpha(0.14), Color::BLACK.alpha(0.55)) } else { (Color::BLACK.alpha(0.08), Color::BLACK.alpha(0.24)) };
    b.radius(radius::sm())
        .border_gradient(1.0, lit, shade)
        .box_shadow(Shadow { y: 1.0, color: Color::WHITE.alpha(if c.dark { 0.06 } else { 0.8 }), inset: true, ..Shadow::default() })
        .shadow(2.0, 4.0, Color::BLACK.alpha(if c.dark { 0.3 } else { 0.08 }))
        .shadow(1.0, 1.0, Color::BLACK.alpha(if c.dark { 0.25 } else { 0.06 }))
        .press_offset(0.0, 1.0)
        .press_brightness(0.94)
        .hover_fill(c.surface.mix(c.text, 0.05))
}
