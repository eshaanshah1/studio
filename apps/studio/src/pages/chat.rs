//! Chat: a conversation with an agent, with something of every kind in it.

use rune::{El, TextEdit, Tx, col};
use studio_ui::components::select::{Trigger, select};
use studio_ui::views::chat::{Item, Kind, Turn, chat};
use studio_ui::views::composer::{Composer, tool};
use studio_ui::{icons, radius, space};

use crate::chrome::C;
use crate::{Route, Studio, widgets};

fn sample() -> Vec<Turn> {
    vec![
        Turn::user("Why does the diff fold the client change? I expected to see the whole function.").below(Item::text("Read 09:41").quiet()),
        Turn::tool("Read", "src/client.rs"),
        Turn::tool("Search", "fn parse_status"),
        Turn::reply(
            "The removed block reappears unchanged in `src/http/status.rs`, so it folds as a **move**. \
             The fold links to the other end; open it there to read the lines.\n\n\
             Three things fold on their own:\n\n\
             - runs that only change whitespace or comments, proven by lexing both sides\n\
             - blocks moved between files\n\
             - runs you've marked seen\n\n\
             Raw shows every line.",
        )
        .below(Item::text("09:42").quiet()),
        Turn::user("Can moves stay folded once I've seen them, but still say where they went?").above(Item::text("Sam").strong()).below(Item::text("Edited").quiet()).below(Item::text("Read 09:44").quiet()),
        Turn::tool("Edit", "rune-kit/src/diff/state/review_ui.rs"),
        Turn::reply(
            "Done. A proof now outranks *seen*, so a seen move keeps its link:\n\n\
             ```rust\n\
             r.proof.or_else(|| self.seen.contains(&r.id).then_some(Reason::Seen))\n\
             ```\n\n\
             Back-to-back folds of one kind also share a row now.",
        )
        .below(Item::text("09:45").quiet()),
        Turn::user("Keep the fold rows the same height as two lines.").above(Item::text("Steer")),
        Turn::user("Then look at the light theme's link colour.").above(Item::text("Sam").strong()).above(Item::text("Queued").icon(&icons::TIME)).dimmed(true),
        Turn::reply("Checking the fold row height against the line height…").above(Item::text("Pending")).dimmed(true),
    ]
}

/// The composer under the sample: what's typed, what's been sent, and whether the agent is on it.
#[derive(Default)]
pub struct Draft {
    pub edit: TextEdit,
    pub sent: Vec<String>,
    pub busy: bool,
    pub model: usize,
    pub mode: usize,
}

const MODELS: [&str; 3] = ["Opus 5.5", "Sonnet 5.5", "Haiku 5.5"];
const MODES: [&str; 2] = ["Plan", "Edit"];

/// The sample with each message's actions, "Copied" on the one just pressed.
fn turns(s: &Studio) -> Vec<Turn> {
    sample()
        .into_iter()
        .enumerate()
        .map(|(i, t)| {
            // Nothing to copy yet from what's dimmed: not sent or not finished.
            if matches!(t.kind, Kind::Tool { .. }) || t.dimmed {
                return t;
            }
            let done = |id: &str| s.copied.as_deref() == Some(format!("chat/{i}/{id}").as_str());
            let t = t.below(Item::action("copy", if done("copy") { &icons::CHECKMARK } else { &icons::COPY }, if done("copy") { "Copied" } else { "Copy" }));
            t.below(Item::action("link", if done("link") { &icons::CHECKMARK } else { &icons::LINK }, if done("link") { "Link copied" } else { "Copy link" }))
        })
        .chain(s.chat.sent.iter().map(|m| Turn::user(m.clone())))
        .collect()
}

fn composer(s: &Studio, c: &C) -> El {
    let d = &s.chat;
    let open = |i| s.open_choice == Some(("chat", i));
    let toggle = |i| move |s: &mut Studio| s.open_choice = if s.open_choice == Some(("chat", i)) { None } else { Some(("chat", i)) };
    Composer::new("chat/composer")
        .placeholder("Ask for a change")
        .tool(tool(c, "chat/attach", &icons::ADD, "Attach"))
        .tool(select(c, "chat/model", "Model", &MODELS, d.model, open(0), Trigger::Ghost, toggle(0), |s: &mut Studio, i| {
            s.chat.model = i;
            s.open_choice = None;
        }))
        .tool(select(c, "chat/mode", "Mode", &MODES, d.mode, open(1), Trigger::Ghost, toggle(1), |s: &mut Studio, i| {
            s.chat.mode = i;
            s.open_choice = None;
        }))
        .note(if d.busy { "Working…" } else { "⏎ send · ⇧⏎ new line" })
        .busy(d.busy)
        .build(
            c,
            &d.edit,
            |s: &mut Studio| &mut s.chat.edit,
            |s: &mut Studio, _| {
                s.chat.sent.push(s.chat.edit.text.trim().to_owned());
                s.chat.edit.clear();
                s.chat.busy = true;
            },
            |s: &mut Studio, _| s.chat.busy = false,
        )
}

fn act(s: &mut Studio, turn: usize, id: &'static str, tx: &mut Tx) {
    let text = match sample().get(turn).map(|t| t.kind.clone()) {
        Some(Kind::User(t) | Kind::Reply(t)) => t,
        _ => return,
    };
    tx.copy(if id == "link" { format!("studio://chat/sample#{turn}") } else { text });
    s.copied = Some(format!("chat/{turn}/{id}"));
}

pub fn view(s: &Studio, c: &C) -> El {
    col()
        .w_full()
        .gap(space::s8())
        .child(widgets::header(c, Route::View("chat"), "Chat", "A conversation with an agent. What you wrote sits in a quiet bubble at the right; replies read as prose across the width; the tools the agent used sit between them as hairline rows. Above and below a message, rows of whatever the app needs to say about it (who sent it, that it's queued, when it was read), dimmed while it's not final and, on hover, what you can do with it."))
        .child(
            col()
                .w_full()
                .max_w(760.0)
                .padding(space::s6())
                .radius(radius::lg())
                .fill(c.background)
                .border(1.0, c.border)
                .gap(space::s6())
                .child(chat(c, "chat/sample", &turns(s), act))
                .child(composer(s, c)),
        )
}
