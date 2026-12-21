//! A conversation with an agent: what you said in a quiet bubble at the right, the replies as
//! prose across the width (Markdown, so code, lists and links read as they would in a doc), and
//! the tools the agent used as hairline rows between them. Any message can have a row above and a
//! row below of words and actions, whatever the app needs them to say (who sent it, that it's
//! queued, when it was read; copy it, link to it), and can be dimmed. What the person wrote can
//! also carry its actions in a small float over its bubble's top corner. A reply's row below that
//! holds only actions is a float too, over the reply's bottom edge, so it takes no room at rest.

use std::ops::Range;
use std::rc::Rc;

use rune::{Align, Cursor, El, Icon, InlineIcon, Link, Pixels, Span, SurfaceFit, Tx, col, el, rich, row, text};
use rune_kit::{Case, Markdown, MarkdownStyle};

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
    /// A round of questions the person answered: theirs, so drawn as what they wrote.
    Answered(Vec<Said>),
}

/// One question of an answered round and what was said to it: `answer` is None for one left
/// unanswered, and `by` names who answered when it wasn't the person.
#[derive(Clone, Debug)]
pub struct Said {
    pub asked: String,
    pub answer: Option<String>,
    pub by: Option<String>,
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
    /// `key` names its button, so a menu it opens can anchor to it.
    Action { id: &'static str, icon: &'static Icon, label: String, shown: bool, key: Option<String> },
}

impl Item {
    pub fn text(s: impl Into<String>) -> Item {
        Item::Text { text: s.into(), icon: None, emphasis: Emphasis::Normal }
    }

    pub fn action(id: &'static str, icon: &'static Icon, label: impl Into<String>) -> Item {
        Item::Action { id, icon, label: label.into(), shown: false, key: None }
    }

