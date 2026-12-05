//! The Reel page, kept as plain as it can be so nothing but the colours is on show: a column per
//! role filled with its colour, a lock on each, a thin bar of controls above, and the history as
//! strips below.

use rune::{Align, Color, Cursor, El, col, el, row, text};

use super::colors::{self, Palette, ROLES};
use super::SPEEDS;
use crate::chrome::{C, ty};
use crate::{Studio, icons, nav};
use studio_ui::components::{Button, Kind, SegmentedLook, segmented};
use studio_ui::{space, radius};

const THUMB: (f32, f32) = (66.0, 26.0);
const THUMB_GAP: f32 = 6.0;

/// `width` is the window's, so the history shows as many palettes as fit.
pub fn view(s: &Studio, c: &C, width: f32) -> El {
    let dark = s.reel.dark.unwrap_or(c.dark);
    s.reel.shown.set(dark);
    let p = s.reel.palette(dark);
    col()
        .key("reel")
        .w_full()
        .h_full()
        .child(bar(s, c, dark, &p))
        .child(columns(s, dark, &p))
        .child(history(s, c, dark, width - nav::WIDTH))
}

fn bar(s: &Studio, c: &C, dark: bool, p: &Palette) -> El {
    let r = &s.reel;
    let mode = segmented(c, "reel/mode", "Appearance", &["Dark", "Light"], usize::from(!dark), SegmentedLook::Ink, |s: &mut Studio, i| {
        s.reel.pause();
        s.reel.dark = Some(i == 0);
    });
    let css = colors::css(p, &r.side(dark).locks);
    let which = if dark { "dark" } else { "light" };
    let copied = s.copied.as_deref() == Some("reel/copy");
    row()
        .key("reel/bar")
        .w_full()
        .h(nav::BAND)
        .px(space::s4())
        .gap(space::s1_5())
        .center_y()
        .window_drag()
        .child(text("Colours").font(ty::small_strong()).color(c.text).mr(space::s1_5()))
        .child(mode)
        .child(text("Space for a new palette · lock what you like · ← → history").font(ty::small()).color(c.text_faint).ml(space::s2()).truncate().min_w(0.0))
        .child(el().grow(1.0))
        .child(Button::new("reel/back", "Back").icon(&icons::ARROW_LEFT).icon_only().kind(Kind::Ghost).build(c).on_press(move |s: &mut Studio| s.reel.step(dark, -1)))
        .child(Button::new("reel/forward", "Forward").icon(&icons::ARROW_RIGHT).icon_only().kind(Kind::Ghost).build(c).on_press(move |s: &mut Studio| s.reel.step(dark, 1)))
        .child(
            Button::new("reel/play", if r.playing { "Pause" } else { "Play" })
                .icon(if r.playing { &icons::PAUSE } else { &icons::PLAY })
                .kind(Kind::Ghost)
                .build(c)
                .on_press(|s: &mut Studio| s.reel.toggle()),
        )
        .child(Button::new("reel/speed", format!("{} s each", r.seconds())).kind(Kind::Ghost).build(c).on_press(|s: &mut Studio| s.reel.speed = (s.reel.speed + 1) % SPEEDS.len()))
        .child(Button::new("reel/copy", if copied { "Copied" } else { "Copy" }).kind(Kind::Ghost).build(c).on_press_tx(move |s: &mut Studio, tx: &mut rune::Tx| {
            tx.copy(format!("/* {which} */\n{css}"));
            s.copied = Some("reel/copy".into());
        }))
        .child(Button::new("reel/generate", "Generate").kind(Kind::Primary).build(c).on_press(move |s: &mut Studio| {
            s.reel.pause();
            s.reel.generate(dark);
        }))
}

/// A column per role: its colour, its group over the first of the group, and at the foot a lock,
/// the role's name and its value.
fn columns(s: &Studio, dark: bool, p: &Palette) -> El {
    let locks = s.reel.side(dark).locks;
    let mut cols = row().key("reel/columns").w_full().grow(1.0).min_h(0.0);
    let mut group = None;
    for (i, role) in ROLES.iter().enumerate() {
        let v = p[i];
        let ink = if v.l > 0.62 { Color::BLACK.alpha(0.85) } else { Color::WHITE.alpha(0.92) };
        let first = group != Some(role.group);
        group = Some(role.group);
        let locked = locks[i];
        let lock = el()
            .key(format!("reel/lock/{}", role.id))
            .role("button")
            .label(if locked { format!("Unlock {}", role.id) } else { format!("Lock {}", role.id) })
            .focusable(true)
            .size(32.0, 32.0)
            .center()
            .radius(radius::md())
            .hover(ink.alpha(0.12))
            .cursor(Cursor::Pointer)
            .on_press(move |s: &mut Studio| s.reel.toggle_lock(dark, i))
            .child(studio_ui::icons::balanced(if locked { &icons::LOCK } else { &icons::UNLOCK }, studio_ui::icons::SIZE, ink.alpha(if locked { 1.0 } else { 0.5 })));
        let value = v.css();
        let id = format!("reel/value/{}", role.id);
        let copied = s.copied.as_deref() == Some(id.as_str());
        cols = cols.child(
            col()
                .key(format!("reel/col/{}", role.id))
                .grow(1.0)
                .min_w(0.0)
                .h_full()
                .fill(v.color())
                .px(space::s1_5())
                .pt(space::s4())
                .pb(space::s6())
                .items_center()
                .child(text(if first { role.group } else { "" }).font(ty::small()).color(ink.alpha(0.6)))
                .child(el().grow(1.0))
                .child(lock)
                .child(text(role.id).font(ty::small_strong()).color(ink).w_full().wrap().align(Align::Center).mt(space::s2()))
                .child(
                    el().key(id.clone())
                        .role("button")
                        .label(format!("Copy {}", role.id))
                        .w_full()
                        .mt(space::s1())
                        .cursor(Cursor::Pointer)
                        .on_press_tx(move |s: &mut Studio, tx: &mut rune::Tx| {
                            tx.copy(value.clone());
                            s.copied = Some(id.clone());
                        })
                        .child(text(if copied { "Copied".to_owned() } else { v.css() }).font(ty::mono()).color(ink.alpha(0.75)).w_full().wrap().align(Align::Center)),
                ),
        );
    }
    cols
}

/// Earlier palettes, oldest on the left, each a strip of its colours. Pressing one shows it.
fn history(s: &Studio, c: &C, dark: bool, width: f32) -> El {
    let side = s.reel.side(dark);
    let fits = (((width - 32.0 + THUMB_GAP) / (THUMB.0 + THUMB_GAP)).floor() as usize).max(1);
    let first = side.history.len().saturating_sub(fits);
    let mut strip = row().key("reel/history").w_full().h(nav::BAND + 8.0).px(space::s4()).gap(THUMB_GAP).center_y();
    for i in first..side.history.len() {
        let on = i == side.at;
        let mut stripes = row().w_full().h_full().radius(radius::sm()).clip_rounded(radius::sm());
        for v in &side.history[i] {
            stripes = stripes.child(el().grow(1.0).h_full().fill(v.color()));
        }
        strip = strip.child(
            el().key(format!("reel/history/{i}"))
                .role("radio")
                .label(format!("Palette {}", i + 1))
                .checked(on)
                .focusable(true)
                .size(THUMB.0, THUMB.1)
                .padding(if on { 2.0 } else { 0.0 })
                .radius(radius::md())
                .border(if on { 1.5 } else { 0.0 }, c.text)
                .cursor(Cursor::Pointer)
                .on_press(move |s: &mut Studio| s.reel.show(dark, i))
                .child(stripes),
        );
    }
    strip
}
