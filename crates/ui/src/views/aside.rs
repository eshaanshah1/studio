//! An aside: a side question (`/btw`) over the composer, asked beside the work and never part of
//! it. The question with its `/btw`, a close in the corner, then the answer as a reply reads, and
//! a line saying the session did not see it. While it is answered, the clock and "Answering".

use rune::{El, Span, Tx, col, rich, row, text};

use crate::color::Colors;
use crate::components::button::{Button, Kind};
use crate::components::meter::clock;
use crate::views::chat::reply;
use crate::{icons, radius, space, text as ty};

pub enum Answer<'a> {
    Waiting,
    Said(&'a str),
    Failed(&'a str),
}

/// `question` as asked (without its `/btw`), and where its answer is. The close, keyed
/// `{key}/close`, calls `on_close`.
pub fn aside<S: 'static>(c: &Colors, key: &str, question: &str, answer: Answer, on_close: impl Fn(&mut S, &mut Tx) + 'static) -> El {
    let q = format!("/btw {question}");
    let asked = rich(q, vec![Span::new(0, 4).mono().color(c.text_faint)]).font(ty::body()).color(c.text_muted).wrap().grow(1.0).min_w(0.0);
    let close = Button::new(format!("{key}/close"), "Dismiss").icon(&icons::CLOSE).icon_only().kind(Kind::Ghost).build(c).on_press_tx(on_close);
    let out = col()
        .key(key.to_owned())
        .w_full()
        .pl(space::s3())
        .pr(space::s1_5())
        .py(space::s1_5())
        .gap(space::s2())
        .radius(radius::lg())
        .fill(c.surface)
        .border(1.0, c.border)
        .child(row().w_full().gap(space::s3()).items_start().child(asked.pt(space::s1())).child(close));
    let said = |out: El, words: El| out.child(col().w_full().pr(space::s1_5()).child(words)).child(text("Esc to dismiss. The session did not see this.").font(ty::small()).color(c.text_faint).pb(space::s1_5()));
    match answer {
        Answer::Waiting => out.child(row().gap(space::s2()).items_center().pb(space::s1_5()).child(clock(c, 0.3, None, None)).child(text("Answering").font(ty::small()).color(c.text_muted))),
        Answer::Said(a) => said(out, reply::<S>(c, a)),
        Answer::Failed(e) => said(out, text(e.to_owned()).font(ty::body()).color(c.text_muted).wrap()),
    }
}
