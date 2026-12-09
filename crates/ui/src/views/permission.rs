//! A call waiting for a yes: what an agent wants to run or change, held until the person
//! answers. Settled 2026-12-08 (Foundry's answer cards): read top to bottom it is the question.
//! What the call is for in a line (an icon for what it touches, its title, the tool's name
//! quiet at the end); what it would run or change (a command, a diff, a plan) in a panel that
//! scrolls past [`BODY_MAX`]; why it stopped, when there is more to say than the call; then the
//! answers as a row of buttons in key order, the one to take on the accent. It docks in the
//! composer ([`Composer::dock`](super::composer::Composer::dock)), whose field is where a no is
//! said in words, so the card has no field of its own.

use rune::{El, Icon, ScrollSpec, col, el, row, text};

use crate::color::Colors;
use crate::views::chat::prose;
use crate::{icons, space, text as ty};

/// The tallest a call's body grows before it scrolls.
pub const BODY_MAX: f32 = 220.0;

pub struct Permission {
    key: String,
    icon: &'static Icon,
    title: String,
    tool: String,
    body: Option<(El, bool)>,
    reason: Option<String>,
    answers: Vec<El>,
    failed: Option<String>,
}

impl Permission {
    /// `icon` says what the call touches (the shell, a file, the network); `title` what it is
    /// for; `tool` the tool's name.
    pub fn new(key: impl Into<String>, icon: &'static Icon, title: impl Into<String>, tool: impl Into<String>) -> Permission {
        Permission { key: key.into(), icon, title: title.into(), tool: tool.into(), body: None, reason: None, answers: Vec::new(), failed: None }
    }

    /// What it would run or change, in a panel that scrolls past [`BODY_MAX`]: [`code`] for a
    /// command, [`reply`] for words.
    pub fn body(mut self, e: El) -> Self {
        self.body = Some((e, true));
        self
    }

    /// A body that scrolls itself and fills the height it is given (a diff): set its height.
    pub fn body_sized(mut self, e: El) -> Self {
        self.body = Some((e, false));
        self
    }

    /// Why it stopped, when something besides the mode raised it. Words in backticks read as
    /// code.
    pub fn reason(mut self, s: impl Into<String>) -> Self {
        self.reason = Some(s.into()).filter(|s: &String| !s.trim().is_empty());
        self
    }

    /// An answer, in key order: a [`Button`](crate::components::Button) with its
    /// [`hint`](crate::components::Button::hint), the first the one to take.
    pub fn answer(mut self, b: El) -> Self {
        self.answers.push(b);
        self
    }

    /// The sentence when the last answer did not arrive; the answers are live again.
    pub fn failed(mut self, s: impl Into<String>) -> Self {
        self.failed = Some(s.into());
        self
    }

    pub fn build(self, c: &Colors) -> El {
        let head = row()
            .key("head")
            .w_full()
            .gap(space::s2())
            .items_center()
            .child(icons::balanced(self.icon, icons::SIZE, c.text_muted))
            .child(text(self.title.clone()).font(ty::body_strong()).color(c.text).truncate().grow(1.0).min_w(0.0))
            .child(text(self.tool).font(ty::small()).color(c.text_faint).single_line());
        let mut out = col().key(self.key).role("group").label(format!("Answer this call: {}", self.title)).w_full().gap(space::s3()).child(head);
        match self.body {
            Some((b, true)) => out = out.child(col().key("body").w_full().max_h(BODY_MAX).scroll(ScrollSpec::default()).child(b)),
            Some((b, false)) => out = out.child(b.key("body")),
            None => {}
        }
        if let Some(r) = self.reason {
            out = out.child(
                row()
                    .key("reason")
                    .w_full()
                    .gap(space::s2())
                    .items_start()
                    .child(el().h(ty::body().line_height).center().child(icons::balanced(&rune_kit::glyphs::INFO, 14.0, c.text_faint)))
                    .child(col().grow(1.0).min_w(0.0).child(prose(c, &r))),
            );
        }
        out = out.child(row().key("answers").w_full().flex_wrap().gap(space::s1_5()).children(self.answers));
        if let Some(f) = self.failed {
            out = out.child(text(f).font(ty::body()).color(c.text).wrap().key("failed"));
        }
        out
    }
}

/// A command as the card shows it: a code block, one statement a line.
pub fn code(c: &Colors, command: &str) -> El {
    prose(c, &format!("```sh\n{command}\n```"))
}
