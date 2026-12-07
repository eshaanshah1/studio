//! A conversation with an agent: what you said in a quiet bubble at the right, the replies as
//! prose across the width (Markdown, so code, lists and links read as they would in a doc), and
//! the tools the agent used as hairline rows between them. Any message can have a row above and a
//! row below of words and actions, whatever the app needs them to say (who sent it, that it's
//! queued, when it was read; copy it, link to it), and can be dimmed.

use std::rc::Rc;

use rune::{Cursor, El, Icon, Pixels, SurfaceFit, Tx, col, el, row, text};
use rune_kit::{Markdown, MarkdownStyle};

use crate::color::Colors;
use crate::kit::kit;
use crate::{icons, radius, space, text as ty};

/// What a message is.
#[derive(Clone, Debug)]
pub enum Kind {
    /// What the person wrote.
    User(String),
    /// What the agent wrote back, in Markdown.
    Reply(String),
    /// A tool the agent used, and what it acted on (a path, a command).
    Tool { name: String, detail: String },
}

/// How much a word in a message's rows stands out: emphasis, not meaning, so the app decides
/// what a sender, a status or a time is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Emphasis {
    /// The strong face in the text colour.
    Strong,
    /// Muted.
    #[default]
    Normal,
    /// Faint.
    Quiet,
}

/// One thing in the row above or below a message.
#[derive(Clone, Debug)]
pub enum Item {
    /// Words, always shown, with an icon before them if it helps.
    Text { text: String, icon: Option<&'static Icon>, emphasis: Emphasis },
    /// Something to do, shown while the pointer is on the message (or always, when `shown`):
    /// `id` comes back to the app's handler, `label` names it for assistive tech and its hover
    /// help.
    Action { id: &'static str, icon: &'static Icon, label: String, shown: bool },
}

impl Item {
    pub fn text(s: impl Into<String>) -> Item {
        Item::Text { text: s.into(), icon: None, emphasis: Emphasis::Normal }
    }

    pub fn action(id: &'static str, icon: &'static Icon, label: impl Into<String>) -> Item {
        Item::Action { id, icon, label: label.into(), shown: false }
    }

    /// An icon before the words (an action has its own).
    pub fn icon(mut self, i: &'static Icon) -> Item {
        if let Item::Text { icon, .. } = &mut self {
            *icon = Some(i);
        }
        self
    }

    pub fn emphasis(mut self, e: Emphasis) -> Item {
        if let Item::Text { emphasis, .. } = &mut self {
            *emphasis = e;
        }
        self
    }

    /// An action shown whether or not the pointer is on the message: one the message is
    /// waiting on.
    pub fn shown(mut self) -> Item {
        if let Item::Action { shown, .. } = &mut self {
            *shown = true;
        }
        self
    }

    pub fn strong(self) -> Item {
        self.emphasis(Emphasis::Strong)
    }

    pub fn quiet(self) -> Item {
        self.emphasis(Emphasis::Quiet)
    }
}

/// One step of a conversation, with the rows above and below it.
#[derive(Clone, Debug)]
pub struct Turn {
    pub kind: Kind,
    pub above: Vec<Item>,
    pub below: Vec<Item>,
    /// Drawn faded, its rows kept clear.
    pub dimmed: bool,
    /// Pictures sent with it, drawn over the bubble.
    pub pictures: Vec<Pixels>,
}

impl Turn {
    fn of(kind: Kind) -> Turn {
        Turn { kind, above: Vec::new(), below: Vec::new(), dimmed: false, pictures: Vec::new() }
    }

    pub fn user(s: impl Into<String>) -> Turn {
        Turn::of(Kind::User(s.into()))
    }

    pub fn reply(md: impl Into<String>) -> Turn {
        Turn::of(Kind::Reply(md.into()))
    }

    pub fn tool(name: impl Into<String>, detail: impl Into<String>) -> Turn {
        Turn::of(Kind::Tool { name: name.into(), detail: detail.into() })
    }

    /// Add to the row above the message.
    pub fn above(mut self, item: Item) -> Turn {
        self.above.push(item);
        self
    }

