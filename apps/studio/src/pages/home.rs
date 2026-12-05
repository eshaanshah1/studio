//! The overview: a banner, then one card per section.

use rune::{Color, Cursor, El, Shape, canvas_with, col, el, row, text};

use crate::chrome::{C, ty};
use crate::nav::{self, Section};
use crate::{Studio, icons};
use studio_ui::{space, radius};

pub fn view(c: &C) -> El {
    let mut grid = el().key("sections").w_full().auto_fill_columns(240.0).gaps(space::s3(), space::s3());
    for section in nav::sections() {
        grid = grid.child(card(c, section));
    }
    col().w_full().gap(space::s8()).child(banner(c)).child(grid)
}

/// A quiet banner: diagonal hairlines over a soft fill, with the Studio's description on a panel.
fn banner(c: &C) -> El {
    let line = if c.dark { Color::WHITE.alpha(0.06) } else { Color::BLACK.alpha(0.06) };
    let stripes = canvas_with(move |[w, h], _| {
        let mut shape = Shape::new();
        let mut x = -h;
        while x < w + h {
            shape = shape.line([x, h], [x + h * 0.35, 0.0], 1.0, rune::LineCap::Butt, line);
            x += 28.0;
        }
        shape
    })
    .w_full()
    .h_full()
    .absolute(0.0, 0.0)
    .a11y_hidden();
    let (from, to) = if c.dark { (c.surface, c.background) } else { (Color::WHITE, c.background) };
    let panel = col()
        .max_w(460.0)
        .padding(space::s6())
        .gap(space::s2())
        .radius(radius::xl())
        .fill(if c.dark { Color::BLACK.alpha(0.35) } else { Color::WHITE.alpha(0.75) })
        .border(1.0, c.border)
        .backdrop_blur(12.0)
        .child(text("Studio").font(ty::title()).color(c.text))
        .child(
            text("Every token and component in studio-ui, rendered by the library itself. What you see here is what every app gets.")
                .font(ty::lead())
                .color(c.text_muted)
                .w_full()
                .wrap(),
        );
    col()
        .key("banner")
        .w_full()
        .h(240.0)
        .padding(space::s10())
        .justify_center()
        .radius(radius::xl())
        .clip_rounded(radius::xl())
        .linear_gradient(135.0, [(0.0, from), (1.0, to)])
        .border(1.0, c.border)
        .child(stripes)
        .child(panel)
}

fn card(c: &C, section: Section) -> El {
    let first = section.pages.first().copied();
    let count = section.pages.len();
    let count_text = match count {
        0 => "Nothing yet".to_owned(),
        1 => "1 page".to_owned(),
        n => format!("{n} pages"),
    };
    let mut card = col()
        .key(format!("section/{}", section.title))
        .role("link")
        .label(section.title)
        .focusable(true)
        .min_h(190.0)
        .padding(space::s5())
        .gap(space::s2())
        .radius(radius::xl())
        .fill(c.surface)
        .border(1.0, c.border)
        .hover_group()
        .hover(c.hover)
        .child(
            row()
                .w_full()
                .justify_between()
                .center_y()
                .child(studio_ui::icons::balanced(section.icon, 20.0, c.text))
                .child(studio_ui::icons::balanced(&icons::ARROW_RIGHT, studio_ui::icons::SIZE, c.text_muted).group_opacity(0.5, 1.0)),
        )
        .child(text(section.title).font(ty::heading()).color(c.text).mt(space::s1_5()))
        .child(text(section.blurb).font(ty::body()).color(c.text_muted).w_full().wrap())
        .child(el().grow(1.0))
        .child(text(count_text).font(ty::small()).color(c.text_muted));
    if let Some(route) = first {
        card = card.cursor(Cursor::Pointer).on_press(move |s: &mut Studio| s.go(route));
    }
    card
}
