//! An agent handed its browser to the person: a sign-in, a passkey, a captcha, something only
//! they can do on the page. Docked in the composer as a question is, though the answer is what
//! they do on the page, never what they type in the field. What the agent asks, in strong words,
//! with whose move it is at the end (Needs you, then You're driving, in the accent); a quiet line
//! on what happens after; then Take over on the accent, or while the person drives, Done and
//! whether to keep the sign-in; Skip at the end.

use rune::{El, Tx, col, el, row, text};

use crate::color::Colors;
use crate::components::switch::switch;
use crate::components::{Button, Kind};
use crate::{space, text as ty};

pub struct Handoff {
    key: String,
    ask: String,
    driving: bool,
    keep: Option<bool>,
    take_hint: Option<String>,
    failed: Option<String>,
}

impl Handoff {
    pub fn new(key: impl Into<String>, ask: impl Into<String>) -> Handoff {
        Handoff { key: key.into(), ask: ask.into(), driving: false, keep: None, take_hint: None, failed: None }
    }

    /// The person has the page: Done and Keep instead of Take over.
    pub fn driving(mut self, on: bool) -> Self {
        self.driving = on;
        self
    }

    /// Whether to keep the sign-in once done. `None` until the browser says which handoff is
    /// open, which Keep and Skip need: both wait, dimmed.
    pub fn keep(mut self, keep: Option<bool>) -> Self {
        self.keep = keep;
        self
    }

    /// The keys that take the page over, quiet after its label.
    pub fn take_hint(mut self, keys: impl Into<String>) -> Self {
        self.take_hint = Some(keys.into());
        self
    }

    /// What went wrong with the last press, in the browser's own words.
    pub fn failed(mut self, s: impl Into<String>) -> Self {
        self.failed = Some(s.into());
        self
    }

    pub fn build<S: 'static>(
        self,
        c: &Colors,
        take: impl Fn(&mut S, &mut Tx) + 'static,
        done: impl Fn(&mut S, &mut Tx) + 'static,
        set_keep: impl Fn(&mut S, bool) + 'static,
        skip: impl Fn(&mut S, &mut Tx) + 'static,
    ) -> El {
        let head = row()
            .key("head")
            .w_full()
            .gap(space::s3())
            .items_start()
            .child(text(self.ask.clone()).font(ty::body_strong()).color(c.text).wrap().grow(1.0).min_w(0.0))
            .child(text(if self.driving { "You’re driving" } else { "Needs you" }).font(ty::small_strong()).color(c.accent).single_line());
        let after = text("The agent waits until you’re done, then carries on from this page.").font(ty::body()).color(c.text_muted).wrap().w_full().key("after");
        let known = self.keep.is_some();
        let mut foot = row().key("foot").w_full().gap(space::s2()).items_center();
        if self.driving {
            let on = self.keep.unwrap_or(false);
            let mut toggle = switch(c, "handoff/keep/switch", on, "Keep this sign-in");
            toggle = if known { toggle.on_press(move |s: &mut S| set_keep(s, !on)) } else { toggle.opacity(0.4).disabled(true) };
            let keep = row().key("handoff/keep").gap(space::s2()).pl(space::s2()).items_center().child(toggle).child(text("Keep this sign-in").font(ty::small()).color(c.text_muted).single_line());
            foot = foot.child(Button::new("handoff/done", "Done").build(c).on_press_tx(done)).child(keep).child(el().grow(1.0));
        } else {
            let mut press = Button::new("handoff/take", "Take over").kind(Kind::Primary);
            if let Some(h) = self.take_hint {
                press = press.hint(h);
            }
            foot = foot.child(press.build(c).on_press_tx(take));
        }
        let pass = Button::new("handoff/skip", "Skip").build(c);
        foot = foot.child(if known { pass.on_press_tx(skip) } else { pass.opacity(0.4).disabled(true) });
        let mut out = col().key(self.key).role("group").label("The agent handed you its browser").w_full().gap(space::s2()).child(head).child(after);
        if let Some(f) = self.failed {
            out = out.child(text(f).font(ty::body()).color(c.text).wrap().w_full().key("failed"));
        }
        out.child(foot)
    }
}
