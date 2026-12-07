//! The components' stories, for the Studio.

use rune::{El, row, text};

use crate::color::Colors;
use crate::components::{Block, BlockStyle, Button, Chip, Choice, Kind, Lane, Look, Menu, MenuItem, Timeline, Trigger, input, menu, select, card, segmented, switch};
use crate::story::{Args, Control, Story};
use crate::{space, text as ty};

fn kind(name: &str) -> Kind {
    match name {
        "Primary" => Kind::Primary,
        "Ghost" => Kind::Ghost,
        _ => Kind::Secondary,
    }
}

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
            b = b.icon(&crate::icons::ADD);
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

/// The segmented control's look, by the name the Studio shows.
pub fn segmented_look(a: &Args) -> crate::components::SegmentedLook {
    if a.choice("look") == "Line" { crate::components::SegmentedLook::Line } else { crate::components::SegmentedLook::Ink }
}

pub const SEGMENTED: Story = Story {
    id: "segmented",
    title: "Segmented",
    group: "Components",
    summary: "A few options side by side, one chosen.",
    usage: "For two to four short options that change a view at once, like an appearance or a mode. Ink where the control stands on its own; Line among other controls, or to switch between views like tabs. More options, or longer ones, want a menu.",
    controls: &[Control::choice("look", "Look", &["Ink", "Line"]), Control::choice("chosen", "Chosen", &["Light", "Dark", "Auto"])],
    render: |a, dark| {
        let chosen = ["Light", "Dark", "Auto"].iter().position(|o| *o == a.choice("chosen")).unwrap_or(0);
        segmented::<()>(&Colors::new(dark), "story/segmented", "Appearance", &["Light", "Dark", "Auto"], chosen, segmented_look(a), |_, _| {})
    },
    code: |a| format!("segmented(&c, \"scheme\", \"Appearance\", &[\"Light\", \"Dark\", \"Auto\"], /* {} */ chosen, SegmentedLook::{},\n    |s: &mut App, i| ..)", a.choice("chosen"), a.choice("look")),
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
    code: |_| "card(&c, \"foundations\")\n    .child(text(\"Foundations\").font(text::heading()).color(c.text))".into(),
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

/// The select's trigger, by the name the Studio shows.
pub fn select_look(a: &Args) -> Trigger {
    if a.choice("trigger") == "Ghost" { Trigger::Ghost } else { Trigger::Edges }
}

/// The select's sample options, with their icons when the story asks for them.
pub fn select_options(a: &Args) -> [Choice<'static>; 3] {
    let o = [("Day", &crate::icons::CALENDAR), ("Timeline", &crate::icons::TIME), ("Map", &crate::icons::LOCATION)];
    o.map(|(l, i)| if a.toggle("icons") { Choice::new(l).icon(i) } else { Choice::new(l) })
}

pub const SELECT: Story = Story {
    id: "select",
    title: "Select",
    group: "Components",
    summary: "One value from a list: the chosen one shows, the rest open in a menu.",
    usage: "For a choice among more options than a segmented control holds, or where the choice is set once and left. The Properties panel on this page uses it.",
    controls: &[Control::choice("trigger", "Trigger", &["Edges", "Ghost"]), Control::toggle("icons", "Icons"), Control::toggle("open", "Open")],
    render: |a, dark| {
        let c = Colors::new(dark);
        select::<()>(&c, "story/select", "View", &select_options(a), 1, a.toggle("open"), select_look(a), |_| {}, |_, _| {})
    },
    code: |a| {
        let t = select_look(a);
        let options = if a.toggle("icons") {
            "[Choice::new(\"Day\").icon(&icons::CALENDAR), Choice::new(\"Timeline\").icon(&icons::TIME), Choice::new(\"Map\").icon(&icons::LOCATION)]"
        } else {
            "[\"Day\", \"Timeline\", \"Map\"]"
        };
        format!("select(&c, \"view\", \"View\", &{options}, s.view, s.view_open, Trigger::{t:?},\n    |s: &mut App| s.view_open = !s.view_open,\n    |s: &mut App, i| {{ s.view = i; s.view_open = false }})")
    },
};

/// The menu story's sample: what a chat message's "more" button might hold.
/// `press` adds what opens it to the trigger.
pub fn sample_menu(c: &Colors, open: bool, press: impl FnOnce(El) -> El) -> Menu {
    let trigger = press(Button::new("story/menu/more", "More").icon(&crate::icons::MORE).icon_only().kind(Kind::Ghost).build(c));
    Menu::new("story/menu")
        .label("Message")
        .trigger(trigger)
        .open(open)
        .item(MenuItem::new("Copy").icon(&crate::icons::COPY).shortcut("⌘C"))
        .item(MenuItem::new("Copy link").icon(&crate::icons::LINK).shortcut("⇧⌘C"))
        .item(MenuItem::new("Retry").icon(&crate::icons::RENEW))
        .separator()
        .item(MenuItem::new("Show tools").checked(true))
        .item(MenuItem::new("Show times").checked(false))
        .separator()
        .item(MenuItem::new("Delete").icon(&crate::icons::TRASH).danger(true))
}

pub const CHIP: Story = Story {
    id: "chip",
    title: "Chip",
    group: "Components",
    summary: "A value you press to change: a day, a time, a person. Quiet until the pointer is on it.",
    usage: "For the properties of a thing being made or edited, one row per kind with the icon on the first chip, so the icon labels the row. Pressing one usually opens a menu of choices.",
    controls: &[Control::toggle("icon", "Icon"), Control::toggle("muted", "Muted")],
    render: |a, dark| {
        let c = Colors::new(dark);
        let mut first = Chip::new("story/chip/day", "Tomorrow").muted(a.toggle("muted"));
        if a.toggle("icon") {
            first = first.icon(&crate::icons::CALENDAR);
        }
        row().gap(space::s0_5()).child(first.build(&c)).child(Chip::new("story/chip/time", "4:00 – 4:30 PM").build(&c))
    },
    code: |a| {
        let icon = if a.toggle("icon") { ".icon(&icons::CALENDAR)" } else { "" };
        let muted = if a.toggle("muted") { ".muted(true)" } else { "" };
        format!("row()\n    .child(Chip::new(\"day\", \"Tomorrow\"){icon}{muted}.build(&c).on_press_tx(day_menu))\n    .child(Chip::new(\"time\", \"4:00 – 4:30 PM\").build(&c).on_press_tx(time_menu))")
    },
};

pub const MENU: Story = Story {
    id: "menu",
    title: "Menu",
    group: "Components",
    summary: "Actions behind a button: icons, shortcuts, checks, sections and submenus.",
    usage: "For actions that don't each earn a button: a message's More, an Attach with several sources. It opens on whichever side has room and takes the keyboard while open.",
    controls: &[Control::toggle("open", "Open")],
    render: |a, dark| {
        let c = Colors::new(dark);
        // The live stage opens it; a still shows only the trigger.
        let _ = a;
        menu(&c, sample_menu(&c, false, |t| t), &mut Vec::new())
    },
    code: |_| {
        "// `layer` is mounted at the app's root.\nmenu(&c, Menu::new(\"more\")\n    .trigger(more_button)\n    .open(s.more_open)\n    .on_close(|s: &mut App| s.more_open = false)\n    .item(MenuItem::new(\"Copy\").icon(&icons::COPY).shortcut(\"⌘C\").on_select(copy))\n    .separator()\n    .item(MenuItem::new(\"Delete\").icon(&icons::TRASH).danger(true).on_select(delete)), &mut layer)".to_owned()
    },
};

fn hue(c: &Colors, h: f32) -> rune::Color {
    let i = match h as i32 {
        60 => 0,   // clay: Lunch, Priya
        150 => 2,  // moss: Inbox
        250 => 3,  // teal: Work
        _ => 4,    // plum: AI Harness, Rahul
    };
    c.categories[i]
}

/// The timeline story's day: a lone lane, or yours beside two people's.
pub fn timeline_demo(c: &Colors, key: &str, people: bool, now: bool, pick: bool, markers: bool, width: f32) -> rune::El {
    let mine = vec![
        Block::new(9.0, 9.5, hue(c, 150.0)),
        Block::new(10.5, 10.75, hue(c, 250.0)),
        Block::new(11.0, 11.75, hue(c, 320.0)),
        Block::new(13.0, 14.0, hue(c, 60.0)),
        Block::new(14.5, 15.0, hue(c, 250.0)),
        Block::new(16.0, 16.5, hue(c, 250.0)),
    ];
    let mut t = Timeline::new(key, 8.0, 19.0, width);
    if people {
        let busy = |a: f32, b: f32, h: f32| Block::new(a, b, hue(c, h)).style(BlockStyle::Busy);
        t = t
            .lane(Lane::new(mine).label("You"))
            .lane(Lane::new(vec![busy(9.5, 10.5, 60.0), busy(14.0, 15.0, 60.0), busy(17.0, 18.0, 60.0)]).label("Priya"))
            .lane(Lane::new(vec![busy(10.0, 12.0, 280.0), busy(16.5, 17.5, 280.0)]).label("Rahul"))
            .free(vec![(8.0, 9.0), (12.0, 13.0), (15.0, 16.0), (18.0, 19.0)]);
    } else {
        t = t.lane(Lane::new(mine));
    }
    if now {
        t = t.now(10.3);
    }
    if pick {
        t = t.pick(12.0, 12.75);
    }
    t.markers(markers).build(c)
}

pub const TIMELINE: Story = Story {
    id: "timeline",
    title: "Timeline",
    group: "Components",
    summary: "Hours as lanes of blocks: a day at a glance, or several people's side by side.",
    usage: "To show when things happen, not what they are. One lane for a day; a labelled lane per person to find a time, with their busy time hatched and the slot being picked outlined. Blocks are solid (a meeting), busy (taken), or ghost (where something would go).",
    controls: &[Control::choice("lanes", "Lanes", &["One", "People"]), Control::toggle("now", "Now"), Control::toggle("pick", "Picking"), Control::toggle("hide", "Hide markers")],
    render: |a, dark| timeline_demo(&Colors::new(dark), "story/timeline", a.choice("lanes") == "People", a.toggle("now"), a.toggle("pick"), !a.toggle("hide"), 300.0),
    code: |a| {
        let mut s = String::from("Timeline::new(\"day\", 8.0, 19.0, 360.0)\n");
        if a.choice("lanes") == "People" {
            s.push_str("    .lane(Lane::new(mine).label(\"You\"))\n    .lane(Lane::new(priya_busy).label(\"Priya\"))\n    .free(everyone_free)\n");
        } else {
            s.push_str("    .lane(Lane::new(vec![Block::new(10.5, 10.75, color), ..]))\n");
        }
        if a.toggle("now") {
            s.push_str("    .now(10.3)\n");
        }
        if a.toggle("pick") {
            s.push_str("    .pick(12.0, 12.75)\n");
        }
        if a.toggle("hide") {
            s.push_str("    .markers(false)\n");
        }
        s.push_str("    .build(&c)");
        s
    },
};

/// Every component's story, in sidebar order.
pub fn all() -> Vec<Story> {
    vec![BUTTON, INPUT, SELECT, MENU, CHIP, SEGMENTED, SWITCH, CARD, TIMELINE]
}

