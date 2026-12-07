//! Cue, redesigned on the library: a menu-bar calendar that shows the next meeting, joins its
//! call in one click, and puts a large reminder on screen when it starts. Every surface at its
//! real size, on demo meetings. Built only from studio-ui; what it lacks shows up here.

use rune::{Color, El, LineCap, Shape, canvas, col, el, row, text};
use studio_ui::components::{Block, BlockStyle, Button, Kind as ButtonKind, Lane, Timeline};
use rune::Icon;
use studio_ui::icons;
use studio_ui::{radius, space};

use crate::chrome::{C, ty};
use crate::{Route, Studio, widgets};

/// A demo meeting: start and end in hours, its calendar (by a hue [`hue`] maps to a category), whether it has a call.
struct Meeting {
    title: &'static str,
    start: f32,
    end: f32,
    hue: f32,
    call: bool,
}

const TODAY: &[Meeting] = &[
    Meeting { title: "Inbox and PRs", start: 9.0, end: 9.5, hue: 150.0, call: false },
    Meeting { title: "Mobile platform standup", start: 10.5, end: 10.75, hue: 250.0, call: true },
    Meeting { title: "AI Harness sync", start: 11.0, end: 11.75, hue: 320.0, call: true },
    Meeting { title: "Lunch", start: 13.0, end: 14.0, hue: 60.0, call: false },
    Meeting { title: "1:1 with Rahul", start: 14.5, end: 15.0, hue: 250.0, call: true },
    Meeting { title: "Private Cloud design review", start: 16.0, end: 16.5, hue: 250.0, call: true },
    Meeting { title: "Hiring debrief", start: 17.0, end: 17.5, hue: 250.0, call: false },
];
const TOMORROW: &[Meeting] = &[
    Meeting { title: "Mobile platform standup", start: 10.5, end: 10.75, hue: 250.0, call: true },
    Meeting { title: "Pulse dashboard demo", start: 15.0, end: 15.5, hue: 320.0, call: true },
];
/// The demo's "now": 10:18.
const NOW: f32 = 10.3;

pub fn view(s: &Studio, c: &C) -> El {
    let bar = row()
        .gap(space::s10())
        .items_start()
        .child(state(c, "Menu bar", "The next meeting, counting down as it nears.", menu_bar(c)))
        .child(state(c, "Popover", "Click the menu-bar item.", popover(c)));
    let cards = col()
        .gap(space::s4())
        .child(card(c, Phase::Soon))
        .child(card(c, Phase::Started))
        .child(card(c, Phase::Ending));
    let alert = col().gap(space::s8()).items_center().child(state(c, "Alert", "Fills the screen a minute before.", overlay(c))).child(state(c, "Minimized", "After Esc: floats in a corner until you join.", cards));
    col()
        .w_full()
        .gap(space::s8())
        .child(widgets::header(c, Route::Screen("cue"), "Cue", "A menu-bar calendar: your next meeting, its call in one click, and a reminder you can't miss."))
        .child(widgets::section(c, "Menu bar", Some("The item and the popover it opens, at their real size.")))
        .child(desk(c, "cue/bar", 600.0, bar))
        .child(widgets::section(c, "Find a time", Some("Everyone's day side by side. Pinch or ⌘-scroll to zoom, swipe or drag to scroll, or drag the window in the strip underneath.")))
        .child(desk(c, "cue/find", 260.0, find_time(s, c)))
        .child(widgets::section(c, "When a meeting starts", Some("The alert at half size; the card at its real size.")))
        .child(desk(c, "cue/alert", 980.0, alert))
}

fn desk(c: &C, key: &str, h: f32, content: El) -> El {
    col().w_full().radius(radius::xl()).clip_rounded(radius::xl()).border(1.0, c.border).child(widgets::stage(c, key, h, content))
}

