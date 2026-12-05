//! Stories: how a component shows itself in the Studio. A story names its controls (choices and
//! toggles), and every combination of their values is one state of the component. The Studio
//! draws the chosen combination on its stage, lists every combination in a strip under it, and
//! shows the code for the one chosen.
//!
//! ```
//! use studio_ui::story::{Args, Control, Story};
//! fn render(a: &Args, _dark: bool) -> rune::El { rune::text(a.choice("size")) }
//! fn code(a: &Args) -> String { format!("Thing::new().size(\"{}\")", a.choice("size")) }
//! pub const THING: Story = Story {
//!     id: "thing",
//!     title: "Thing",
//!     group: "Components",
//!     summary: "One line on what it is for.",
//!     usage: "When to reach for it, and when not to.",
//!     controls: &[
//!         Control::choice("size", "Size", &["Medium", "Small"]),
//!         Control::toggle("disabled", "Disabled"),
//!     ],
//!     render,
//!     code,
//! };
//! assert_eq!(THING.combinations(), 4);
//! ```

use rune::El;

/// One component page in the Studio.
#[derive(Clone, Copy)]
pub struct Story {
    /// Stable id, used in the Studio's address and for headless snapshots.
    pub id: &'static str,
    pub title: &'static str,
    /// The sidebar group it sits under.
    pub group: &'static str,
    /// One line under the title.
    pub summary: &'static str,
    /// When to use it, shown under the stage.
    pub usage: &'static str,
    pub controls: &'static [Control],
    /// Draws the component for one combination, in the dark or light appearance.
    pub render: fn(&Args, bool) -> El,
    /// The code that makes that combination.
    pub code: fn(&Args) -> String,
}

/// A property the Studio lets you change. The first option (or "off") is the default.
#[derive(Clone, Copy, Debug)]
pub enum Control {
    Choice { key: &'static str, label: &'static str, options: &'static [&'static str] },
    Toggle { key: &'static str, label: &'static str },
}

impl Control {
    pub const fn choice(key: &'static str, label: &'static str, options: &'static [&'static str]) -> Control {
        Control::Choice { key, label, options }
    }

    pub const fn toggle(key: &'static str, label: &'static str) -> Control {
        Control::Toggle { key, label }
    }

    pub fn key(&self) -> &'static str {
        match self {
            Control::Choice { key, .. } | Control::Toggle { key, .. } => key,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Control::Choice { label, .. } | Control::Toggle { label, .. } => label,
        }
    }

    /// How many values it takes.
    pub fn count(&self) -> usize {
        match self {
            Control::Choice { options, .. } => options.len().max(1),
            Control::Toggle { .. } => 2,
        }
    }
}

/// The values of a story's controls for one combination.
#[derive(Clone, Copy)]
pub struct Args<'a> {
    controls: &'a [Control],
    combination: usize,
}

impl<'a> Args<'a> {
    pub fn new(story: &'a Story, combination: usize) -> Args<'a> {
        Args { controls: story.controls, combination: combination % story.combinations() }
    }

    /// The value index of every control, first control first.
    pub fn values(&self) -> Vec<usize> {
        let mut rest = self.combination;
        self.controls
            .iter()
            .map(|c| {
                let v = rest % c.count();
                rest /= c.count();
                v
            })
            .collect()
    }

    fn value(&self, key: &str) -> Option<(usize, &Control)> {
        let i = self.controls.iter().position(|c| c.key() == key)?;
        Some((self.values()[i], &self.controls[i]))
    }

    /// The chosen option of a choice control. Panics if the story has no such choice.
    #[track_caller]
    pub fn choice(&self, key: &str) -> &'static str {
        match self.value(key) {
            Some((v, Control::Choice { options, .. })) => options[v],
            _ => panic!("no choice control \"{key}\""),
        }
    }

    /// Whether a toggle is on. Panics if the story has no such toggle.
    #[track_caller]
    pub fn toggle(&self, key: &str) -> bool {
        match self.value(key) {
            Some((v, Control::Toggle { .. })) => v == 1,
            _ => panic!("no toggle control \"{key}\""),
        }
    }

    /// A short name for this combination: what differs from the default, or "Default".
    pub fn caption(&self) -> String {
        let parts: Vec<&str> = self
            .controls
            .iter()
            .zip(self.values())
            .filter(|(_, v)| *v != 0)
            .map(|(c, v)| match c {
                Control::Choice { options, .. } => options[v],
                Control::Toggle { label, .. } => label,
            })
            .collect();
        if parts.is_empty() { "Default".into() } else { parts.join(" · ") }
    }
}

impl Story {
    /// How many combinations of control values there are.
    pub fn combinations(&self) -> usize {
        self.controls.iter().map(Control::count).product::<usize>().max(1)
    }

    /// The combination with control `index` set to `value` and the rest as in `combination`.
    pub fn with_value(&self, combination: usize, index: usize, value: usize) -> usize {
        let mut values = Args::new(self, combination).values();
        if let Some(v) = values.get_mut(index) {
            *v = value % self.controls[index].count();
        }
        let mut out = 0;
        for (c, v) in self.controls.iter().zip(values).rev() {
            out = out * c.count() + v;
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render(_: &Args, _: bool) -> El {
        rune::el()
    }
    fn code(_: &Args) -> String {
        String::new()
    }
    const S: Story = Story {
        id: "s",
        title: "S",
        group: "G",
        summary: "",
        usage: "",
        controls: &[Control::choice("size", "Size", &["Medium", "Small", "Large"]), Control::toggle("disabled", "Disabled")],
        render,
        code,
    };

    #[test]
    fn combinations_cover_every_value_once() {
        assert_eq!(S.combinations(), 6);
        let mut seen: Vec<(String, bool)> = (0..6).map(|i| { let a = Args::new(&S, i); (a.choice("size").into(), a.toggle("disabled")) }).collect();
        seen.sort();
        seen.dedup();
        assert_eq!(seen.len(), 6);
        assert_eq!(Args::new(&S, 0).caption(), "Default");
    }

    #[test]
    fn setting_one_control_keeps_the_others() {
        let c = S.with_value(0, 1, 1);
        assert!(Args::new(&S, c).toggle("disabled"));
        let c = S.with_value(c, 0, 2);
        let a = Args::new(&S, c);
        assert_eq!((a.choice("size"), a.toggle("disabled")), ("Large", true));
        assert_eq!(a.caption(), "Large · Disabled");
    }
}