    /// The action's button keyed `k`, for a menu it opens to anchor to.
    pub fn key(mut self, k: impl Into<String>) -> Item {
        if let Item::Action { key, .. } = &mut self {
            *key = Some(k.into());
        }
        self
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
    /// On what the person wrote: actions in a small float over the bubble's top corner, shown
    /// while the pointer is on the message (or one has focus), as a reply's row below of only
    /// actions floats over its bottom edge.
    pub corner: Vec<Item>,
    /// Drawn faded, its rows kept clear.
    pub dimmed: bool,
    /// Pictures sent with it, drawn over the bubble.
    pub pictures: Vec<Pixels>,
    /// On a tool: what the person answered when it asked first, at the end of its row.
    pub mark: Option<String>,
    /// What a search is looking for: its matches in the words drawn on the `found` ground.
    pub found: Option<String>,
    /// In what the person wrote: byte ranges drawn as links, each with the id [`Links`] hears
    /// when it is pressed.
    pub links: Vec<(Range<usize>, String)>,
    /// On what the person wrote: another of theirs follows right under it, so its bubble keeps
    /// all four corners round and only the last of the stack points to the speaker.
    pub followed: bool,
}

impl Turn {
    fn of(kind: Kind) -> Turn {
        Turn { kind, above: Vec::new(), below: Vec::new(), corner: Vec::new(), dimmed: false, pictures: Vec::new(), mark: None, found: None, links: Vec::new(), followed: false }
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

    pub fn answered(said: Vec<Said>) -> Turn {
        Turn::of(Kind::Answered(said))
    }

    /// What the person answered a tool that asked first ("Yes, this once", "No: not yet").
    pub fn mark(mut self, words: impl Into<String>) -> Turn {
        self.mark = Some(words.into());
        self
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

    /// Add to the float over the bubble's top corner (what the person wrote only).
    pub fn corner(mut self, item: Item) -> Turn {
        self.corner.push(item);
        self
    }

    /// Pictures sent with the message, drawn over its bubble.
    pub fn pictures(mut self, p: Vec<Pixels>) -> Turn {
        self.pictures = p;
        self
    }

    /// Another of the person's messages follows right under this one: its bubble's corner by
    /// the edge stays round, leaving the squared one to the last of the stack.
    pub fn followed(mut self, on: bool) -> Turn {
        self.followed = on;
        self
    }

    /// Fade the message (not its rows).
    pub fn dimmed(mut self, on: bool) -> Turn {
        self.dimmed = on;
        self
    }

    /// Marks what a search is looking for wherever it is in the words, until it is let go.
    /// Byte ranges of what the person wrote drawn as links, each pressed as its id.
    pub fn links(mut self, links: Vec<(Range<usize>, String)>) -> Turn {
        self.links = links;
        self
    }

    pub fn found(mut self, query: impl Into<String>) -> Turn {
        let q = query.into();
        self.found = (!q.trim().is_empty()).then_some(q);
        self
    }
}

/// Called with the turn's index and the action's id when an action in a row is pressed.
type OnAction<S> = Rc<dyn Fn(&mut S, usize, &'static str, &mut Tx)>;

/// How wide a bubble grows before its text wraps.
const BUBBLE_MAX: f32 = 520.0;

/// How an app links the words of a conversation: `dress` adds its own links to each reply (text
/// links, glyphs, its own presses, over [`opens_links`]), `press` hears a link pressed in what
/// the person wrote ([`Turn::links`]), and [`Links::glyph`] leads one of those with a glyph, as
/// `dress` can a reply's.
pub struct Links<S> {
    dress: Rc<dyn Fn(Markdown) -> Markdown>,
    press: Rc<dyn Fn(&mut S, &str, &mut Tx)>,
    glyph: Option<Rc<dyn Fn(&str) -> Option<InlineIcon>>>,
}

impl<S: 'static> Links<S> {
    pub fn new(dress: impl Fn(Markdown) -> Markdown + 'static, press: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Links<S> {
        Links { dress: Rc::new(dress), press: Rc::new(press), glyph: None }
    }

    /// The glyph that leads a link in what the person wrote, by its id: a pull request's state,
    /// say. None draws the link alone.
    pub fn glyph(mut self, glyph: impl Fn(&str) -> Option<InlineIcon> + 'static) -> Links<S> {
        self.glyph = Some(Rc::new(glyph));
        self
    }
}

impl<S> Clone for Links<S> {
    fn clone(&self) -> Self {
        Links { dress: self.dress.clone(), press: self.press.clone(), glyph: self.glyph.clone() }
    }
}

/// The whole conversation, top to bottom. Tools used one after another share one block (and
/// the first one's row above and the last one's row below). `on_action` hears the rows' actions.
pub fn chat<S: 'static>(c: &Colors, key: &str, turns: &[Turn], on_action: impl Fn(&mut S, usize, &'static str, &mut Tx) + 'static) -> El {
    chat_linked(c, key, turns, None, on_action)
}

/// [`chat`] with the app's [`Links`] in the replies and the bubbles.
pub fn chat_linked<S: 'static>(c: &Colors, key: &str, turns: &[Turn], links: Option<&Links<S>>, on_action: impl Fn(&mut S, usize, &'static str, &mut Tx) + 'static) -> El {
    let on_action: OnAction<S> = Rc::new(on_action);
    let mut out = col().key(key.to_owned()).w_full().gap(space::s4());
    let mut i = 0;
    while i < turns.len() {
        let key = format!("t{i}");
        let (body, end) = match &turns[i].kind {
            Kind::User(s) => match &turns[i].found {
                Some(q) if turns[i].pictures.is_empty() => (bubble(c, found_text(c, s, q), turns[i].followed), i),
                _ => (sent_with(c, s, &turns[i].links, links, &turns[i].pictures, turns[i].followed, i, &on_action), i),
            },
            Kind::Reply(md) => match &turns[i].found {
                Some(q) => (reply_found::<S>(c, md, q), i),
                None => (dressed(c, md, links), i),
            },
            Kind::Answered(said) => (answered_bubble(c, said, turns[i].followed), i),
            Kind::Tool { .. } => {
                let mut tools = Vec::new();
                while let Some(t) = turns.get(i + tools.len()) {
                    let Kind::Tool { name, detail } = &t.kind else { break };
                    tools.push((name.as_str(), detail.as_str(), t.mark.as_deref()));
                }
                (tool_block(c, &tools), i + tools.len() - 1)
            }
        };
        let mine = matches!(turns[i].kind, Kind::User(_) | Kind::Answered(_));
        let mut turn = col().key(key).w_full().gap(space::s0_5()).hover_group();
        if !turns[i].above.is_empty() {
            turn = turn.child(items(c, "above", &turns[i].above, mine, i, &on_action));
        }
        let body = if turns[i].dimmed { body.opacity(0.5) } else { body };
        // A reply's row below that holds only its actions takes no room: they float over the
        // reply's bottom edge while the pointer is on it, as the person's do over their bubble's top.
        let below = &turns[end].below;
        let floats = !mine && !below.is_empty() && below.iter().all(|i| matches!(i, Item::Action { .. }));
        let body = if mine && !turns[i].corner.is_empty() {
            col().w_full().child(body).child(corner(c, &turns[i].corner, i, &on_action, Edge::Top))
        } else if floats {
            col().w_full().child(body).child(corner(c, below, end, &on_action, Edge::Bottom))
        } else {
            body
        };
        turn = turn.child(body.key("body"));
        if !below.is_empty() && !floats {
            turn = turn.child(items(c, "below", &turns[end].below, mine, end, &on_action));
        }
        out = out.child(turn);
        i = end + 1;
    }
    out
}

