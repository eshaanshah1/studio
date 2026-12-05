//! Transfer, redesigned on the library: the shelf that appears at a screen edge while you drag,
//! holds what you drop, and gives it all back when you drag from it. Every state at its real size,
//! with the menu-bar item and its menu. Built only from studio-ui; what it lacks shows up here.

use rune::{Color, El, col, el, row, text};
use studio_ui::color::Oklch;
use studio_ui::icons;
use studio_ui::{radius, space};

use crate::chrome::{C, ty};
use crate::{Route, Studio, widgets};

/// The shelf's side, as in the app.
const SIDE: f32 = 116.0;

pub fn view(_s: &Studio, c: &C) -> El {
    let shelf = row()
        .gap(space::s10())
        .items_start()
        .child(state(c, "Waiting", "Appears at the edge while you drag.", shelf(c, Shelf::Waiting)))
        .child(state(c, "Dropping", "Something is over it.", shelf(c, Shelf::Dropping)))
        .child(state(c, "Holding", "What you dropped, newest on top.", shelf(c, Shelf::Holding)))
        .child(state(c, "Receiving", "A file another app is still writing.", shelf(c, Shelf::Receiving)));
    let bar = row().gap(space::s10()).items_start().child(state(c, "Menu bar", "The count, and the menu on click.", menu_bar(c)));
    col()
        .w_full()
        .gap(space::s8())
        .child(widgets::header(c, Route::Screen("transfer"), "Transfer", "A shelf for files: drag to a screen edge, drop, and drag them back out."))
        .child(widgets::section(c, "Shelf", Some("Every state at its real size, 116 points square.")))
        .child(desk(c, "transfer/shelf", 260.0, shelf))
        .child(widgets::section(c, "Menu bar", None))
        .child(desk(c, "transfer/bar", 280.0, bar))
}

/// A stage for the app's pieces, like the desktop they float on.
fn desk(c: &C, key: &str, h: f32, content: El) -> El {
    col().w_full().radius(radius::xl()).clip_rounded(radius::xl()).border(1.0, c.border).child(widgets::stage(c, key, h, content))
}

fn state(c: &C, name: &str, note: &str, it: El) -> El {
    col()
        .gap(space::s3())
        .child(it)
        .child(col().gap(space::s0_5()).child(text(name.to_owned()).font(ty::small_strong()).color(c.text)).child(text(note.to_owned()).font(ty::small()).color(c.text_muted).w(140.0).wrap()))
}

#[derive(Clone, Copy, PartialEq)]
enum Shelf {
    Waiting,
    Dropping,
    Holding,
    Receiving,
}

fn shelf(c: &C, state: Shelf) -> El {
    let hot = c.caret;
    let base = el().size(SIDE, SIDE).radius(radius::xl()).center().shadow(8.0, 24.0, c.shadow);
    match state {
        Shelf::Waiting => base
            .fill(c.surface)
            .child(
                el().size(SIDE - 16.0, SIDE - 16.0).radius(radius::lg()).border(1.0, c.text.alpha(0.22)).border_dash(4.0, 4.0).center().child(
                    col().gap(space::s1()).center().child(icons::balanced(&icons::DOWNLOAD, icons::SIZE, c.text_muted)).child(text("Drop here").font(ty::small()).color(c.text_muted)),
                ),
            ),
        Shelf::Dropping => base
            .fill(c.surface)
            .scale(1.04)
            .child(
                el().size(SIDE - 16.0, SIDE - 16.0).radius(radius::lg()).fill(hot.alpha(0.12)).border(1.0, hot).center().child(
                    col().gap(space::s1()).center().child(icons::balanced(&icons::DOWNLOAD, icons::SIZE, hot)).child(text("Drop").font(ty::small_strong()).color(hot)),
                ),
            ),
        Shelf::Holding => base.fill(c.surface).border(1.0, c.border).child(pile(c, 1.0)).child(count(c, 3)),
        Shelf::Receiving => base
            .fill(c.surface)
            .border(1.0, c.border)
            .child(pile(c, 0.45))
            .child(el().absolute(14.0, SIDE - 18.0).size(SIDE - 28.0, 3.0).radius(1.5).fill(c.text.alpha(0.12)).child(el().size((SIDE - 28.0) * 0.4, 3.0).radius(1.5).fill(hot))),
    }
}

/// Three photos, fanned: the newest on top.
fn pile(c: &C, opacity: f32) -> El {
    let hues = [250.0, 60.0, 150.0];
    let mut p = el().size(SIDE, SIDE);
    for (i, h) in hues.iter().enumerate().rev() {
        let photo = el()
            .size(60.0, 42.0)
            .radius(radius::sm())
            .clip_rounded(radius::sm())
            .fill(Oklch::new(0.78, 0.09, *h).color())
            .border(1.5, Color::WHITE.alpha(0.9))
            .shadow(1.0, 3.0, c.shadow)
            .child(el().absolute(18.0, 8.0).size(24.0, 24.0).radius(12.0).fill(Oklch::new(0.55, 0.12, *h).color()))
            .absolute(28.0 - i as f32 * 6.0, 34.0 - i as f32 * 2.0)
            .rotate(-(i as f32) * 7.0_f32.to_radians());
        p = p.child(photo);
    }
    p.opacity(opacity).absolute(0.0, 0.0)
}

/// How many files the shelf holds, in its corner.
fn count(c: &C, n: usize) -> El {
    el().absolute(SIDE - 30.0, SIDE - 26.0)
        .h(18.0)
        .min_w(22.0)
        .px(space::s1_5())
        .radius(radius::sm())
        .fill(c.background)
        .border(1.0, c.border)
        .center()
        .child(text(n.to_string()).font(ty::mono()).color(c.text))
}

/// The menu-bar item with its count, and the menu it opens.
fn menu_bar(c: &C) -> El {
    let strip = row()
        .w(320.0)
        .h(24.0)
        .px(space::s3())
        .justify_end()
        .center_y()
        .fill(c.surface)
        .border(1.0, c.border)
        .radius(radius::sm())
        .child(row().h(20.0).px(space::s1_5()).gap(space::s1()).center_y().radius(radius::sm()).fill(c.selected).child(icons::balanced(&icons::DOWNLOAD, icons::SIZE, c.text)).child(text("3").font(ty::mono()).color(c.text)));
    let item = |label: &str, check: bool| {
        row()
            .w_full()
            .h(28.0)
            .px(space::s2())
            .gap(space::s2())
            .center_y()
            .radius(radius::sm())
            .child(if check { icons::balanced(&icons::CHECKMARK, icons::SIZE, c.text) } else { el().size(icons::SIZE, icons::SIZE) })
            .child(text(label.to_owned()).font(ty::body()).color(c.text))
    };
    let menu = col()
        .w(200.0)
        .padding(space::s1())
        .gap(1.0)
        .radius(radius::lg())
        .fill(c.surface)
        .border(1.0, c.border)
        .shadow(8.0, 24.0, c.shadow)
        .child(item("Clear", false))
        .child(el().w_full().h(1.0).my(space::s1()).fill(c.border))
        .child(item("Launch at Login", true))
        .child(item("Quit Transfer", false));
    col().items_end().gap(space::s1()).child(strip).child(menu)
}
