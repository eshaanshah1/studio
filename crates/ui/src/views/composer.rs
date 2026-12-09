//! Where the person writes to an agent. Settled 2026-12-07 ("E", from studying Perplexity, v0,
//! Lovable, Bolt, AI Elements and t3.chat): one outline in two parts, so it's plain what is the
//! composer and what isn't. On top, the field on the surface, growing with what's written, Send
//! on its last line; below a hairline, a strip on the page's colour holding whatever tools the
//! app gives it (attach, a model, a mode) and a note at the far end. Given neither, there is no
//! strip: the field is the whole composer. Something the person has to answer before going on (a
//! question, a call waiting for a yes) docks on top, inside the outline, with one rule under it:
//! the field beneath is where they answer it in their own words.

use std::rc::Rc;

use rune::{Cursor, El, LoopSpec, TextEdit, Tx, auto_grow, col, edit_access, el, row, text, text_input};

use crate::color::Colors;
use crate::views::draft;
use crate::{icons, radius, space, text as ty};

/// How many lines the field grows to before it scrolls.
const MAX_LINES: usize = 8;
/// The send button, and the tools in the strip.
const BUTTON: f32 = 28.0;

pub struct Composer {
    key: String,
    placeholder: String,
    tools: Vec<El>,
    attachments: Vec<El>,
    dock: Option<El>,
    note: Option<String>,
    busy: bool,
    ready: bool,
    field: Option<Box<dyn FnOnce(El) -> El>>,
    send: Option<Box<dyn FnOnce(El) -> El>>,
    /// The commands the field knows: every name and alias, then the skills.
    commands: Vec<String>,
    skills: Vec<String>,
}

impl Composer {
    pub fn new(key: impl Into<String>) -> Composer {
        Composer { key: key.into(), placeholder: String::new(), tools: Vec::new(), attachments: Vec::new(), dock: None, note: None, busy: false, ready: false, field: None, send: None, commands: Vec::new(), skills: Vec::new() }
    }

    /// Shown while the field is empty, and its name for assistive tech.
    pub fn placeholder(mut self, s: impl Into<String>) -> Self {
        self.placeholder = s.into();
        self
    }

    /// Something in the strip, left to right: usually a [`tool`] or a ghost select.
    pub fn tool(mut self, t: El) -> Self {
        self.tools.push(t);
        self
    }

    /// Something going with the next message (a picture, a file), in a row above the text: the
    /// composer grows to hold it.
    pub fn attachment(mut self, e: El) -> Self {
        self.attachments.push(e);
        self
    }

    /// Something docked on top, over the attachments and the field, wall to wall with a rule
    /// under it: a card the person answers before the conversation goes on.
    pub fn dock(mut self, e: El) -> Self {
        self.dock = Some(e);
        self
    }

    /// Words at the strip's far end, faint: a hint, a count, a status.
    pub fn note(mut self, s: impl Into<String>) -> Self {
        self.note = Some(s.into());
        self
    }

    /// Adds to the field before it's laid out: what a paste or a drop of something other than
    /// text does (`on_input_paste`, `on_drop_files`), say.
    pub fn field(mut self, f: impl FnOnce(El) -> El + 'static) -> Self {
        self.field = Some(Box::new(f));
        self
    }

    /// Adds to Send (keyed `send`) before it is placed: what else it does on the pointer or a
    /// secondary press (a menu of other ways to send).
    pub fn send(mut self, f: impl FnOnce(El) -> El + 'static) -> Self {
        self.send = Some(Box::new(f));
        self
    }

    /// Something besides the text is ready to send (a picture, a file), so Send works with the
    /// field empty.
    pub fn ready(mut self, on: bool) -> Self {
        self.ready = on;
        self
    }

    /// The commands the app knows, without their slash: `all` (every name and alias) count at the
    /// start of the message, `skills` anywhere in it. The field inks one once it is finished (a
    /// space after it), as it inks the draft's markdown (`draft`), and one band of light crosses
    /// the opening one the moment it becomes one, then it is still. A new word sweeps again; the
    /// same one, kept, does not.
    pub fn commands(mut self, all: impl IntoIterator<Item = String>, skills: impl IntoIterator<Item = String>) -> Self {
        self.commands = all.into_iter().collect();
        self.skills = skills.into_iter().collect();
        self
    }

    /// While the agent works, Send becomes Stop.
    pub fn busy(mut self, on: bool) -> Self {
        self.busy = on;
        self
    }

