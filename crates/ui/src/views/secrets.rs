//! Secrets an agent asks for: keys, tokens, passwords, docked in the composer as a question is
//! (its frame is the composer's), though never answered from the composer's field. One quiet
//! line saying how many are asked; a row each, the name in mono at the left and its masked field
//! (a flat [`input`](crate::components::input)) filling the rest, the fields lined up as a grid;
//! then a short note, Decline, and Save on the accent once anything is typed.

use rune::{El, Tx, col, row, text};

use crate::color::Colors;
use crate::components::{Button, Kind};
use crate::{space, text as ty};

/// How wide the names' column is, so each field starts at the same place.
pub const NAME_W: f32 = 160.0;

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
        let head = text(self.title.clone()).font(ty::small_strong()).color(c.text_muted).single_line().key("head");
        let rows = self.fields.into_iter().enumerate().map(|(i, (name, field))| {
            row()
                .key(format!("secret/{i}"))
                .w_full()
                .gap(space::s3())
                .items_center()
                .child(text(name).font(ty::mono()).color(c.text).single_line().w(NAME_W).min_w(0.0).key("name"))
                .child(col().grow(1.0).min_w(0.0).child(field))
        });
        let no = Button::new("secrets/decline", "Decline").kind(Kind::Ghost).build(c);
        let yes = Button::new("secrets/save", "Save").kind(Kind::Primary).build(c);
        let live = !self.sent;
        let no = if live { no.on_press_tx(decline) } else { no.opacity(0.4).disabled(true) };
        let yes = if live && self.typed { yes.on_press_tx(save) } else { yes.opacity(0.4).disabled(true) };
        let mut foot = row().key("foot").w_full().gap(space::s1_5()).items_center();
        foot = match self.note {
            Some(n) => foot.child(text(n).font(ty::small()).color(c.text_faint).single_line().grow(1.0).min_w(0.0)),
            None => foot.child(rune::el().grow(1.0)),
        };
        let mut out = col().key(self.key).role("group").label(self.title).w_full().gap(space::s2()).child(head).children(rows).child(foot.child(no).child(yes));
        if let Some(f) = self.failed {
            out = out.child(text(f).font(ty::body()).color(c.text).wrap().key("failed"));
        }
        out
    }
}
