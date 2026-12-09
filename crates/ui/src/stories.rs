//! The components' stories, for the Studio.

use rune::{El, col, row, text};

use crate::color::Colors;
use crate::components::{Float, pick, Block, BlockStyle, Button, Chip, RowTool, date_time, Choice, ChoiceRow, ChoiceTile, Kind, Lane, Look, Menu, MenuItem, Timeline, Trigger, input, menu, select, card, segmented, switch};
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
    usage: "Primary for the one main action in view; Secondary for the rest; Ghost in toolbars and lists, where many sit together. Small for a press inside a row of text, like a pull request's Squash beside its title: a 20-point face that still answers a 24-point press.",
    controls: &[
        Control::choice("kind", "Kind", &["Secondary", "Primary", "Ghost"]),
        Control::toggle("icon", "Icon"),
        Control::toggle("icon_only", "Icon only"),
        Control::toggle("hint", "Key hint"),
        Control::toggle("small", "Small"),
    ],
    render: |a, dark| {
        let mut b = Button::new("story/button", "New palette").kind(kind(a.choice("kind")));
        if a.toggle("small") {
            b = b.small();
        }
        if a.toggle("hint") {
            b = b.hint("1");
        }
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
        if a.toggle("hint") {
            s += "\n    .hint(\"1\")";
        }
        if a.toggle("small") {
            s += "\n    .small()";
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

pub const CHOICE_ROW: Story = Story {
    id: "choice-row",
    title: "Choice row",
    group: "Components",
    summary: "One option of several to pick from: its words, what picking it means, and the key that picks it.",
    usage: "For a question's options, one row each. The square fills once picked; the row the keys are on lifts as the pointer would lift it. Options that carry a picture want tiles.",
    controls: &[Control::toggle("picked", "Picked"), Control::toggle("lit", "Lit"), Control::toggle("tag", "Tagged"), Control::toggle("disabled", "Disabled")],
    render: |a, dark| {
        let c = Colors::new(dark);
        let mut r = ChoiceRow::new("story/choice", "5 tries").detail("Rides out a few minutes of a bad link").hint("2").picked(a.toggle("picked")).lit(a.toggle("lit")).disabled(a.toggle("disabled"));
        if a.toggle("tag") {
            r = r.tag("Suggested");
        }
        rune::col().w(360.0).child(r.build(&c))
    },
    code: |a| {
        let tag = if a.toggle("tag") { "\n    .tag(\"Suggested\")" } else { "" };
        format!("ChoiceRow::new(\"tries/5\", \"5 tries\")\n    .detail(\"Rides out a few minutes of a bad link\"){tag}\n    .hint(\"2\")\n    .picked({})\n    .lit({})\n    .build(&c)\n    .on_press(|s: &mut App| ..)", a.toggle("picked"), a.toggle("lit"))
    },
};

pub const CHOICE_TILE: Story = Story {
    id: "choice-tile",
    title: "Choice tile",
    group: "Components",
    summary: "An option picked by looking at it: its picture over its words.",
    usage: "For options that each carry a picture (a mockup, a screenshot). Lay them in a row, each growing to an equal share; the question card puts three to a row.",
    controls: &[Control::toggle("picked", "Picked"), Control::toggle("lit", "Lit")],
    render: |a, dark| {
        let c = Colors::new(dark);
        let tile = |key: &str, label: &str, hue: usize, picked: bool, lit: bool| ChoiceTile::new(key, label, rune::el().fill(c.categories[hue])).hint(key.chars().last().map(String::from).unwrap_or_default()).picked(picked).lit(lit).build(&c);
        row().w(480.0).gap(space::s1_5()).child(tile("story/tile/1", "A drawing and a line", 3, a.toggle("picked"), a.toggle("lit"))).child(tile("story/tile/2", "Words alone", 1, false, false))
    },
    code: |a| format!("ChoiceTile::new(\"art\", \"A drawing and a line\", el().pixels_fit(&picture, SurfaceFit::Fill))\n    .hint(\"1\")\n    .picked({})\n    .lit({})\n    .build(&c)\n    .on_press(|s: &mut App| ..)", a.toggle("picked"), a.toggle("lit")),
};

const STORY_PATCH: &str = "diff --git a/src/upload/client.rs b/src/upload/client.rs
--- a/src/upload/client.rs
+++ b/src/upload/client.rs
@@ -12,3 +12,6 @@ impl Uploader {
     pub fn send(&self, file: &File) -> Result<Receipt> {
-        self.client.put(&self.url, file).send()
+        retry(MAX_WAIT, || {
+            self.client.put(&self.url, file).send()
+        })
     }
";

pub const PERMISSION: Story = Story {
    id: "permission",
    title: "Permission card",
    group: "Components",
    summary: "A call waiting for a yes: what it would run or change, why it stopped, and the answers in key order.",
    usage: "Docked in the composer while an agent waits on the person. The first answer is the one to take, on the accent; the others say how far a yes reaches. A no in words is typed in the composer's field under it.",
    controls: &[Control::choice("body", "Body", &["Command", "Edit", "Plan"]), Control::toggle("reason", "Reason"), Control::toggle("failed", "Failed")],
    render: |a, dark| {
        use crate::views::permission::{Permission, code};
        let c = Colors::new(dark);
        let answer = |key: &str, label: &str, n: &str, k: Kind| Button::new(format!("story/permission/{key}"), label).kind(k).hint(n).build(&c);
        let p = match a.choice("body") {
            "Edit" => {
                let st = rune_kit::diff::DiffState::new(rune_kit::diff::parse(STORY_PATCH));
                let diff = crate::views::diff::diff_bare(&st, &c, "story/permission/diff", |s: &rune_kit::diff::DiffState| s, |s: &mut rune_kit::diff::DiffState| s);
                Permission::new("story/permission", &crate::icons::FILE_DIFF, "upload/client.rs", "Edit")
                    .body_sized(rune::col().w_full().h(180.0).child(diff))
                    .answer(answer("allow", "Allow once", "1", Kind::Primary))
                    .answer(answer("always", "Accept every edit this session", "2", Kind::Secondary))
                    .answer(answer("deny", "Deny", "3", Kind::Secondary))
            }
            "Plan" => Permission::new("story/permission", &rune_kit::glyphs::FILE_TEXT, "Retry uploads with backoff", "Plan")
                .body(crate::views::chat::prose(&c, "1. Wrap `Uploader::send` in a loop that doubles the wait.\n2. Retry only timeouts and 5xx answers.\n3. Add a test that fakes two timeouts."))
                .answer(answer("allow", "Start on it", "1", Kind::Primary))
                .answer(answer("always", "Start, and accept every edit", "2", Kind::Secondary))
                .answer(answer("deny", "Keep planning", "3", Kind::Secondary)),
            _ => Permission::new("story/permission", &crate::icons::TERMINAL, "Commit and push the retry work", "Bash")
                .body(code(&c, "git commit -am \"Retry uploads\"\n&& git push -u origin retry-uploads"))
                .answer(answer("allow", "Allow once", "1", Kind::Primary))
                .answer(answer("always", "Always allow git push in this repo", "2", Kind::Secondary))
                .answer(answer("deny", "Deny", "3", Kind::Secondary)),
        };
        let p = if a.toggle("reason") { p.reason("A hook in this repo asks before anything is pushed.") } else { p };
        let p = if a.toggle("failed") { p.failed("Your answer didn't arrive. Try again.") } else { p };
        rune::col().w(560.0).child(p.build(&c))
    },
    code: |a| {
        let body = match a.choice("body") {
            "Edit" => ".body_sized(col().h(180.0).child(diff_bare(s, &c, \"call/diff\", get, get_mut)))",
            "Plan" => ".body(reply(&c, &plan))",
            _ => ".body(code(&c, &command))",
        };
        format!("Permission::new(\"call\", &icons::TERMINAL, title, \"Bash\")\n    {body}\n    .answer(Button::new(\"allow\", \"Allow once\").kind(Kind::Primary).hint(\"1\").build(&c).on_press(allow))\n    .answer(Button::new(\"deny\", \"Deny\").hint(\"2\").build(&c).on_press(deny))\n    .build(&c)")
    },
};

pub const QUESTION: Story = Story {
    id: "question",
    title: "Question card",
    group: "Components",
    summary: "A round of questions, one at a time: the question, its choices, and the moves through the round.",
    usage: "Docked in the composer while an agent waits on an answer; the composer's field is the person's own answer. Picking answers a one-pick question; a multi-pick one, or a round of several, ends with Send.",
    controls: &[Control::choice("choices", "Choices", &["Rows", "Tiles"]), Control::toggle("multi", "Any number"), Control::toggle("round", "Several"), Control::toggle("folded", "Folded")],
    render: |a, dark| {
        use crate::views::question::Question;
        let c = Colors::new(dark);
        let multi = a.toggle("multi");
        let mut q = Question::new("story/question", "How many tries before an upload gives up?").multi(multi).folded(a.toggle("folded"));
        if a.toggle("round") {
            q = q.at(1, 3);
        }
        if a.choice("choices") == "Tiles" {
            for (i, (label, hue)) in [("A drawing and a line", 3), ("Words alone", 1), ("First steps", 2)].into_iter().enumerate() {
                q = q.tile(ChoiceTile::new(format!("story/question/{i}"), label, rune::el().fill(c.categories[hue])).hint((i + 1).to_string()).picked(i == 0).build(&c));
            }
        } else {
            for (i, (label, detail)) in [("3 tries", "Gives up within a minute"), ("5 tries", "Rides out a few minutes of a bad link"), ("Until cancelled", "Never gives up on its own")].into_iter().enumerate() {
                let r = ChoiceRow::new(format!("story/question/{i}"), label).detail(detail).hint((i + 1).to_string()).picked(i == 1 || (multi && i == 0));
                q = q.choice(if i == 1 { r.tag("Suggested") } else { r }.build(&c));
            }
        }
        if multi || a.toggle("round") {
            q = q.send(Button::new("story/question/send", if a.toggle("round") { "Next" } else { "Send" }).kind(Kind::Primary).build(&c));
        }
        rune::col().w(560.0).child(q.build::<()>(&c, |_, _, _| {}))
    },
    code: |a| {
        let round = if a.toggle("round") { "\n    .at(1, 3)" } else { "" };
        format!("Question::new(\"ask\", text)\n    .multi({}){round}\n    .choice(ChoiceRow::new(\"5\", \"5 tries\").hint(\"2\").build(&c).on_press(pick))\n    .send(Button::new(\"send\", \"Send\").kind(Kind::Primary).build(&c).on_press(send))\n    .build(&c, |s: &mut App, m, _| s.moved(m))", a.toggle("multi"))
    },
};

pub const SECRETS: Story = Story {
    id: "secrets",
    title: "Secrets",
    group: "Components",
    summary: "Keys and tokens an agent asks for: a row each, the name beside its masked field, then Decline or Save.",
    usage: "Docked in the composer as a question is, though never answered from the composer's field. Return in the last field saves, as Save does.",
    controls: &[Control::toggle("typed", "Typed")],
    render: |a, dark| {
        use crate::views::secrets::Secrets;
        let c = Colors::new(dark);
        let key = rune::TextEdit::new(if a.toggle("typed") { "sample-key-0042" } else { "" });
        let secret = rune::TextEdit::default();
        let edit = rune::TextEdit::default();
        let card = Secrets::new("story/secrets", "2 secrets for this session")
            .secret("STORAGE_KEY", input(&c, "story/secrets/0", &key, "To upload the sample files to the test bucket", Look::Flat, |f| f.secure()))
            .secret("STORAGE_SECRET", input(&c, "story/secrets/1", &secret, "The key's secret, for the same bucket", Look::Flat, |f| f.secure()))
            .note("Never shown in the chat")
            .typed(a.toggle("typed"))
            .build::<rune::TextEdit>(&c, |_, _| {}, |_, _| {});
        let k = crate::views::composer::Composer::new("story/secrets/composer").placeholder("Message this session").dock(card);
        rune::col().w(560.0).child(k.build::<rune::TextEdit>(&c, &edit, |s: &mut rune::TextEdit| s, |_, _| {}, |_, _| {}))
    },
    code: |_| "Composer::new(\"composer\").dock(\n    Secrets::new(\"secrets\", \"2 secrets for this session\")\n        .secret(\"STORAGE_KEY\", input(&c, \"key\", &s.key, why, Look::Flat, |f| f.secure().on_edit(|s: &mut App| &mut s.key).on_submit(save)))\n        .note(\"Never shown in the chat\")\n        .typed(!s.key.text.is_empty())\n        .build(&c, decline, save),\n)".into(),
};

pub const COMPOSER: Story = Story {
    id: "composer",
    title: "Composer",
    group: "Components",
    summary: "Where the person writes to an agent: the field, Send, and a strip of tools under it.",
    usage: "One per conversation, at its foot. Something the person answers before going on (a question, a call waiting for a yes) docks on top, and the field under it is where they answer in their own words.",
    controls: &[Control::toggle("dock", "Docked card")],
    render: |a, dark| {
        let c = Colors::new(dark);
        let edit = rune::TextEdit::default();
        let mut k = crate::views::composer::Composer::new("story/composer").placeholder(if a.toggle("dock") { "Or tell it what to do instead" } else { "Message this session" }).tool(crate::views::composer::tool(&c, "story/composer/attach", &crate::icons::ADD, "Attach"));
        if a.toggle("dock") {
            k = k.dock(
                crate::views::permission::Permission::new("story/composer/call", &crate::icons::TERMINAL, "Run the upload tests", "Bash")
                    .body(crate::views::permission::code(&c, "cargo test -p uploads"))
                    .answer(Button::new("story/composer/allow", "Allow once").kind(Kind::Primary).hint("1").build(&c))
                    .answer(Button::new("story/composer/deny", "Deny").hint("2").build(&c))
                    .build(&c),
            );
        }
        rune::col().w(560.0).child(k.build::<rune::TextEdit>(&c, &edit, |s: &mut rune::TextEdit| s, |_, _| {}, |_, _| {}))
    },
    code: |a| {
        let dock = if a.toggle("dock") { "\n    .dock(Permission::new(..).build(&c))" } else { "" };
        format!("Composer::new(\"composer\")\n    .placeholder(\"Message this session\"){dock}\n    .tool(tool(&c, \"attach\", &icons::ADD, \"Attach\"))\n    .build(&c, &s.draft, |s: &mut App| &mut s.draft, send, stop)")
    },
};

/// Every component's story, in sidebar order.
pub const ROW_TOOL: Story = Story {
    id: "row-tool",
    title: "Row tool",
    group: "Components",
    summary: "An icon that acts on the row it sits in, shown while the pointer is on the row.",
    usage: "For the one or two things a list row offers in place (snooze it, settle it), at the row's right end in place of what the row shows there at rest. Lit while what it opened is open or while it is dragged. More than two wants the row's menu.",
    controls: &[Control::toggle("lit", "Lit")],
    render: |a, dark| {
        let c = Colors::new(dark);
        row()
            .gap(space::s0_5())
            .child(RowTool::new("story/row-tool/snooze", &crate::icons::TIME, "Snooze").lit(a.toggle("lit")).build(&c))
            .child(RowTool::new("story/row-tool/settle", &crate::icons::CHECKMARK, "Settle").build(&c))
    },
    code: |a| {
        let lit = if a.toggle("lit") { "\n    .lit(s.snooze_open)" } else { "" };
        format!("RowTool::new(\"snooze\", &icons::TIME, \"Snooze\"){lit}\n    .build(&c)\n    .on_press(|s: &mut App| ..)")
    },
};

pub const DATE_TIME: Story = Story {
    id: "date-time",
    title: "Date and time",
    group: "Components",
    summary: "A date and a time, typed or stepped segment by segment.",
    usage: "For a moment the person names exactly, when the quick picks beside it don't fit: snoozing until a time, sending later. Order the date and pick the hour cycle as the Mac is set; bound it to the moments that make sense.",
    controls: &[Control::choice("order", "Order", &["en-US", "en-GB", "ISO"]), Control::toggle("h12", "12-hour")],
    render: |a, dark| {
        use crate::components::date_time::{DateTimeField, DateTimeFieldState, DateTimeValue, DateValue, TimeValue};
        let at = DateTimeValue::new(DateValue::new(2026, 12, 10).expect("a date"), TimeValue::new(14, 30, 0).expect("a time"));
        let state = DateTimeFieldState::new(Some(at));
        let f = DateTimeField::new(&state).key("story/date-time").label("When").locale(if a.choice("order") == "ISO" { "" } else { a.choice("order") }).hour_12(a.toggle("h12"));
        row().w(280.0).child(date_time(&Colors::new(dark), f))
    },
    code: |a| {
        format!("date_time(&c, DateTimeField::new(&s.when)\n    .key(\"when\")\n    .locale(\"{}\")\n    .hour_12({})\n    .on_edit(|s: &mut App| &mut s.when))", a.choice("order"), a.toggle("h12"))
    },
};

pub const FLOAT: Story = Story {
    id: "float",
    title: "Float",
    group: "Components",
    summary: "A few words and one way back, floating just over what they are about.",
    usage: "For the moment after something that can still be taken back (a settle, a snooze, a link made), just over the composer, gone when the moment passes. One action at most, a ghost button with its key. Not for news that wants an answer: that docks in the composer.",
    controls: &[Control::choice("says", "Says", &["Settled", "Snoozed", "Copied"])],
    render: |a, dark| {
        let c = Colors::new(dark);
        let f = match a.choice("says") {
            "Snoozed" => Float::new("story/float", "Snoozed till 5:12 pm").action("Keep it", Some("⌘Z")),
            "Copied" => Float::new("story/float", "Guest link copied").action("Undo", None),
            _ => Float::new("story/float", "Settled").action("Keep it", Some("⌘Z")),
        };
        row().child(f.build(&c, |_: &mut ()| {}))
    },
    code: |a| {
        let (words, action) = match a.choice("says") {
            "Snoozed" => ("Snoozed till 5:12 pm", "\"Keep it\", Some(\"⌘Z\")"),
            "Copied" => ("Guest link copied", "\"Undo\", None"),
            _ => ("Settled", "\"Keep it\", Some(\"⌘Z\")"),
        };
        format!("Float::new(\"undo\", \"{words}\")\n    .action({action})\n    .build(&c, |s: &mut App| s.undo())")
    },
};

pub const METER: Story = Story {
    id: "meter",
    title: "Meter",
    group: "Components",
    summary: "How much of something is used: a budget as a clock, what a process holds as a trace.",
    usage: "For usage in a side pane, a row of them. The clock's arc is what is spent and its hand how far through its window it is; ink it only when it runs ahead of its pace. The trace is the last minute, never coloured.",
    controls: &[Control::toggle("hot", "Ahead of pace")],
    render: |a, dark| {
        use crate::components::meter::{clock, reading, trace};
        let c = Colors::new(dark);
        let hot = a.toggle("hot").then(|| crate::color::value("rose", dark).color());
        col()
            .w(300.0)
            .child(row().w_full().justify_between().child(reading(&c, "ctx", clock(&c, 0.42, None, None), "42%", "Context", None)).child(reading(&c, "5h", clock(&c, 0.71, Some(0.55), hot), "71%", "5h", hot)).child(reading(&c, "7d", clock(&c, 0.23, Some(0.4), None), "23%", "7d", None)))
            .child(row().w_full().justify_between().child(reading(&c, "cpu", trace(&c, &[0.2, 0.3, 0.25, 0.9, 1.0, 0.8, 0.6, 0.7, 0.4, 0.5]), "140%", "CPU", None)).child(reading(&c, "mem", trace(&c, &[0.5, 0.52, 0.55, 0.6, 0.62, 0.7, 0.72, 0.74]), "1.2G", "Memory", None)))
    },
    code: |a| {
        let hot = if a.toggle("hot") { "Some(danger)" } else { "None" };
        format!("reading(&c, \"5h\", clock(&c, 0.71, Some(0.55), {hot}), \"71%\", \"5h\", {hot})\nreading(&c, \"cpu\", trace(&c, &samples), \"140%\", \"CPU\", None)")
    },
};

pub const PICK: Story = Story {
    id: "pick",
    title: "Pick",
    group: "Components",
    summary: "A choice made inside a sentence, as small as the words around it.",
    usage: "For a setting said as a sentence (\"Commits as Personal · lands on main\"), where a field would shout. Opens a menu; lit while it is open. A form of its own wants a select.",
    controls: &[Control::toggle("open", "Open")],
    render: |a, dark| {
        let c = Colors::new(dark);
        let say = |w: &str| text(w.to_owned()).font(crate::text::small()).color(c.text_faint);
        row().gap(space::s0_5()).items_center().child(say("Commits as")).child(pick(&c, "story/pick", "Commit as", "Personal", a.toggle("open"))).child(say("· lands on")).child(pick(&c, "story/pick-base", "Lands on", "main", false))
    },
    code: |a| format!("pick(&c, \"profile\", \"Commit as\", \"Personal\", {})", a.toggle("open")),
};

pub fn all() -> Vec<Story> {
    vec![BUTTON, INPUT, SELECT, MENU, CHIP, ROW_TOOL, FLOAT, PICK, METER, DATE_TIME, CHOICE_ROW, CHOICE_TILE, SEGMENTED, SWITCH, CARD, TIMELINE, SHELF, OFFER, HOVER_CARD, COMPOSER, PERMISSION, QUESTION, SECRETS, READING, ASIDE, SHELL, STEPPER, TEXT_AREA, QR, LIST_ROW, FACE, NOTICE, SETTINGS, LOG, REPORT, BAND, LIGHTBOX]
}

pub const SHELF: Story = Story {
    id: "shelf",
    title: "Shelf",
    group: "Components",
    summary: "What is being typed, or was set aside, as rows over the composer, its full width.",
    usage: "For `/` commands, `@` mentions, a mod's suggestions and the stash. Focus stays in the field: the arrows move the lit row, Return or Tab takes it, Esc closes. What was typed is answered in ink, the rest of a row muted. Two-line rows (a stashed draft and what it carries) set a taller row.",
    controls: &[Control::choice("holds", "Holds", &["Commands", "Mentions", "Stash"])],
    render: |a, dark| {
        use crate::components::shelf::{PopupItem, PopupList, marked, shelf};
        use crate::icons;
        let c = Colors::new(dark);
        let lead = |i: &'static rune::Icon| icons::balanced(i, 14.0, c.text_faint);
        let (label, items, tall): (&str, Vec<PopupItem>, Option<f32>) = match a.choice("holds") {
            "Mentions" => ("Sessions and files", vec![
                PopupItem::new("s1", "Fix the flaky clock test").leading(lead(&icons::CHAT)).description("kiln"),
                PopupItem::new("f1", "retry.rs").leading(lead(&icons::DOCUMENT)).label_with(marked(&c, "retry.rs", &[0, 1, 2])).description("src/upload"),
                PopupItem::new("f2", "retry/").leading(lead(&icons::FOLDER)).label_with(marked(&c, "retry/", &[0, 1, 2])).description("src/net"),
            ], None),
            "Stash" => ("Stashed prompts", vec![
                PopupItem::new("st1", "Try the importer on the 2GB fixture").description("orchard · Opus 5.5 · 20m"),
                PopupItem::new("st2", "Write the release notes for 3.2").description("tidewater · Sonnet 5 · 3h"),
            ], Some(52.0)),
            _ => ("Commands", vec![
                PopupItem::new("context", "/context").leading(lead(&icons::CUBE)).label_with(marked(&c, "/context", &[1, 2])).description("What is in the context window"),
                PopupItem::new("compact", "/compact").leading(lead(&icons::TERMINAL)).label_with(marked(&c, "/compact", &[1, 2])).description("[instructions] · Clear the history but keep a summary"),
                PopupItem::new("commit", "/commit").leading(lead(&icons::USER)).label_with(marked(&c, "/commit", &[1, 2])).description("Commit what is staged"),
            ], None),
        };
        let mut layer = Vec::new();
        shelf(&c, PopupList::<()>::new("story/shelf", "story/composer").label(label).items(items).active(Some(0)).open(true), 480.0, tall, &mut layer);
        col().w(480.0).h(260.0).justify_end().child(rune::el().key("story/composer").w_full().h(space::s10()).radius(crate::radius::lg()).border(1.0, c.border)).children(layer)
    },
    code: |_| "shelf(&c, PopupList::new(\"commands\", \"composer\")\n    .label(\"Commands\")\n    .items(rows)\n    .active(s.lit)\n    .open(true)\n    .on_choose(take), composer_width, None, &mut layer)".to_owned(),
};

pub const OFFER: Story = Story {
    id: "offer",
    title: "Offer",
    group: "Components",
    summary: "One thing to do next, as a round pill in the row over the composer.",
    usage: "For what the agent suggested saying, a step to open (the diff, a plan), or a time Send will obey. Its key rides on a tab over its corner only while it helps: Control held, or the pointer on the row. At most three, then the pair at the row's end.",
    controls: &[Control::toggle("keys", "Keys shown"), Control::toggle("on", "A time chosen")],
    render: |a, dark| {
        use crate::components::offer::{Offer, half, pair};
        use crate::icons;
        let c = Colors::new(dark);
        let k = |n: u8| a.toggle("keys").then(|| format!("⌃⇧{n}"));
        row().w(640.0).gap(space::s2()).items_center().pt(space::s2())
            .child(Offer::new("o1", "Review 3 changes").icon(&icons::FILE_DIFF).chord(k(1)).build(&c))
            .child(Offer::new("o2", "Exponential, up to 30s").chord(k(2)).build(&c))
            .child(Offer::new("o3", "After the 5-hour reset, 6:00pm").icon(&icons::TIMER).on(a.toggle("on")).build(&c))
            .child(rune::el().grow(1.0))
            .child(pair(&c, "nav", half(&c, "mine", &icons::LIST, "Your messages", false), half(&c, "end", &icons::ARROW_DOWN, "To the end", false)))
    },
    code: |a| format!("Offer::new(\"next/1\", \"Review 3 changes\")\n    .icon(&icons::FILE_DIFF)\n    .chord({})\n    .build(&c)", if a.toggle("keys") { "Some(\"⌃⇧1\".into())" } else { "None" }),
};

pub const HOVER_CARD: Story = Story {
    id: "hover-card",
    title: "Hover card",
    group: "Components",
    summary: "A few lines about something small, while the pointer is on it.",
    usage: "For a glyph in the strip that means more than its tooltip can say: the cold cache. A heading and its figure, then the why. Anchored with `popover::anchored`.",
    controls: &[],
    render: |_, dark| {
        let c = Colors::new(dark);
        crate::components::hover_card(&c, "story/hover", "Next message rewrites the cache", Some("84k"), &["Idle 12m, past the 5m it was cached for.", "The session will resume."])
    },
    code: |_| "hover_card(&c, \"cache/why\", \"Next message rewrites the cache\", Some(\"84k\"), &reasons)".to_owned(),
};

pub const READING: Story = Story {
    id: "reading",
    title: "Reading",
    group: "Views",
    summary: "What the app answered a command with itself, as a region of the transcript.",
    usage: "For `/context` and `/usage`: a name and figure, a line under them, and one picture, a field of dots told apart by brightness. `/status` and `/permissions` are plain facts, a list.",
    controls: &[Control::choice("reads", "Reads", &["Context", "Usage", "Status"])],
    render: |a, dark| {
        use crate::views::reading::{INNER, facts, field, foot, legend, reading, window};
        let c = Colors::new(dark);
        let s = |x: &str| x.to_owned();
        match a.choice("reads") {
            "Usage" => reading(&c, "r", "This session", "$3.8600", "Max plan · 2 windows", vec![
                col().gap(space::s2()).child(window(&c, "5-hour", "49% · 6:00pm", 0.49, None)).child(window(&c, "7-day", "85% · Fri 1:30am", 0.85, Some(c.hot))),
                col().w_full().pt(space::s2()).border_sides([1.0, 0.0, 0.0, 0.0], c.border).child(legend(&c, &[(s("This session"), s("18%"), 0.92), (s("Profile cold start"), s("6%"), 0.78)])),
            ]),
            "Status" => facts(&c, "r", "/status", &[(s("Folder"), s("~/dev/lantern")), (s("Model"), s("Opus 5.5")), (s("Effort"), s("high")), (s("Permissions"), s("Ask first"))]),
            _ => reading(&c, "r", "Context", "84.2k / 200k", "42% of the window · compacts at 160k", vec![
                field(&c, &[(186, 0.92), (48, 0.78), (20, 0.66), (10, 0.55)], 72, 9, INNER, 54.0, None),
                legend(&c, &[(s("Messages"), s("57.7k"), 0.92), (s("Tools"), s("14.8k"), 0.78), (s("System prompt"), s("6.1k"), 0.66), (s("MCP tools"), s("3.2k"), 0.55)]),
                foot(&c, vec![s("AGENTS.md 1.6k"), s("MCP tools (deferred) 4.1k")]),
            ]),
        }
    },
    code: |_| "reading(&c, \"reading/context\", \"Context\", &figure, &meta, vec![field(..), legend(..)])".to_owned(),
};

pub const ASIDE: Story = Story {
    id: "aside",
    title: "Aside",
    group: "Views",
    summary: "A side question over the composer, never part of the work.",
    usage: "For `/btw`: asked while the agent works, answered beside it, gone on Esc or the close. The session never sees it, and the aside says so.",
    controls: &[Control::toggle("answered", "Answered")],
    render: |a, dark| {
        use crate::views::aside::{Answer, aside};
        let c = Colors::new(dark);
        let answer = if a.toggle("answered") { Answer::Said("Yes: `MAX_RETRY_WAIT` in `src/upload/policy.rs`, read once at start.") } else { Answer::Waiting };
        col().w(560.0).child(aside(&c, "aside", "is the retry cap configurable anywhere?", answer, |_: &mut (), _| {}))
    },
    code: |_| "aside(&c, \"aside\", &question, Answer::Said(&answer), |s: &mut App, _| s.dismiss())".to_owned(),
};

pub const SHELL: Story = Story {
    id: "shell",
    title: "Shell",
    group: "Views",
    summary: "A command the person ran with `!`, and what it printed.",
    usage: "On the person's side, in a neutral code bubble so it reads as run rather than said. While it runs, its clock and Stop; once done, how it ended only when that is worth saying.",
    controls: &[Control::choice("ran", "Ran", &["Done", "Running", "Failed"])],
    render: |a, dark| {
        use crate::views::shell::{Ran, shell, stop};
        let c = Colors::new(dark);
        let ran = match a.choice("ran") {
            "Running" => Ran::Running { took: "0:14", hand: 0.25, stop: stop(&c, "shell") },
            "Failed" => Ran::Done { ending: Some("exit 1"), failed: Some(crate::color::value("rose", dark).color()) },
            _ => Ran::Done { ending: None, failed: None },
        };
        col().w(560.0).child(shell(&c, "shell", "git status -sb", "## retry-backoff\n M src/upload/client.rs\n?? src/upload/retry.rs", ran))
    },
    code: |_| "shell(&c, \"shell/1\", &command, &printed, Ran::Done { ending, failed })".to_owned(),
};


#[cfg(test)]
mod tests {
    use crate::story::Args;

    /// Every state of every story builds: its controls are the ones it reads.
    #[test]
    fn every_combination_renders() {
        for s in super::all() {
            for i in 0..s.combinations() {
                let a = Args::new(&s, i);
                let _ = (s.render)(&a, true);
                let _ = (s.render)(&a, false);
                let _ = (s.code)(&a);
            }
        }
    }
}

// ---- Settings, pairing, pull requests, reporting, mods and the lightbox ----

pub const STEPPER: Story = Story {
    id: "stepper",
    title: "Stepper",
    group: "Components",
    summary: "A number stepped in place, the app's words for it between − and +.",
    usage: "For a small count with sensible ends (days to keep, emulators at once). An end that cannot go further is faint. Free numbers want an input.",
    controls: &[Control::toggle("end", "At its end")],
    render: |a, dark| {
        let c = Colors::new(dark);
        row().child(crate::components::stepper(&c, "story/stepper", "Old after", if a.toggle("end") { "90 days" } else { "30 days" }, false, a.toggle("end"), |_: &mut (), _| {}))
    },
    code: |a| format!("stepper(&c, \"old-after\", \"Old after\", \"30 days\", false, {}, |s: &mut App, by| s.step(by))", a.toggle("end")),
};

pub const TEXT_AREA: Story = Story {
    id: "text-area",
    title: "Text area",
    group: "Components",
    summary: "The flat input grown to several lines, in the body or the code face.",
    usage: "For words that run to lines: a description, a prompt, a script, CSS. One line wants an input.",
    controls: &[Control::toggle("mono", "Code face")],
    render: |a, dark| {
        let c = Colors::new(dark);
        let edit = rune::TextEdit::new(if a.toggle("mono") { ":root {\n  --accent: #d08a3a;\n}" } else { "Summarise what I did yesterday across every repo." });
        col().w(420.0).child(crate::components::text_area(&c, "story/area", &edit, "Prompt", 4, a.toggle("mono"), |f| f))
    },
    code: |a| format!("text_area(&c, \"prompt\", &s.prompt, \"Prompt\", 4, {}, |f| f.on_edit(|s: &mut App| &mut s.prompt))", a.toggle("mono")),
};

pub const QR: Story = Story {
    id: "qr",
    title: "Code to scan",
    group: "Components",
    summary: "A QR code's modules, dark on the light surface whatever the appearance.",
    usage: "For pairing a phone or another Mac. The daemon draws the code; hand its modules over.",
    controls: &[],
    render: |_, _| {
        let n = 21;
        let m: Vec<Vec<bool>> = (0..n).map(|y| (0..n).map(|x| { let f = |a: usize| a < 7 || a >= n - 7; if f(x) && f(y) && !(x >= n - 7 && y >= n - 7) { let (dx, dy) = (x % (n - 7), y % (n - 7)); dx == 0 || dy == 0 || dx == 6 || dy == 6 || ((2..=4).contains(&dx) && (2..=4).contains(&dy)) } else { (x * 7 + y * 13 + x * y) % 5 < 2 } }).collect()).collect();
        crate::components::qr(&m, 168.0)
    },
    code: |_| "qr(&modules_from_blocks(&code.qr), 168.0)".to_owned(),
};

pub const LIST_ROW: Story = Story {
    id: "list-row",
    title: "List row",
    group: "Components",
    summary: "One thing in a page's list: a glyph, its name, one quiet fact, what sits at the end.",
    usage: "For pull requests, automations, anything listed by group on a page. The fact only where it is the question; the dot while it is unseen. Quiet once it is done with.",
    controls: &[Control::toggle("unseen", "Unseen"), Control::toggle("quiet", "Done with")],
    render: |a, dark| {
        use crate::components::{ListRow, list_heading};
        let c = Colors::new(dark);
        col().w(520.0).child(list_heading(&c, "Needs you", Some(1), true)).child(
            ListRow::new("story/row", "Release notes for 3.2").lead(crate::icons::balanced(&crate::icons::PULL_REQUEST, 14.0, c.text_faint)).fact("changes requested").end_words("tidewater#88").unseen(a.toggle("unseen")).quiet(a.toggle("quiet")).build(&c),
        )
    },
    code: |a| format!("ListRow::new(\"pr/88\", \"Release notes for 3.2\")\n    .lead(glyph)\n    .fact(\"changes requested\")\n    .end_words(\"tidewater#88\")\n    .unseen({})\n    .quiet({})\n    .build(&c)", a.toggle("unseen"), a.toggle("quiet")),
};

pub const FACE: Story = Story {
    id: "face",
    title: "Face",
    group: "Components",
    summary: "A person's picture, or their initial on a colour of their own until it comes.",
    usage: "Beside what someone said or did: reviewers, comments, commits. A bot's corners are squarer.",
    controls: &[Control::toggle("bot", "Bot")],
    render: |a, dark| {
        let c = Colors::new(dark);
        row().gap(space::s2()).children(["jo-lin", "mara-o", "devraj"].iter().map(|n| crate::components::face(&c, n, 24.0, None, a.toggle("bot"))))
    },
    code: |a| format!("face(&c, &login, 24.0, picture.as_ref(), {})", a.toggle("bot")),
};

pub const NOTICE: Story = Story {
    id: "notice",
    title: "Notice",
    group: "Components",
    summary: "What holds every session up, at the foot of the rail.",
    usage: "For one thing that stops all the work until the person acts (signed out) or that is under way for everyone (a restart). Nothing shows while all is well. Pressed, it opens what to do.",
    controls: &[Control::choice("says", "Says", &["Signed out", "Restarting"])],
    render: |a, dark| {
        let c = Colors::new(dark);
        let n = if a.choice("says") == "Restarting" { crate::components::notice(&c, "story/notice", &crate::icons::RENEW, "Restarting Foundry", "Building the daemon", false, false) } else { crate::components::notice(&c, "story/notice", &crate::icons::LOGIN, "Signed out of Claude Code", "Every session waits", true, false) };
        col().w(272.0).child(n)
    },
    code: |_| "notice(&c, \"rail/notice\", &icons::LOGIN, \"Signed out of Claude Code\", \"Every session waits\", true, open)".to_owned(),
};

pub const SETTINGS: Story = Story {
    id: "settings",
    title: "Settings",
    group: "Views",
    summary: "Groups of settings: a quiet heading over a card, a row each, the control at the end.",
    usage: "For a section of Settings. Paths and names in a fact take the code face. A setting that counts only while the one above is on sits under it, faint while that is off. A row that opens a page ends in a chevron.",
    controls: &[Control::toggle("off", "Parent off")],
    render: |a, dark| {
        use crate::views::settings::{Fact, group, leads, setting, under};
        let c = Colors::new(dark);
        let on = !a.toggle("off");
        col().w(560.0).gap(space::s6()).child(group(&c, "story/sleep", Some("Sleep"), vec![
            setting(&c, "awake", "Keep the Mac awake", "Keeps the Mac awake while work runs, screen locked.", None, Some(crate::components::switch(&c, "awake/on", on, "Keep the Mac awake"))),
            under(setting(&c, "after", "And after", "How long it stays awake after the work is done.", None, Some(crate::components::select(&c, "after/pick", "And after", &["30 min"], 0, false, crate::components::Trigger::Edges, |_: &mut ()| {}, |_: &mut (), _| {}))), on),
        ])).child(group(&c, "story/claude", Some("Claude Code"), vec![
            setting(&c, "which", "Which Claude Code", "Empty uses the first claude on PATH.", Some(("/opt/tools/bin/claude · 2.1.283", Fact::Code)), None),
            leads(&c, "profiles", "Git profiles", "Who each repo commits as."),
        ]))
    },
    code: |_| "group(&c, \"sleep\", Some(\"Sleep\"), vec![\n    setting(&c, \"awake\", \"Keep the Mac awake\", note, None, Some(switch)),\n    under(setting(&c, \"after\", \"And after\", note, None, Some(select)), awake),\n])".to_owned(),
};

pub const LOG: Story = Story {
    id: "log",
    title: "Log",
    group: "Views",
    summary: "A log read in place, held at its end while it grows.",
    usage: "For a failed check's log or a console, under what it explains. Not for output the person ran: that is a shell.",
    controls: &[Control::toggle("reading", "Reading")],
    render: |a, dark| {
        let c = Colors::new(dark);
        let lines = "running 12 tests\ntest reads_in_order ... ok\ntest resumes_after_partial_line ... FAILED\n\ntest result: FAILED. 11 passed; 1 failed";
        col().w(480.0).child(crate::views::log::log(&c, "story/log", (!a.toggle("reading")).then_some(lines), "Reading the log…", 200.0))
    },
    code: |_| "log(&c, \"check/log\", s.log.as_deref(), \"Reading the log…\", 240.0)".to_owned(),
};

pub const REPORT: Story = Story {
    id: "report",
    title: "Report",
    group: "Views",
    summary: "What went wrong, at the top of the window, with marks dropped on what was pointed at.",
    usage: "For reporting a glitch. A click on the window drops a numbered mark into the words where the caret is.",
    controls: &[],
    render: |_, dark| {
        use crate::views::report::{report, token};
        let c = Colors::new(dark);
        let words = row().gap(space::s1()).items_center().child(text("The row under it jumped").font(crate::text::body()).color(c.text)).child(token(&c, 1));
        report(&c, "story/report", words, "Click again to mark something else", "12 min recorded", |_: &mut ()| {})
    },
    code: |_| "report(&c, \"glitch\", field, hint, &recorded, |s: &mut App| s.send_report())".to_owned(),
};

pub const BAND: Story = Story {
    id: "band",
    title: "Band",
    group: "Views",
    summary: "What a mod says over the composer: one line on its top edge, or a card when opened.",
    usage: "For a mod's ask. Its moves are small buttons with their keys; more than one mod, or more than a line, opens to the card.",
    controls: &[Control::toggle("open", "Open")],
    render: |a, dark| {
        use crate::views::band::{card, fold, lip};
        let c = Colors::new(dark);
        let close = crate::components::RowTool::new("story/band/close", &crate::icons::CLOSE, "Close").build(&c);
        let moves = vec![crate::components::Button::new("story/band/collect", "Collect").kind(crate::components::Kind::Ghost).small().muted().hint("⌃1").build(&c)];
        col().w(560.0).child(if a.toggle("open") {
            card(&c, "story/band", fold(&c, "story/band/fold", true), vec![("lantern-notes".into(), vec![text("3 changes since the last notes.").font(crate::text::body()).color(c.text)])])
        } else {
            lip(&c, "story/band", "lantern-notes · 3 changes since the last notes", 0, moves, fold(&c, "story/band/open", false), close)
        })
    },
    code: |_| "lip(&c, \"band\", &words, more, moves, fold(&c, \"band/open\", false), close)".to_owned(),
};

pub const LIGHTBOX: Story = Story {
    id: "lightbox",
    title: "Lightbox",
    group: "Views",
    summary: "A picture over the window: where it is among the others, its zoom, its moves.",
    usage: "For a picture the session showed or was sent. ← and → step through, + − and 0 zoom, Esc closes.",
    controls: &[Control::toggle("zoomed", "Zoomed")],
    render: |a, dark| {
        use crate::views::lightbox::Lightbox;
        let c = Colors::new(dark);
        let pic = rune::el().w(320.0).h(200.0).fill(c.surface);
        let thumb = || rune::el().w(64.0).h(40.0).fill(c.surface);
        col().w(720.0).h(420.0).child(
            Lightbox::new("story/lightbox", "settings-tabs.png", pic).facts("1280 × 800").at(1, 3).zoom(a.toggle("zoomed").then_some(200)).thumb(thumb(), false).thumb(thumb(), true).thumb(thumb(), false).build(|_: &mut (), _| {}),
        )
    },
    code: |_| "Lightbox::new(\"lightbox\", &name, well)\n    .facts(facts)\n    .at(i, n)\n    .zoom(s.zoom)\n    .build(|s: &mut App, ask| s.lightbox(ask))".to_owned(),
};