fn state(c: &C, name: &str, note: &str, it: El) -> El {
    col()
        .gap(space::s3())
        .child(it)
        .child(col().gap(space::s0_5()).child(text(name.to_owned()).font(ty::small_strong()).color(c.text)).child(text(note.to_owned()).font(ty::small()).color(c.text_muted).w(200.0).wrap()))
}

fn hue(c: &C, h: f32) -> Color {
    let i = match h as i32 {
        60 => 0,   // clay: Lunch, Priya
        150 => 2,  // moss: Inbox
        250 => 3,  // teal: Work
        _ => 4,    // plum: AI Harness, Rahul
    };
    c.categories[i]
}

fn icon(i: &'static Icon, color: Color) -> El {
    icons::balanced(i, icons::SIZE, color)
}

fn clock(h: f32) -> String {
    let (hr, min) = (h.floor() as u32, ((h.fract()) * 60.0).round() as u32);
    let (h12, ap) = (if hr % 12 == 0 { 12 } else { hr % 12 }, if hr < 12 { "AM" } else { "PM" });
    format!("{h12}:{min:02} {ap}")
}

/// A floating panel: the surface every Cue window is drawn on.
fn panel(c: &C, w: f32) -> El {
    col().w(w).padding(space::s4()).gap(space::s3()).radius(radius::xl()).fill(c.surface).border(1.0, c.border).shadow(8.0, 24.0, c.shadow)
}

// The menu bar

fn menu_bar(c: &C) -> El {
    let pill = |lead: El, label: &str, live: bool| {
        let (fill, ink) = if live { (c.accent, c.on_accent) } else { (c.selected, c.text) };
        row().h(22.0).px(space::s2()).gap(space::s1_5()).center_y().radius(radius::sm()).fill(fill).child(lead).child(text(label.to_owned()).font(ty::small_strong()).color(ink))
    };
    let strip = |p: El| row().w(300.0).h(28.0).px(space::s2()).justify_end().center_y().fill(c.surface).border(1.0, c.border).radius(radius::sm()).child(p);
    col()
        .gap(space::s2())
        .child(strip(pill(icon(&icons::CALENDAR, c.text_muted), "Inbox and PRs at 9:00 AM", false)))
        .child(strip(pill(ring(c, 12.0, 1.5, 0.6, c.text), "Mobile platform… in 12m", false)))
        .child(strip(pill(ring(c, 12.0, 1.5, 0.9, c.on_accent), "Mobile platform… in 1m", true)))
        .child(strip(pill(icon(&icons::VIDEO, c.on_accent), "Join Mobile platform…", true)))
        .child(strip(pill(ring(c, 12.0, 1.5, 0.3, c.text), "Mobile platform… · 8m left", false)))
}

/// A countdown ring: `done` of the way round, from the top, clockwise.
fn ring(c: &C, size: f32, width: f32, done: f32, color: Color) -> El {
    let r = (size - width) / 2.0;
    let arc = |from: f32, to: f32| {
        let n = 64;
        (0..=n)
            .map(|i| {
                let a = (from + (to - from) * i as f32 / n as f32) * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
                [size / 2.0 + r * a.cos(), size / 2.0 + r * a.sin()]
            })
            .collect::<Vec<_>>()
    };
    let _ = c;
    canvas(Shape::new().stroke_with(arc(0.0, 1.0), true, width, LineCap::Round, color.alpha(0.25)).stroke_with(arc(0.0, done), false, width, LineCap::Round, color)).size(size, size)
}

// The popover

