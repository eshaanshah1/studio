//! The colour tokens as Hoplite's Studio shows them: a section per group, and in each a swatch
//! per token with its name and value.

use rune::{Color, El, col, el, text};
use studio_ui::color::{Group, Oklch, TOKENS, Token};

use crate::chrome::ty;
use crate::widgets;
use studio_ui::{space, radius};

/// The colours the grid itself is drawn in.
#[derive(Clone, Copy)]
pub struct Look {
    pub text: Color,
    pub muted: Color,
    pub faint: Color,
    pub edge: Color,
    pub dot: Color,
}

pub fn grid(key: &str, look: Look, value: impl Fn(&Token) -> Option<Oklch>) -> El {
    let mut page = col().key(key).w_full().gap(space::s8());
    for g in Group::ALL {
        let mut tiles = el().key(format!("{key}/{}", g.title())).w_full().auto_fill_columns(150.0).gaps(14.0, 22.0).padding(space::s6());
        for t in TOKENS.iter().filter(|t| t.group == g) {
            tiles = tiles.child(swatch(t.id, value(t), look));
        }
        page = page.child(
            col()
                .w_full()
                .gap(space::s3())
                .child(
                    col()
                        .w_full()
                        .gap(space::s1())
                        .child(text(g.title()).font(ty::heading()).color(look.text))
                        .child(text(g.note()).font(ty::body()).color(look.muted).w_full().wrap()),
                )
                .child(col().w_full().clip_soft(0.0).child(widgets::dots(look.dot)).child(tiles)),
        );
    }
    page
}

fn swatch(id: &'static str, v: Option<Oklch>, look: Look) -> El {
    let chip = el().w_full().h(64.0).radius(radius::lg()).border(1.0, look.edge);
    let chip = match v {
        Some(v) => chip.fill(v.color()),
        None => chip.center().child(text("Not set").font(ty::small()).color(look.faint)),
    };
    col()
        .w_full()
        .gap(space::s2())
        .child(chip)
        .child(
            col()
                .w_full()
                .gap(space::s0_5())
                .child(text(id).font(ty::mono()).color(look.text))
                .child(text(v.map(Oklch::css).unwrap_or_else(|| "—".into())).font(ty::mono()).color(look.muted)),
        )
}
