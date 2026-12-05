//! ⌘K: type to filter every page, arrows to move, Return to go, Escape to close.

use rune::{Cursor, El, Key, KeyEvent, col, el, row, text};

use crate::chrome::{C, ty};
use crate::{Route, Studio, icons, nav};
use studio_ui::{space, radius};

#[derive(Clone, Debug, Default)]
pub struct Palette {
    pub query: String,
    pub selected: usize,
}

pub enum Outcome {
    Kept,
    Close,
    Go(Route),
    Ignored,
}

/// Pages whose title or section matches every word of the query, in sidebar order.
pub fn matches(query: &str) -> Vec<Route> {
    let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    nav::all_routes()
        .into_iter()
        .filter(|&r| {
            let hay = format!("{} {}", nav::title(r), nav::section_of(r).map_or("", |s| s.0)).to_lowercase();
            words.iter().all(|w| hay.contains(w.as_str()))
        })
        .collect()
}

pub fn key(p: &mut Palette, ev: &KeyEvent) -> Outcome {
    let found = matches(&p.query);
    match &ev.key {
        Key::Escape => Outcome::Close,
        Key::Enter => found.get(p.selected).map_or(Outcome::Kept, |&r| Outcome::Go(r)),
        Key::Down => {
            if !found.is_empty() {
                p.selected = (p.selected + 1) % found.len();
            }
            Outcome::Kept
        }
        Key::Up => {
            if !found.is_empty() {
                p.selected = (p.selected + found.len() - 1) % found.len();
            }
            Outcome::Kept
        }
        Key::Backspace => {
            p.query.pop();
            p.selected = 0;
            Outcome::Kept
        }
        Key::Text(t) if !ev.mods.cmd && !ev.mods.ctrl => {
            p.query.push_str(t);
            p.selected = 0;
            Outcome::Kept
        }
        _ => Outcome::Ignored,
    }
}

pub fn view(p: &Palette, c: &C) -> El {
    let found = matches(&p.query);
    let field = row()
        .w_full()
        .h(52.0)
        .px(space::s4())
        .gap(space::s2())
        .center_y()
        .border_sides([0.0, 0.0, 1.0, 0.0], c.border)
        .child(studio_ui::icons::balanced(&icons::SEARCH, studio_ui::icons::SIZE, c.text_muted))
        .child(if p.query.is_empty() {
            text("Go to a page").font(ty::lead()).color(c.text_faint)
        } else {
            row().center_y().child(text(p.query.clone()).font(ty::lead()).color(c.text)).child(el().w(1.5).h(18.0).ml(1.0).fill(c.accent))
        });
    let mut list = col().key("palette/list").w_full().max_h(360.0).padding(space::s1_5()).gap(1.0).scroll(rune::ScrollSpec::default());
    if found.is_empty() {
        list = list.child(text("No pages match").font(ty::body()).color(c.text_muted).padding(space::s3()));
    }
    for (i, &route) in found.iter().enumerate() {
        let on = i == p.selected % found.len().max(1);
        let mut r = row()
            .key(format!("palette/{}", route.id()))
            .role("option")
            .label(nav::title(route))
            .checked(on)
            .w_full()
            .h(36.0)
            .px(space::s3())
            .gap(space::s2())
            .center_y()
            .radius(radius::md())
            .cursor(Cursor::Pointer)
            .on_press(move |s: &mut Studio| s.go(route))
            .child(text(nav::title(route)).font(ty::body()).color(c.text).grow(1.0))
            .child(text(nav::section_of(route).map_or("", |s| s.0)).font(ty::small()).color(c.text_muted));
        r = if on { r.fill(c.selected).child(studio_ui::icons::balanced(&icons::CORNER_DOWN_LEFT, studio_ui::icons::SIZE, c.text_muted)) } else { r.hover(c.hover) };
        list = list.child(r);
    }
    let dialog = col()
        .key("palette")
        .role("dialog")
        .label("Go to a page")
        .w(540.0)
        .radius(radius::xl())
        .fill(c.surface)
        .border(1.0, c.border)
        .shadow(24.0, 64.0, c.shadow)
        .clip_rounded(radius::xl())
        .child(field)
        .child(list);
    col()
        .key("palette/scrim")
        .w_full()
        .h_full()
        .absolute(0.0, 0.0)
        .items_center()
        .pt(110.0)
        .fill(c.scrim)
        .modal(true, |s: &mut Studio| s.palette = None)
        .child(dialog)
}
