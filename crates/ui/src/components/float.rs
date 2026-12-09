//! A float: a few words, and one way back, floating just over what they are about (the composer)
//! while something can still be taken back: "Settled · Keep it ⌘Z", "Guest link copied · Undo".
//! The menu's surface (the page's hairline, the soft shadow, the large radius), its words muted,
//! a ghost button with its key. The app anchors it (`rune_kit::popover::anchored`) and takes it
//! away when the moment passes.

use rune::{El, row, text};

use crate::color::Colors;
use crate::components::button::{Button, HEIGHT, Kind};
use crate::{radius, space, text as ty};

pub struct Float {
    key: String,
    words: String,
    action: Option<(String, Option<String>)>,
}

impl Float {
    pub fn new(key: impl Into<String>, words: impl Into<String>) -> Float {
        Float { key: key.into(), words: words.into(), action: None }
    }

    /// The way back, as a ghost button keyed `{key}/action`, with its key hint ("⌘Z").
    pub fn action(mut self, label: impl Into<String>, hint: Option<&str>) -> Float {
        self.action = Some((label.into(), hint.map(str::to_owned)));
        self
    }

    /// `on_action` is what its button does. Without an action it is the words alone, for
    /// something said in passing (a refusal, a copy).
    pub fn build<S: 'static>(self, c: &Colors, on_action: impl Fn(&mut S) + 'static) -> El {
        let mut f = row()
            .key(self.key.clone())
            .role("status")
            .pl(space::s3())
            .pr(if self.action.is_some() { space::s1() } else { space::s3() })
            .py(space::s1())
            .min_h(HEIGHT + space::s2())
            .gap(space::s2())
            .items_center()
            .radius(radius::lg())
            .fill(c.surface)
            .border(1.0, c.border)
            .shadow(8.0, 24.0, c.shadow)
            .child(text(self.words).font(ty::body()).color(c.text_muted).single_line());
        if let Some((label, hint)) = self.action {
            let mut b = Button::new(format!("{}/action", self.key), label).kind(Kind::Ghost);
            if let Some(h) = &hint {
                b = b.hint(h.clone());
            }
            f = f.child(b.build(c).on_press(on_action));
        }
        f
    }
}