/// How big a sent picture is drawn: a square, cropped to fill it.
const PICTURE: f32 = 112.0;

/// The action a press on a sent picture is heard as, by its place: `picture/0` the first. As
/// many as a message can carry.
pub const PICTURES: [&str; 8] = ["picture/0", "picture/1", "picture/2", "picture/3", "picture/4", "picture/5", "picture/6", "picture/7"];

/// What the person wrote with its pictures, each a press `on_action` hears as [`PICTURES`].
fn sent_with<S: 'static>(c: &Colors, s: &str, ranges: &[(Range<usize>, String)], links: Option<&Links<S>>, pictures: &[Pixels], followed: bool, turn: usize, on_action: &OnAction<S>) -> El {
    let shots = pictures.iter().enumerate().map(|(i, p)| {
        let shot = shot(c, i, p);
        match PICTURES.get(i) {
            Some(&id) => {
                let cb = on_action.clone();
                shot.role("button").label("Open the picture").cursor(Cursor::ZoomIn).on_press_tx(move |st: &mut S, tx: &mut Tx| cb(st, turn, id, tx))
            }
            None => shot,
        }
    });
    let words = match links.filter(|_| !ranges.is_empty()) {
        Some(l) => bubble(c, linked(c, s, ranges, l), followed),
        None => words(c, s, followed),
    };
    over(words, !s.trim().is_empty(), shots.collect())
}

/// Longer than this to one side, a picture's middle is rarely what it shows (a strip of a
/// screen, a scrolled page), so its square keeps its start instead: its top, or its left.
const LONG: f32 = 2.0;

fn shot(c: &Colors, i: usize, p: &Pixels) -> El {
    let (w, h) = p.size();
    let (w, h) = (w.max(1) as f32, h.max(1) as f32);
    let shot = el().key(format!("p{i}")).size(PICTURE, PICTURE).radius(radius::lg()).clip_rounded(radius::lg()).border(1.0, c.border).pixels_fit(p, SurfaceFit::Fill);
    if w.max(h) / w.min(h) >= LONG { shot.surface_anchor(Align::Start, Align::Start) } else { shot }
}

/// What the person wrote, with the pictures they sent over it at the right, side by side; with
/// no words, the pictures alone.
pub fn user_with(c: &Colors, s: &str, pictures: &[Pixels]) -> El {
    if pictures.is_empty() {
        return user(c, s);
    }
    over(user(c, s), !s.trim().is_empty(), pictures.iter().enumerate().map(|(i, p)| shot(c, i, p)).collect())
}

/// The bubble with the pictures over it at the right; with no words, the pictures alone.
fn over(words: El, said: bool, shots: Vec<El>) -> El {
    if shots.is_empty() {
        return words;
    }
    let shots = row().key("pictures").gap(space::s1()).justify_end().children(shots);
    let mut out = col().w_full().items_end().gap(space::s1()).child(row().w_full().justify_end().child(shots));
    if said {
        out = out.child(words);
    }
    out
}

/// What the person wrote: a bubble at the right, one step above the page, its corner by the
/// edge squared off toward the speaker. A word too long for a line (a link, a path, a hash)
/// breaks inside itself rather than run past the bubble's edge, as the web's
/// `overflow-wrap: anywhere`; so does every word the conversation draws.
pub fn user(c: &Colors, s: &str) -> El {
    words(c, s, false)
}

/// [`user`], its corner by the edge kept round when another message follows it.
fn words(c: &Colors, s: &str, followed: bool) -> El {
    bubble(c, text(s.to_owned()).font(ty::body()).color(c.text).selectable(true).wrap_anywhere(), followed)
}