    /// Add to the row below the message.
    pub fn below(mut self, item: Item) -> Turn {
        self.below.push(item);
        self
    }

    /// Pictures sent with the message, drawn over its bubble.
    pub fn pictures(mut self, p: Vec<Pixels>) -> Turn {
        self.pictures = p;
        self
    }

    /// Fade the message (not its rows).
    pub fn dimmed(mut self, on: bool) -> Turn {
        self.dimmed = on;
        self
    }
}

/// Called with the turn's index and the action's id when an action in a row is pressed.
type OnAction<S> = Rc<dyn Fn(&mut S, usize, &'static str, &mut Tx)>;

/// How wide a bubble grows before its text wraps.
const BUBBLE_MAX: f32 = 520.0;

/// The whole conversation, top to bottom. Tools used one after another share one block (and
/// the first one's row above and the last one's row below). `on_action` hears the rows' actions.
pub fn chat<S: 'static>(c: &Colors, key: &str, turns: &[Turn], on_action: impl Fn(&mut S, usize, &'static str, &mut Tx) + 'static) -> El {
    let on_action: OnAction<S> = Rc::new(on_action);
    let mut out = col().key(key.to_owned()).w_full().gap(space::s4());
    let mut i = 0;
    while i < turns.len() {
        let key = format!("t{i}");
        let (body, end) = match &turns[i].kind {
            Kind::User(s) => (user_with(c, s, &turns[i].pictures), i),
            Kind::Reply(md) => (reply(c, md), i),
            Kind::Tool { .. } => {
                let mut tools = Vec::new();
                while let Some(Kind::Tool { name, detail }) = turns.get(i + tools.len()).map(|t| &t.kind) {
                    tools.push((name.as_str(), detail.as_str()));
                }
                (tool_block(c, &tools), i + tools.len() - 1)
            }
        };
        let mine = matches!(turns[i].kind, Kind::User(_));
        let mut turn = col().key(key).w_full().gap(space::s0_5()).hover_group();
        if !turns[i].above.is_empty() {
            turn = turn.child(items(c, "above", &turns[i].above, mine, i, &on_action));
        }
        let body = if turns[i].dimmed { body.opacity(0.5) } else { body };
        turn = turn.child(body.key("body"));
        if !turns[end].below.is_empty() {
            turn = turn.child(items(c, "below", &turns[end].below, mine, end, &on_action));
        }
        out = out.child(turn);
        i = end + 1;
    }
    out
}

/// How big a sent picture is drawn: a square, cropped to fill it.
const PICTURE: f32 = 112.0;

/// What the person wrote, with the pictures they sent over it at the right, side by side; with
/// no words, the pictures alone.
pub fn user_with(c: &Colors, s: &str, pictures: &[Pixels]) -> El {
    if pictures.is_empty() {
        return user(c, s);
    }
    let shots = row().key("pictures").gap(space::s1()).justify_end().children(pictures.iter().enumerate().map(|(i, p)| {
        el().key(format!("p{i}")).size(PICTURE, PICTURE).radius(radius::lg()).clip_rounded(radius::lg()).border(1.0, c.border).pixels_fit(p, SurfaceFit::Fill)
    }));
    let mut out = col().w_full().items_end().gap(space::s1()).child(row().w_full().justify_end().child(shots));
    if !s.trim().is_empty() {
        out = out.child(user(c, s));
    }
    out
}

/// What the person wrote: a bubble at the right, one step above the page, its corner by the
/// edge squared off toward the speaker.
pub fn user(c: &Colors, s: &str) -> El {
    let r = radius::lg();
    let bubble = col()
        .key("bubble")
        .max_w(BUBBLE_MAX)
        .min_w(0.0)
        .px(space::s3())
        .py(space::s2())
        .fill(c.surface)
        .border(1.0, c.border)
        .corners([r, r, radius::sm() / 2.0, r])
        .child(text(s.to_owned()).font(ty::body()).color(c.text).selectable(true).wrap());
    row().w_full().justify_end().child(bubble)
}