fn popover(c: &C) -> El {
    let next = &TODAY[1];
    let head = row()
        .w_full()
        .gap(space::s3())
        .items_start()
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(space::s0_5())
                .child(text("In 12 minutes").font(ty::small_strong()).color(c.caret))
                .child(text(next.title).font(ty::heading()).color(c.text))
                .child(row().gap(space::s3()).child(meta(c, &icons::TIME, &format!("{} – {}", clock(next.start), clock(next.end)))).child(meta(c, &icons::VIDEO, "Google Meet")))
                .child(meta(c, &icons::LOCATION, "BLR 3F Everest")),
        )
        .child(Button::new("cue/join", "Join").icon(&icons::VIDEO).kind(ButtonKind::Primary).build(c));
    panel(c, 340.0)
        .child(head)
        .child(ribbon(c, 308.0))
        .child(group(c, "Later today", &TODAY[2..]))
        .child(group(c, "Tomorrow", TOMORROW))
        .child(el().w_full().h(1.0).fill(c.border))
        .child(
            row()
                .w_full()
                .center_y()
                .child(row().gap(space::s1_5()).center_y().child(icon(&icons::ADD, c.text)).child(text("New event").font(ty::small_strong()).color(c.text)).child(text("⌘N").font(ty::small()).color(c.text_faint)))
                .child(el().grow(1.0))
                .child(row().gap(space::s3()).child(icon(&icons::CALENDAR, c.text_muted)).child(icon(&icons::SETTINGS, c.text_muted))),
        )
}

fn meta(c: &C, i: &'static Icon, label: &str) -> El {
    row().gap(space::s1()).center_y().child(icons::balanced(i, 12.0, c.text_muted)).child(text(label.to_owned()).font(ty::small()).color(c.text_muted))
}

/// You, Priya and Rahul across the day, zoomable, with the free time and a picked slot.
fn find_time(s: &Studio, c: &C) -> El {
    let busy = |a: f32, b: f32, h: f32| Block::new(a, b, hue(c, h)).style(BlockStyle::Busy);
    let (a, b) = s.cue_view;
    Timeline::new("cue/find", 8.0, 19.0, 640.0)
        .lane(Lane::new(TODAY.iter().map(|m| Block::new(m.start, m.end, hue(c, m.hue))).collect()).label("You"))
        .lane(Lane::new(vec![busy(9.5, 10.5, 60.0), busy(14.0, 15.0, 60.0), busy(17.0, 18.0, 60.0)]).label("Priya"))
        .lane(Lane::new(vec![busy(10.0, 12.0, 280.0), busy(16.5, 17.5, 280.0)]).label("Rahul"))
        .free(vec![(8.0, 9.0), (12.0, 13.0), (15.0, 16.0), (18.0, 19.0)])
        .pick(12.0, 12.75)
        .now(NOW)
        .view(a, b)
        .overview(true)
        .build_zoomable(c, |s: &mut Studio, a, b| s.cue_view = (a, b))
}

/// The day from 8 to 19 as one lane, with now marked.
fn ribbon(c: &C, w: f32) -> El {
    Timeline::new("cue/ribbon", 8.0, 19.0, w).lane(Lane::new(TODAY.iter().map(|m| Block::new(m.start, m.end, hue(c, m.hue))).collect())).now(NOW).build(c)
}

fn group(c: &C, name: &str, meetings: &[Meeting]) -> El {
    let mut g = col().w_full().gap(space::s0_5()).child(text(name.to_owned()).font(ty::small_strong()).color(c.text_muted));
    for m in meetings {
        g = g.child(
            row()
                .w_full()
                .h(26.0)
                .gap(space::s3())
                .center_y()
                .child(el().size(3.0, 14.0).radius(1.5).fill(hue(c, m.hue)))
                .child(text(clock(m.start)).font(ty::small()).color(c.text_muted).w(64.0))
                .child(text(m.title).font(ty::body()).color(c.text).grow(1.0))
                .child(if m.call { icon(&icons::VIDEO, c.text_faint) } else { el() }),
        );
    }
    g
}

// The alert and the card

#[derive(Clone, Copy)]
enum Phase {
    Soon,
    Started,
    Ending,
}

