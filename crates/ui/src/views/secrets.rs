//! Secrets an agent asks for: keys, tokens, passwords. Settled 2026-12-08 (Foundry's answer
//! cards): a card of its own above the composer rather than docked in it, since the composer
//! keeps drafts and sends messages and a secret belongs in neither. A head saying what is
//! asked; each secret's name over its masked field, whose placeholder says what it is for; then
//! a quiet line on where they go, Decline, and Save on the accent once anything is typed.

use rune::{El, Tx, col, row, text};

use crate::color::Colors;
use crate::components::{Button, Kind, card};
use crate::{icons, space, text as ty};

pub struct Secrets {
    key: String,
    title: String,
    fields: Vec<(String, El)>,
    note: Option<String>,
    typed: bool,
    sent: bool,
    failed: Option<String>,
}

impl Secrets {
    pub fn new(key: impl Into<String>, title: impl Into<String>) -> Secrets {
        Secrets { key: key.into(), title: title.into(), fields: Vec::new(), note: None, typed: false, sent: false, failed: None }
    }

    /// A secret: its name, and its field (an [`input`](crate::components::input) made with
    /// `.secure()`).
    pub fn secret(mut self, name: impl Into<String>, field: El) -> Self {
        self.fields.push((name.into(), field));
        self
    }

    /// Where what is saved goes, in a quiet line by the buttons.
    pub fn note(mut self, s: impl Into<String>) -> Self {
        self.note = Some(s.into());
        self
    }

    /// Something is typed, so Save takes it.
    pub fn typed(mut self, on: bool) -> Self {
        self.typed = on;
        self
    }

    /// Answered, and waiting for it to arrive.
    pub fn sent(mut self, on: bool) -> Self {
        self.sent = on;
        self
    }

    pub fn failed(mut self, s: impl Into<String>) -> Self {
        self.failed = Some(s.into());
        self
    }

    pub fn build<S: 'static>(self, c: &Colors, decline: impl Fn(&mut S, &mut Tx) + 'static, save: impl Fn(&mut S, &mut Tx) + 'static) -> El {
        let head = row().key("head").w_full().gap(space::s2()).items_center().child(icons::balanced(&icons::LOCKED, icons::SIZE, c.text_muted)).child(text(self.title.clone()).font(ty::body_strong()).color(c.text).wrap().grow(1.0).min_w(0.0));
        let fields = self.fields.into_iter().enumerate().map(|(i, (name, field))| col().key(format!("secret/{i}")).w_full().gap(space::s1()).child(text(name).font(ty::mono()).color(c.text)).child(field));
        let no = Button::new("secrets/decline", "Decline").kind(Kind::Ghost).build(c);
        let yes = Button::new("secrets/save", "Save").kind(Kind::Primary).build(c);
        let live = !self.sent;
        let no = if live { no.on_press_tx(decline) } else { no.opacity(0.4).disabled(true) };
        let yes = if live && self.typed { yes.on_press_tx(save) } else { yes.opacity(0.4).disabled(true) };
        let mut foot = row().key("foot").w_full().gap(space::s1_5()).items_center();
        foot = match self.note {
            Some(n) => foot.child(text(n).font(ty::small()).color(c.text_faint).wrap().grow(1.0).min_w(0.0)),
            None => foot.child(rune::el().grow(1.0)),
        };
        let mut out = card(c, self.key).role("group").label(self.title).w_full().gap(space::s3()).child(head).children(fields).child(foot.child(no).child(yes));
        if let Some(f) = self.failed {
            out = out.child(text(f).font(ty::body()).color(c.text).wrap().key("failed"));
        }
        out
    }
}