/// What the person wrote with `ranges` drawn as links in the replies' link colour, each pressed
/// as its id and led by its glyph when [`Links::glyph`] has one.
fn linked<S: 'static>(c: &Colors, s: &str, ranges: &[(Range<usize>, String)], links: &Links<S>) -> El {
    let ok = |r: &Range<usize>| r.start < r.end && s.get(r.clone()).is_some();
    let spans: Vec<Span> = ranges.iter().filter(|(r, _)| ok(r)).map(|(r, _)| Span { color: Some(c.caret), underline: Some(c.caret.alpha(0.4)), ..Span::new(r.start, r.end) }).collect();
    let mut t = text(s.to_owned()).font(ty::body()).color(c.text).selectable(true).wrap_anywhere().spans(spans);
    for (r, id) in ranges.iter().filter(|(r, _)| ok(r)) {
        t = t.link(Link::new(r.clone(), id.clone()));
        if let Some(icon) = links.glyph.as_ref().and_then(|g| g(id)) {
            t = t.inline_icon(r.start, icon);
        }
    }
    let press = links.press.clone();
    t.on_link(move |st: &mut S, id: &str, tx: &mut Tx| press(st, id, tx))
}

/// The person's bubble around `inside`: its corner by the edge squared off toward the speaker,
/// unless another of their messages follows it.
fn bubble(c: &Colors, inside: El, followed: bool) -> El {
    let r = radius::lg();
    let tail = if followed { r } else { radius::sm() / 2.0 };
    let bubble = col().key("bubble").max_w(BUBBLE_MAX).min_w(0.0).shrink().px(space::s3()).py(space::s2()).fill(c.surface).border(1.0, c.border).corners([r, r, tail, r]).child(inside);
    row().w_full().justify_end().child(bubble)
}

/// A round the person answered, in their bubble: each question small and faint over what was
/// said to it, "not answered" for one left, and who answered when it wasn't the person.
pub fn answered(c: &Colors, said: &[Said]) -> El {
    answered_bubble(c, said, false)
}

fn answered_bubble(c: &Colors, said: &[Said], followed: bool) -> El {
    let pairs = said.iter().enumerate().map(|(i, s)| {
        let mut answer = row().key("answer").w_full().gap(space::s2()).items_center().flex_wrap();
        answer = match &s.answer {
            Some(a) => answer.child(text(a.clone()).font(ty::body()).color(c.text).selectable(true).wrap_anywhere().shrink()),
            None => answer.child(text("not answered").font(ty::body()).color(c.text_faint)),
        };
        if let Some(by) = &s.by {
            answer = answer.child(text(by.clone()).font(ty::small()).color(c.text_faint).single_line());
        }
        col().key(format!("q{i}")).w_full().gap(space::s0_5()).child(text(s.asked.clone()).font(ty::small()).color(c.text_muted).wrap_anywhere().key("asked")).child(answer)
    });
    bubble(c, col().w_full().gap(space::s3()).children(pairs), followed)
}

/// What the agent wrote back: Markdown across the width, in the body face. A link opens in the
/// browser.
pub fn reply<S: 'static>(c: &Colors, md: &str) -> El {
    col().w_full().child(opens_links::<S>(Markdown::new(md.to_owned())).selectable(true).wrap_anywhere(true).render(&style(c)))
}

/// A reply dressed with the app's links, or [`reply`] without them.
fn dressed<S: 'static>(c: &Colors, md: &str, links: Option<&Links<S>>) -> El {
    let Some(l) = links else { return reply::<S>(c, md) };
    col().w_full().child((l.dress)(opens_links::<S>(Markdown::new(md.to_owned()))).selectable(true).wrap_anywhere(true).render(&style(c)))
}

/// Markdown as a reply draws it, with links styled but not pressable: for a view that has no
/// app state to hand a press to.
pub(crate) fn prose(c: &Colors, md: &str) -> El {
    col().w_full().child(Markdown::new(md.to_owned()).selectable(true).wrap_anywhere(true).render(&style(c)))
}

/// Markdown whose links open in the browser when pressed.
pub fn opens_links<S: 'static>(md: Markdown) -> Markdown {
    md.on_link_tx(|_: &mut S, url: &str, tx: &mut Tx| {
        let _ = tx.open_url(url);
    })
}

/// A reply with what a search looks for marked on the `found` ground.
pub fn reply_found<S: 'static>(c: &Colors, md: &str, query: &str) -> El {
    let marks = rune_kit::markdown::find(md, query, Case::Insensitive);
    let style = style(c).highlight_bg(c.found).highlight_fg(Some(c.text));
    col().w_full().child(opens_links::<S>(Markdown::new(md.to_owned())).highlights(marks).selectable(true).wrap_anywhere(true).render(&style))
}

