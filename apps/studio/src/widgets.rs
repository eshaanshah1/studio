//! Pieces the Studio's pages share: page headers, the dot-grid stage, code blocks, switches.

use rune::{Color, Cursor, El, Shape, Tx, canvas_with, col, el, row, text};

use crate::chrome::{C, ty};
use crate::{Route, Studio, icons, nav};
use studio_ui::{space, radius};

/// Breadcrumb, title and lead line at the top of a page.
pub fn header(c: &C, route: Route, title: &str, summary: &str) -> El {
    let mut h = col().w_full().gap(space::s1_5());
    if let Some((section, glyph)) = nav::section_of(route) {
        h = h.child(
            row()
                .gap(space::s1_5())
                .center_y()
                .child(studio_ui::icons::balanced(glyph, studio_ui::icons::SIZE, c.text_muted))
                .child(text(section).font(ty::small()).color(c.text_muted)),
        );
    }
    h.child(text(title).font(ty::title()).color(c.text)).child(text(summary).font(ty::lead()).color(c.text_muted).w_full().max_w(720.0).wrap())
}

/// A section heading with an optional line under it.
pub fn section(c: &C, title: &str, note: Option<&str>) -> El {
    let mut s = col().w_full().gap(space::s1()).child(text(title).font(ty::heading()).color(c.text));
    if let Some(note) = note {
        s = s.child(text(note).font(ty::body()).color(c.text_muted).w_full().max_w(720.0).wrap());
    }
    s
}

/// A field of dots every 16 points, behind previews.
pub fn dots(color: Color) -> El {
    canvas_with(move |[w, h], _scale| {
        let step = 16.0;
        let mut shape = Shape::new();
        let mut y = step / 2.0;
        while y < h {
            let mut x = step / 2.0;
            while x < w {
                shape = shape.rect([x - 0.75, y - 0.75, 1.5, 1.5], color);
                x += step;
            }
            y += step;
        }
        shape
    })
    .w_full()
    .h_full()
    .absolute(0.0, 0.0)
    .a11y_hidden()
}

/// A dot-grid stage that centres its content.
pub fn stage(c: &C, key: &str, h: f32, content: El) -> El {
    col().key(key).w_full().h(h).center().clip_soft(0.0).child(dots(c.text.alpha(0.1))).child(content)
}

/// Monospace code with a Copy button that says "Copied" once pressed.
pub fn code_block(s: &Studio, c: &C, key: &str, label: Option<&str>, code: String) -> El {
    let copied = s.copied.as_deref() == Some(key);
    let id = key.to_owned();
    let to_copy = code.clone();
    let copy = row()
        .key(format!("{key}/copy"))
        .role("button")
        .label(if copied { "Copied" } else { "Copy" })
        .focusable(true)
        .h(24.0)
        .px(space::s2())
        .gap(space::s1())
        .center_y()
        .radius(radius::sm())
        .hover(c.hover)
        .cursor(Cursor::Pointer)
        .on_press_tx(move |s: &mut Studio, tx: &mut Tx| {
            tx.copy(to_copy.clone());
            s.copied = Some(id.clone());
        })
        .child(studio_ui::icons::balanced(if copied { &icons::CHECK } else { &icons::COPY }, studio_ui::icons::SIZE, c.text_muted))
        .child(text(if copied { "Copied" } else { "Copy" }).font(ty::small()).color(c.text_muted));
    let top = row().w_full().h(24.0).center_y().justify_between().child(match label {
        Some(l) => text(l).font(ty::small()).color(c.text_muted),
        None => el(),
    });
    // Code keeps its lines and indents: a long line scrolls sideways rather than wrapping.
    let body = row().key(format!("{key}/lines")).w_full().min_w(0.0).scroll_x().child(text(code).font(ty::mono()).color(c.text));
    match label {
        Some(_) => col()
            .key(key)
            .w_full()
            .padding(space::s3())
            .pt(space::s1_5())
            .gap(space::s1_5())
            .radius(radius::lg())
            .fill(c.selected)
            .child(top.child(copy))
            .child(body),
        None => row()
            .key(key)
            .w_full()
            .padding(space::s3())
            .gap(space::s3())
            .items_start()
            .radius(radius::lg())
            .fill(c.surface)
            .border(1.0, c.border)
            .child(body.grow(1.0).shrink())
            .child(copy),
    }
}

/// The library's switch.
pub use studio_ui::components::switch;