fn overlay(c: &C) -> El {
    let (w, h) = (640.0, 400.0);
    let dot = |label: &str| text(label.to_owned()).font(ty::small()).color(c.text_faint);
    let details = row()
        .gap(space::s2())
        .center_y()
        .child(text("10:30 – 10:45 AM").font(ty::small()).color(c.text_muted))
        .child(dot("·"))
        .child(text("Google Meet").font(ty::small()).color(c.text_muted))
        .child(text("kxq-wmbt-zpa").font(ty::mono()).color(c.text_faint))
        .child(dot("·"))
        .child(text("BLR 3F Everest").font(ty::small()).color(c.text_muted));
    let center = col()
        .w_full()
        .grow(1.0)
        .center()
        .gap(space::s2())
        .child(el().size(112.0, 112.0).center().child(ring(c, 112.0, 2.0, 0.7, c.caret).absolute(0.0, 0.0)).child(text("0:42").font(ty::title()).color(c.text)))
        .child(el().h(space::s4()))
        .child(text("Mobile platform standup").font(ty::title()).color(c.text))
        .child(details)
        .child(el().h(space::s6()))
        .child(
            row()
                .gap(space::s2())
                .child(Button::new("cue/alert/join", "Join").icon(&icons::VIDEO).kind(ButtonKind::Primary).build(c))
                .child(Button::new("cue/alert/later", "In 1 min").kind(ButtonKind::Ghost).build(c))
                .child(Button::new("cue/alert/dismiss", "Dismiss").kind(ButtonKind::Ghost).build(c)),
        );
    col()
        .size(w, h)
        .padding(space::s5())
        .radius(radius::xl())
        .fill(c.surface)
        .border(1.0, c.border)
        .shadow(8.0, 24.0, c.shadow)
        .child(
            row()
                .w_full()
                .center_y()
                .child(row().gap(space::s1_5()).center_y().child(el().size(6.0, 6.0).radius(3.0).fill(hue(c, 250.0))).child(text("Work").font(ty::small()).color(c.text_faint)))
                .child(el().grow(1.0))
                .child(text("esc").font(ty::small()).color(c.text_faint)),
        )
        .child(center)
}

#[allow(dead_code)] // For the details screen.
fn avatars(c: &C, who: &[&str]) -> El {
    let mut r = row().gap(space::s0_5());
    for (i, initials) in who.iter().enumerate() {
        r = r.child(el().size(22.0, 22.0).radius(11.0).fill(studio_ui::color::Colors::new(false).categories[i % 6]).border(1.5, c.surface).center().child(text((*initials).to_owned()).font(ty::small_strong()).color(Color::WHITE)));
    }
    r
}

fn card(c: &C, phase: Phase) -> El {
    let (status, lead, line, done) = match phase {
        Phase::Soon => ("Starts in 0:42", icon(&icons::VIDEO, c.caret), "10:30 AM – 10:45 AM · Google Meet", 0.7),
        Phase::Started => ("Started · 8 min left", text("8m").font(ty::small_strong()).color(c.text), "Next: AI Harness sync at 11:00 AM", 0.45),
        Phase::Ending => ("Ends in 2 min", text("2m").font(ty::small_strong()).color(c.text), "Next: AI Harness sync at 11:00 AM", 0.87),
    };
    row()
        .w(380.0)
        .padding(space::s3())
        .gap(space::s3())
        .center_y()
        .radius(radius::xl())
        .fill(c.surface)
        .border(1.0, c.border)
        .shadow(8.0, 24.0, c.shadow)
        .child(el().size(40.0, 40.0).center().child(ring(c, 40.0, 3.0, done, c.caret).absolute(0.0, 0.0)).child(lead))
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(space::s0_5())
                .child(text(status).font(ty::small_strong()).color(c.caret))
                .child(text("Mobile platform standup").font(ty::body_strong()).color(c.text))
                .child(text(line).font(ty::small()).color(c.text_muted)),
        )
        .child(Button::new(format!("cue/card/{status}"), "Join").kind(ButtonKind::Primary).build(c))
}