/// Plain words with every match of `query` on the `found` ground, ignoring case.
pub fn found_text(c: &Colors, words: &str, query: &str) -> El {
    let (lower, q) = (words.to_lowercase(), query.trim().to_lowercase());
    let mut spans = Vec::new();
    // Lowercasing can change a text's length; then nothing is marked rather than the wrong bytes.
    if !q.is_empty() && lower.len() == words.len() {
        let mut from = 0;
        while let Some(at) = lower[from..].find(&q) {
            let start = from + at;
            spans.push(Span::new(start, start + q.len()).bg(c.found, radius::sm() / 2.0));
            from = start + q.len();
        }
    }
    rich(words.to_owned(), spans).font(ty::body()).color(c.text).selectable(true).wrap_anywhere()
}

/// Tools the agent used, one row each, with hairlines above, between and below.
pub fn tool_block(c: &Colors, tools: &[(&str, &str, Option<&str>)]) -> El {
    let rows = tools.iter().enumerate().map(|(i, (name, detail, mark))| {
        let row = tool(c, &i.to_string(), name, detail);
        let row = match mark {
            Some(m) => row.child(answer_mark(c, m)),
            None => row,
        };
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
        .child(text(detail.to_owned()).font(ty::mono()).color(c.text_muted).truncate().grow(1.0).min_w(0.0).key("detail"))
}

/// How wide a tool row's answer grows before it is cut short.
const MARK_MAX: f32 = 320.0;

/// What the person answered a tool that asked first, at the end of its row: the person's mark,
/// then their words. A no is their answer, not a failure, so it is drawn as a yes is.
fn answer_mark(c: &Colors, words: &str) -> El {
    row().key("answer").gap(space::s1()).items_center().max_w(MARK_MAX).min_w(0.0).child(icons::balanced(&icons::USER, icons::SIZE, c.text_faint)).child(text(words.to_owned()).font(ty::small()).color(c.text_muted).truncate().min_w(0.0))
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
            Item::Action { shown, .. } => {
                let b = action(c, i, item, turn, on_action);
                actions = actions.child(if *shown { b } else { b.group_opacity(0.0, 1.0) });
            }
        }
    }
    let r = row().key(key.to_owned()).w_full().h(22.0).gap(space::s2()).items_center();
    // With no words, the first glyph stands on the message's edge: the button's inset hangs
    // outside it rather than pushing the glyph in.
    let inset = (22.0 - 14.0) / 2.0;
    match (mine, any_words) {
        (true, true) => r.justify_end().child(actions).child(words),
        (true, false) => r.justify_end().child(actions.mr(-inset)),
        (false, true) => r.child(words).child(actions),
        (false, false) => r.child(actions.ml(-inset)),
    }
}

/// An action's small icon button.
fn action<S: 'static>(c: &Colors, i: usize, item: &Item, turn: usize, on_action: &OnAction<S>) -> El {
    let Item::Action { id, icon, label, key, .. } = item else { return el() };
    let (id, cb) = (*id, on_action.clone());
    row()
        .key(key.clone().unwrap_or_else(|| format!("i{i}")))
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
        .child(icons::balanced(icon, 14.0, c.text_muted))
}

/// Which edge of a message its float of actions sits over.
enum Edge {
    /// The person's bubble: over its top corner at the speaker's edge.
    Top,
    /// A reply: over its bottom edge at the start, where its row below would have been.
    Bottom,
}

/// The float over a message: its actions side by side on the page's surface, pinned over the
/// person's bubble's top corner at the speaker's edge, or a reply's bottom edge at its start. It
/// shows while the pointer is on the message, or while one of its actions is held shown (its
/// menu open).
fn corner<S: 'static>(c: &Colors, items: &[Item], turn: usize, on_action: &OnAction<S>, edge: Edge) -> El {
    let held = items.iter().any(|i| matches!(i, Item::Action { shown: true, .. }));
    let pill = row()
        .key("corner")
        .padding(space::s0_5())
        .gap(space::s0_5())
        .items_center()
        .radius(radius::md())
        .fill(c.background)
        .border(1.0, c.border)
        .children(items.iter().enumerate().map(|(i, item)| action(c, i, item, turn, on_action)));
    let pill = match edge {
        Edge::Top => pill.pin(None, Some(-space::s5()), Some(space::s2()), None),
        Edge::Bottom => pill.pin(Some(-space::s0_5()), None, None, Some(-(space::s6() + space::s0_5()))),
    };
    if held { pill } else { pill.group_opacity(0.0, 1.0) }
}