    /// `edit` is the field's text and `access` where its edits go. Return (or Send) calls
    /// `send` when there's something to send; Shift+Return breaks the line. Stop calls `stop`.
    pub fn build<S: 'static>(
        mut self,
        c: &Colors,
        edit: &TextEdit,
        access: impl for<'a> Fn(&'a mut S) -> &'a mut TextEdit + 'static,
        send: impl Fn(&mut S, &mut Tx) + 'static,
        stop: impl Fn(&mut S, &mut Tx) + 'static,
    ) -> El {
        let r = radius::lg();
        let a = |dark: f32, light: f32| if c.dark { dark } else { light };
        let access = Rc::new(access);
        let send = Rc::new(send);
        // Return and Send both send, and only when there's something to.
        let ready = self.ready;
        let go = {
            let (access, send) = (access.clone(), send.clone());
            move |s: &mut S, tx: &mut Tx| {
                if ready || !access(s).text.trim().is_empty() {
                    send(s, tx)
                }
            }
        };
        let go = Rc::new(go);
        let on_return = go.clone();
        let edits = access.clone();
        let field = text_input(edit, ty::body())
            .key("text")
            .label(self.placeholder.clone())
            .w_full()
            .color(c.text)
            .placeholder(self.placeholder.clone(), c.text_faint)
            .caret(c.caret, c.accent.alpha(0.4))
            .on_edit(edit_access(move |s: &mut S| edits(s)))
            .on_submit(move |s: &mut S, tx: &mut Tx| on_return(s, tx));
        let names = draft::Names { all: &self.commands, skills: &self.skills };
        let field = draft::ink(field, edit, names, c);
        let opening = draft::opening(&edit.text, names);
        let field = match self.field.take() {
            Some(f) => f(field),
            None => field,
        };

        let empty = !self.ready && edit.text.trim().is_empty();
        let button = row()
            .key("send")
            .size(BUTTON, BUTTON)
            .center()
            .radius(BUTTON / 2.0)
            .fill(c.text)
            .role("button")
            .focusable(true);
        let button = if self.busy {
            button
                .label("Stop")
                .help("Stop")
                .cursor(Cursor::Pointer)
                .press_brightness(0.9)
                .on_press_tx(stop)
                .child(el().size(10.0, 10.0).radius(2.0).fill(c.background))
        } else {
            let b = button.label("Send").child(icons::balanced(&icons::ARROW_UP, icons::SIZE, c.background));
            if empty {
                b.opacity(0.3).disabled(true)
            } else {
                b.help("Send").cursor(Cursor::Pointer).press_brightness(0.9).on_press_tx(move |s: &mut S, tx: &mut Tx| go(s, tx))
            }
        };

        let button = match self.send.take() {
            Some(f) => f(button),
            None => button,
        };

        // Nothing for the strip to hold, and the field is the whole composer.
        let bare = self.tools.is_empty() && self.note.is_none();
        // The field: on the surface, its text growing to MAX_LINES, Send on its last line.
        let field_row = row()
            .key("field")
            .w_full()
            .items_end()
            .gap(space::s2())
            .pl(space::s3())
            .pr(space::s1_5())
            .py(space::s1_5())
            .child(col().key("grow").grow(1.0).min_w(0.0).py(space::s1()).child(auto_grow(field, 1, MAX_LINES)).children(opening.as_deref().map(|w| shine(c, w))))
            .child(button);
        // What goes with the message sits above its words, and the surface grows to hold it.
        let mut top = col().key("top").w_full().fill(c.surface).corners(if bare { [r - 1.0; 4] } else { [r - 1.0, r - 1.0, 0.0, 0.0] });
        if let Some(d) = self.dock.take() {
            top = top.child(col().key("dock").w_full().px(space::s3()).pt(space::s3()).pb(space::s3()).border_sides([0.0, 0.0, 1.0, 0.0], c.border).child(d));
        }
        if !self.attachments.is_empty() {
            top = top.child(row().key("attachments").w_full().flex_wrap().gap(space::s2()).px(space::s3()).pt(space::s3()).children(self.attachments));
        }
        let top = top.child(field_row);

        // The strip: the page's colour below a hairline, the tools then the note.
        let mut strip = row()
            .key("strip")
            .w_full()
            .h(BUTTON + space::s2())
            .px(space::s1())
            .gap(space::s0_5())
            .items_center()
            .border_sides([1.0, 0.0, 0.0, 0.0], c.border)
            .children(self.tools);
        if let Some(n) = self.note {
            strip = strip.child(el().grow(1.0)).child(text(n).font(ty::small()).color(c.text_faint).single_line().px(space::s1_5()).key("note"));
        }

        let out = col()
            .key(self.key)
            .w_full()
            .radius(r)
            .fill(c.background)
            // The Flat field's hairline: firmer than the page's lines, so the composer's edge
            // reads at a glance.
            .border(1.0, c.text.alpha(a(0.14, 0.16)))
            // Inside the outline, so the field's fill doesn't cover it.
            .padding(1.0)
            .child(top);
        if bare { out } else { out.child(strip) }
    }
}

/// A tool in the strip: an icon, named for assistive tech and in its hover help.
/// How long the band takes to cross a command, as the web's `command-shine`.
const SHINE: f64 = 0.8;

/// One band of light across `word` at the start of the field: a window two fifths its width,
/// soft at both sides, sliding right over a copy of the word in full ink that slides left by as
/// much, which holds the copy still on the page. Transforms only, and it lays nothing out.
fn shine(c: &Colors, word: &str) -> El {
    let w = rune::text::advance(word, ty::body());
    let band = w * 0.4;
    let copy = text(word.to_owned()).font(ty::body()).color(c.text).single_line().w(w).looping(LoopSpec::slide(SHINE, [0.4, 0.0], [-1.0, 0.0])).loop_times(1);
    el().key(format!("shine/{word}"))
        .absolute(0.0, space::s1())
        .size(band, ty::body().line_px())
        .clip_fade_linear(band / 2.0, 0.0, band / 2.0, 0.0)
        .looping(LoopSpec::slide(SHINE, [-1.0, 0.0], [2.5, 0.0]))
        .loop_times(1)
        .child(copy)
}

pub fn tool(c: &Colors, key: &str, icon: &'static rune::Icon, label: &str) -> El {
    row()
        .key(key.to_owned())
        .size(BUTTON, BUTTON)
        .center()
        .radius(radius::md())
        .hover(c.hover)
        .cursor(Cursor::Pointer)
        .role("button")
        .label(label.to_owned())
        .help(label.to_owned())
        .focusable(true)
        .child(icons::balanced(icon, icons::SIZE, c.text_muted))
}
