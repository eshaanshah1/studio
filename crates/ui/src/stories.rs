//! The components' stories, for the Studio.

use rune::{row, text};

use crate::color::Colors;
use crate::components::{Button, Kind, Look, input, card, segmented, switch};
use crate::story::{Control, Story};
use crate::{space, text as ty};

fn kind(name: &str) -> Kind {
    match name {
        "Primary" => Kind::Primary,
        "Ghost" => Kind::Ghost,
        _ => Kind::Secondary,
    }
}

static ICON: rune::Icon = rune::Icon::svg(
    "studio-ui-story-plus",
    r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round"><path d="M5 12h14"/><path d="M12 5v14"/></svg>"#,
);

pub const BUTTON: Story = Story {
    id: "button",
    title: "Button",
    group: "Components",
    summary: "An action: a label, an optional icon, and one of three weights.",
    usage: "Primary for the one main action in view; Secondary for the rest; Ghost in toolbars and lists, where many sit together.",
    controls: &[
        Control::choice("kind", "Kind", &["Secondary", "Primary", "Ghost"]),
        Control::toggle("icon", "Icon"),
        Control::toggle("icon_only", "Icon only"),
    ],
    render: |a, dark| {
        let mut b = Button::new("story/button", "New palette").kind(kind(a.choice("kind")));
        if a.toggle("icon") || a.toggle("icon_only") {
            b = b.icon(&ICON);
        }
        if a.toggle("icon_only") {
            b = b.icon_only();
        }
        b.build(&Colors::new(dark))
    },
    code: |a| {
        let mut s = String::from("Button::new(\"new\", \"New palette\")");
        if a.choice("kind") != "Secondary" {
            s += &format!("\n    .kind(Kind::{})", a.choice("kind"));
        }
        if a.toggle("icon") || a.toggle("icon_only") {
            s += "\n    .icon(&PLUS)";
        }
        if a.toggle("icon_only") {
            s += "\n    .icon_only()";
        }
        s + "\n    .build(&c)\n    .on_press(|s: &mut App| ..)"
    },
};

pub const SEGMENTED: Story = Story {
    id: "segmented",
    title: "Segmented",
    group: "Components",
    summary: "A few options side by side, one chosen.",
    usage: "For two to four short options that change a view at once, like an appearance or a mode. More options, or longer ones, want a menu.",
    controls: &[Control::choice("chosen", "Chosen", &["Light", "Dark", "Auto"])],
    render: |a, dark| {
        let chosen = ["Light", "Dark", "Auto"].iter().position(|o| *o == a.choice("chosen")).unwrap_or(0);
        segmented::<()>(&Colors::new(dark), "story/segmented", "Appearance", &["Light", "Dark", "Auto"], chosen, |_, _| {})
    },
    code: |a| format!("segmented(&c, \"scheme\", \"Appearance\", &[\"Light\", \"Dark\", \"Auto\"], /* {} */ chosen, |s: &mut App, i| ..)", a.choice("chosen")),
};

pub const SWITCH: Story = Story {
    id: "switch",
    title: "Switch",
    group: "Components",
    summary: "On or off, applied at once.",
    usage: "For a setting that takes effect the moment it flips. A choice that waits for a Save wants a checkbox.",
    controls: &[Control::toggle("on", "On")],
    render: |a, dark| switch(&Colors::new(dark), "story/switch", a.toggle("on"), "Auto-play"),
    code: |a| format!("switch(&c, \"autoplay\", {}, \"Auto-play\")\n    .on_press(|s: &mut App| ..)", a.toggle("on")),
};

pub const CARD: Story = Story {
    id: "card",
    title: "Card",
    group: "Components",
    summary: "A surface one step above the page, with a hairline edge.",
    usage: "To group things that belong together on a page. Don't put a card inside a card.",
    controls: &[],
    render: |_, dark| {
        let c = Colors::new(dark);
        card(&c, "story/card")
            .w(280.0)
            .child(text("Foundations").font(ty::heading()).color(c.text))
            .child(text("Colour, type, spacing and radii: the tokens everything is built from.").font(ty::body()).color(c.text_muted).w_full().wrap())
            .child(row().pt(space::s1()).child(text("4 pages").font(ty::small()).color(c.text_faint)))
    },
    code: |_| "card(&c, \"foundations\")\n    .child(text(\"Foundations\").font(text::HEADING).color(c.text))".into(),
};

/// The input's looks, by the names the Studio shows.
pub fn look(name: &str) -> Look {
    match name {
        "Flat" => Look::Flat,
        _ => Look::Sunk,
    }
}

pub const INPUT: Story = Story {
    id: "input",
    title: "Input",
    group: "Components",
    summary: "A line of text to type: a name, a search, a value.",
    usage: "One line, the height of a button, so a field and its button sit in a row. The placeholder says what goes in, not how.",
    controls: &[Control::choice("look", "Look", &["Sunk", "Flat"]), Control::toggle("filled", "Filled"), Control::choice("caret", "Caret", &["System", "Bar", "Thin", "Block", "Underline"]), Control::toggle("glide", "Glide")],
    render: |a, dark| {
        let c = Colors::new(dark);
        let edit = rune::TextEdit::new(if a.toggle("filled") { "Midnight navy" } else { "" });
        input(&c, "story/input", &edit, "Palette name", look(a.choice("look")), |f| f).w(240.0)
    },
    code: |a| {
        let mut s = format!("input(&c, \"name\", &s.name, \"Palette name\", Look::{}, |f| f.on_edit(|s: &mut App| &mut s.name))", a.choice("look"));
        if a.choice("caret") != "System" {
            s += &format!("\n\n// In the view, over the field (hide its own caret on the field):\nif let Some(at) = cx.caret(\"name\") {{\n    root = root.child(caret(&c, at, Shape::{}, {}));\n}}", a.choice("caret"), a.toggle("glide"));
        }
        s
    },
};

/// Every component's story, in sidebar order.
pub fn all() -> Vec<Story> {
    vec![BUTTON, INPUT, SEGMENTED, SWITCH, CARD]
}