/// How prose marks its words, here and in a draft the composer inks (`draft`): strong and heading
/// weights, and inline code's size against the body's and the ground it pads out.
pub(crate) const STRONG: f32 = 670.0;
pub(crate) const HEADING: f32 = 600.0;
pub(crate) const CODE_SCALE: f32 = 0.9;
pub(crate) const CODE_PAD: f32 = 3.5;

/// A link's underline: the caret's ink, faint.
pub(crate) fn link_underline(c: &Colors) -> rune::Color {
    c.caret.alpha(0.4)
}

/// Replies in the Studio's body face and colours.
fn style(c: &Colors) -> MarkdownStyle {
    MarkdownStyle::from_kit(&kit(c))
        .body_font(ty::body())
        .strong_weight(STRONG)
        .inline_code_font(CODE_SCALE, 400.0)
        .inline_code_pad(CODE_PAD)
        .link_underline(link_underline(c))
        .text(c.text)
        .muted(c.text_muted)
        .strong_color(c.text)
        .inline_code_bg(c.surface)
        .code_block(c.surface, c.border)
        .code_block_font(ty::mono())
        .code_block_radius(radius::md())
        .rule(c.border)
        .copy_code_on_double_click(true)
}

#[cfg(test)]
mod tests {
    use rune::{Env, Runtime};

    use crate::color::Colors;

    #[test]
    fn a_word_too_long_for_the_bubble_breaks_inside_it() {
        let word = format!("https://share.example.test/s?k={}", "aGVsbG8ud29ybGQuZXhhbXBsZQ".repeat(8));
        let mut rt = Runtime::new(word.clone(), |w: &String, _| super::user(&Colors::new(true), w), (900.0, 600.0), Env::new(true, 1.0));
        rt.frame(0.0);
        let els = rt.elements();
        let bubble = els.iter().find(|e| e.key.as_deref() == Some("bubble")).expect("the bubble");
        let words = els.iter().find(|e| e.text.as_deref() == Some(word.as_str())).expect("its words");
        assert!(bubble.rect[2] <= super::BUBBLE_MAX, "the bubble keeps to its width: {:?}", bubble.rect);
        // One line, had it run past the edge; broken inside the word, several.
        assert!(words.rect[3] > 3.0 * crate::text::body().line_height, "the word wraps: {:?}", words.rect);
    }

    #[test]
    fn a_link_in_a_bubble_is_led_by_its_glyph() {
        fn view(glyph: &bool, _: &mut rune::Cx<bool>) -> rune::El {
            let c = Colors::new(true);
            let links = super::Links::new(|md| md, |_: &mut bool, _: &str, _: &mut rune::Tx| {});
            let links = if *glyph { links.glyph(|id| (id == "pr").then(|| rune::InlineIcon::glyph(&crate::icons::MERGE).size(13.0).gap(3.0))) } else { links };
            super::bubble(&c, super::linked(&c, "see acme/widgets#12", &[(4..19, "pr".to_owned())], &links), false)
        }
        let bubble = |glyph: bool| {
            let mut rt = Runtime::new(glyph, view, (900.0, 600.0), Env::new(true, 1.0));
            rt.frame(0.0);
            rt.elements().iter().find(|e| e.key.as_deref() == Some("bubble")).expect("the bubble").rect[2]
        };
        let (plain, led) = (bubble(false), bubble(true));
        assert!((led - plain - 16.0).abs() < 0.5, "the glyph and its gap widen the bubble by 16: {plain} then {led}");
    }

    #[test]
    fn a_long_answer_wraps_inside_the_bubble() {
        let words = "its broken into three parts for one. models are not grouped by provider. just in general it takes a lot of work to switch between them".to_owned();
        let said = vec![super::Said { asked: "What's most wrong with the one you use now?".into(), answer: Some(words.clone()), by: None }];
        let mut rt = Runtime::new(said, |s: &Vec<super::Said>, _| super::answered(&Colors::new(true), s), (1400.0, 600.0), Env::new(true, 1.0));
        rt.frame(0.0);
        let els = rt.elements();
        let bubble = els.iter().find(|e| e.key.as_deref() == Some("bubble")).expect("the bubble");
        let answer = els.iter().find(|e| e.text.as_deref() == Some(words.as_str())).expect("the answer");
        assert!(answer.rect[0] + answer.rect[2] <= bubble.rect[0] + bubble.rect[2], "the answer keeps inside the bubble: {:?} in {:?}", answer.rect, bubble.rect);
        assert!(answer.rect[3] > 1.5 * crate::text::body().line_height, "the answer wraps: {:?}", answer.rect);
    }
}