/// What the agent wrote back: Markdown across the width, in the body face.
pub fn reply(c: &Colors, md: &str) -> El {
    col().w_full().child(Markdown::new(md.to_owned()).selectable(true).render(&style(c)))
}

/// Tools the agent used, one row each, with hairlines above, between and below.
pub fn tool_block(c: &Colors, tools: &[(&str, &str)]) -> El {
    let rows = tools.iter().enumerate().map(|(i, (name, detail))| {
        let row = tool(c, &i.to_string(), name, detail);
        if i > 0 { row.border_sides([1.0, 0.0, 0.0, 0.0], c.border) } else { row }
    });
    col().w_full().border_sides([1.0, 0.0, 1.0, 0.0], c.border).children(rows)
}

/// One tool the agent used: its name, then what it acted on.
pub fn tool(c: &Colors, key: &str, name: &str, detail: &str) -> El {
    row()
        .key(key.to_owned())
        .w_full()
        .gap(space::s2())
        .py(space::s1_5())
        .items_center()
        .child(text("↳").font(ty::small()).color(c.text_faint).key("mark"))
        .child(text(name.to_owned()).font(ty::small_strong()).color(c.text).key("name"))
        .child(text(detail.to_owned()).font(ty::mono()).color(c.text_muted).single_line().key("detail"))
}

/// A row above or below a message, on the speaker's side: its words with a dot between them,
/// held to the message's outer edge, and its actions as small icon buttons on the inner side
/// that show while the pointer is on the message (or one has focus).
fn items<S: 'static>(c: &Colors, key: &str, items: &[Item], mine: bool, turn: usize, on_action: &OnAction<S>) -> El {
    let mut words = row().key("words").gap(space::s1_5()).items_center();
    let mut actions = row().key("actions").gap(space::s0_5()).items_center();
    let mut any_words = false;
    for (i, item) in items.iter().enumerate() {
        match item {
            Item::Text { text: s, icon, emphasis } => {
                if any_words {
                    words = words.child(text("·").font(ty::small()).color(c.text_faint).key(format!("d{i}")));
                }
                any_words = true;
                let (font, color) = match emphasis {
                    Emphasis::Strong => (ty::small_strong(), c.text),
                    Emphasis::Normal => (ty::small(), c.text_muted),
                    Emphasis::Quiet => (ty::small(), c.text_faint),
                };
                let mut w = row().key(format!("i{i}")).gap(space::s1()).items_center();
                if let Some(icon) = icon {
                    w = w.child(icons::balanced(icon, 12.0, color));
                }
                words = words.child(w.child(text(s.clone()).font(font).color(color)));
            }
            Item::Action { id, icon, label, shown } => {
                let (id, cb) = (*id, on_action.clone());
                let b = row()
                    .key(format!("i{i}"))
                    .size(22.0, 22.0)
                    .center()
                    .radius(radius::sm())
                    .hover(c.hover)
                    .cursor(Cursor::Pointer)
                    .role("button")
                    .label(label.clone())
                    .help(label.clone())
                    .focusable(true)
                    .on_press_tx(move |s: &mut S, tx: &mut Tx| cb(s, turn, id, tx))
                    .child(icons::balanced(icon, 14.0, c.text_muted));
                actions = actions.child(if *shown { b } else { b.group_opacity(0.0, 1.0) });
            }
        }
    }
    let r = row().key(key.to_owned()).w_full().h(22.0).gap(space::s2()).items_center();
    if mine { r.justify_end().child(actions).child(words) } else { r.child(words).child(actions) }
}

/// Replies in the Studio's body face and colours.
fn style(c: &Colors) -> MarkdownStyle {
    MarkdownStyle::from_kit(&kit(c))
        .body_font(ty::body())
        .text(c.text)
        .muted(c.text_muted)
        .strong_color(c.text)
        .inline_code_bg(c.surface)
        .code_block(c.surface, c.border)
        .code_block_font(ty::mono())
        .code_block_radius(radius::md())
        .rule(c.border)
}
