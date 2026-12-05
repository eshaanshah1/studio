//! A component page: the chosen combination on a stage, a Properties panel to change it, a strip
//! of every combination under the stage, and when to use it.

use rune::{Cursor, El, col, el, icon, row, text};
use studio_ui::story::{Args, Control, Story};

use crate::chrome::{C, ty};
use crate::{Route, Studio, icons, widgets};
use studio_ui::{space, radius};

pub fn view(s: &Studio, c: &C, story: &Story) -> El {
    let combo = s.combo(story.id) % story.combinations();
    let args = Args::new(story, combo);

    // The Input page's field is live: what's typed goes into the Studio.
    let shown = if story.id == "input" {
        let look = studio_ui::stories::look(args.choice("look"));
        // With a drawn caret (see `main::view`), the field's own is hidden.
        let drawn = args.choice("caret") != "System";
        studio_ui::components::input(c, "story/input", &s.demo, "Palette name", look, |f| {
            let f = f.on_edit(|s: &mut Studio| &mut s.demo);
            if drawn { f.caret_color(rune::Color::TRANSPARENT) } else { f }
        })
        .w(240.0)
    } else {
        (story.render)(&args, c.dark)
    };
    let stage = widgets::stage(c, "stage", 340.0, shown);
    let workbench = row()
        .key("workbench")
        .w_full()
        .items_start()
        .radius(radius::xl())
        .border(1.0, c.border)
        .clip_rounded(radius::xl())
        .child(col().grow(1.0).min_w(0.0).child(stage).child(strip(c, story, combo)))
        .child(properties(s, c, story, combo));

    let usage = col()
        .w_full()
        .max_w(760.0)
        .gap(space::s3())
        .child(widgets::section(c, "Usage", Some(story.usage)))
        .child(widgets::code_block(s, c, "usage", None, (story.code)(&Args::new(story, 0))));

    col().w_full().gap(space::s8()).child(widgets::header(c, Route::Story(story.id), story.title, story.summary)).child(workbench).child(usage)
}

/// The first control's values, small, under the stage: a button's kinds, a switch off and on.
/// The other controls keep their values here and change in the Properties panel, so the strip
/// shows the variants that matter rather than every combination.
fn strip(c: &C, story: &Story, combo: usize) -> El {
    let id = story.id;
    let mut tiles = row().gap(space::s3()).px(space::s4()).py(space::s4());
    let Some(first) = story.controls.first() else { return el() };
    let current = Args::new(story, combo).values()[0];
    for v in 0..first.count() {
        let to = story.with_value(combo, 0, v);
        let args = Args::new(story, to);
        let on = v == current;
        let caption = match *first {
            Control::Choice { options, .. } => options[v].to_owned(),
            Control::Toggle { label, .. } => if v == 1 { label.to_owned() } else { "Off".to_owned() },
        };
        // At least a fixed width so the strip reads as a row of equals, wider when the component
        // needs it: a tile never crops what it shows.
        let preview = col()
            .min_w(156.0)
            .h(80.0)
            .px(space::s4())
            .center()
            .radius(radius::lg())
            .clip_rounded(radius::lg())
            .fill(c.background)
            .border(1.0, if on { c.text_muted } else { c.border })
            .child((story.render)(&args, c.dark));
        tiles = tiles.child(
            col()
                .key(format!("combo/{v}"))
                .role("radio")
                .label(caption.clone())
                .checked(on)
                .focusable(true)
                .gap(space::s1_5())
                .cursor(Cursor::Pointer)
                .on_press(move |s: &mut Studio| {
                    s.combos.insert(id, to);
                    s.open_choice = None;
                })
                .child(preview)
                .child(text(caption).font(if on { ty::small_strong() } else { ty::small() }).color(if on { c.text } else { c.text_muted }).w_full().truncate()),
        );
    }
    col().key("strip").w_full().border_sides([1.0, 0.0, 0.0, 0.0], c.border).scroll_x().child(tiles)
}

fn properties(s: &Studio, c: &C, story: &Story, combo: usize) -> El {
    let id = story.id;
    let values = Args::new(story, combo).values();
    let mut panel = col()
        .key("properties")
        .w(300.0)
        .mx(space::s2()).my(space::s2())
        .padding(space::s4())
        .gap(space::s3())
        .radius(radius::lg())
        .fill(c.surface)
        .border(1.0, c.border)
        .child(text("Properties").font(ty::heading()).color(c.text).mb(space::s1()));

    for (i, control) in story.controls.iter().enumerate() {
        let value = values[i];
        let field = match *control {
            Control::Choice { options, .. } => choice(s, c, story, combo, i, options, value),
            Control::Toggle { label, .. } => {
                let next = story.with_value(combo, i, 1 - value);
                widgets::switch(c, &format!("prop/{}", control.key()), value == 1, label).on_press(move |s: &mut Studio| {
                    s.combos.insert(id, next);
                    s.open_choice = None;
                })
            }
        };
        panel = panel.child(prop_row(c, control.label(), field));
    }

    let n = story.combinations();
    let step = |delta: isize, glyph, label: &'static str| {
        let to = (combo as isize + delta).rem_euclid(n as isize) as usize;
        el()
            .key(format!("combo-step/{label}"))
            .role("button")
            .label(label)
            .focusable(true)
            .size(24.0, 24.0)
            .center()
            .radius(radius::sm())
            .hover(c.hover)
            .cursor(Cursor::Pointer)
            .on_press(move |s: &mut Studio| {
                s.combos.insert(id, to);
                s.open_choice = None;
            })
            .child(icon(glyph, 13.0).color(c.text_muted))
    };
    panel = panel.child(prop_row(
        c,
        "Combination",
        row()
            .gap(space::s1())
            .center_y()
            .child(text(format!("{} of {n}", combo + 1)).font(ty::body()).color(c.text).mr(space::s1()))
            .child(step(-1, &icons::ARROW_LEFT, "Previous"))
            .child(step(1, &icons::ARROW_RIGHT, "Next")),
    ));
    panel.child(widgets::code_block(s, c, "code", Some("Code"), (story.code)(&Args::new(story, combo))))
}

fn prop_row(c: &C, label: &str, field: El) -> El {
    row()
        .w_full()
        .min_h(30.0)
        .gap(space::s3())
        .center_y()
        .child(text(label).font(ty::body()).color(c.text_muted).w(96.0).shrink().truncate())
        .child(row().grow(1.0).justify_end().child(field))
}

/// A choice: its value with a chevron; pressed, its options open beneath it.
fn choice(s: &Studio, c: &C, story: &Story, combo: usize, index: usize, options: &'static [&'static str], value: usize) -> El {
    let id = story.id;
    let open = s.open_choice == Some((id, index));
    let key = story.controls[index].key();
    let button = row()
        .key(format!("prop/{key}"))
        .role("button")
        .label(story.controls[index].label())
        .expanded(open)
        .focusable(true)
        .h(28.0)
        .pl(space::s3())
        .pr(space::s1_5())
        .gap(space::s1_5())
        .center_y()
        .radius(radius::md())
        .fill(if open { c.selected } else { rune::Color::TRANSPARENT })
        .hover(c.hover)
        .cursor(Cursor::Pointer)
        .on_press(move |s: &mut Studio| s.open_choice = if open { None } else { Some((id, index)) })
        .child(text(options[value]).font(ty::body()).color(c.text))
        .child(icon(&icons::CHEVRON_DOWN, 13.0).color(c.text_muted));
    if !open {
        return button;
    }
    let mut list = col()
        .key(format!("prop/{key}/options"))
        .role("listbox")
        .min_w(150.0)
        .padding(space::s1())
        .gap(1.0)
        .radius(radius::lg())
        .fill(c.surface)
        .border(1.0, c.border)
        .shadow(8.0, 24.0, c.shadow)
        .anchored(format!("prop/{key}"), rune::Side::Bottom, rune::Align::End, 4.0)
        .raise();
    for (o, name) in options.iter().enumerate() {
        let to = story.with_value(combo, index, o);
        let on = o == value;
        list = list.child(
            row()
                .key(format!("prop/{key}/{o}"))
                .role("option")
                .label(*name)
                .checked(on)
                .focusable(true)
                .w_full()
                .h(28.0)
                .px(space::s2())
                .gap(space::s2())
                .center_y()
                .radius(radius::sm())
                .hover(c.hover)
                .cursor(Cursor::Pointer)
                .on_press(move |s: &mut Studio| {
                    s.combos.insert(id, to);
                    s.open_choice = None;
                })
                .child(text(*name).font(ty::body()).color(c.text).grow(1.0))
                .child(if on { icon(&icons::CHECK, 13.0).color(c.text_muted) } else { el().size(13.0, 13.0) }),
        );
    }
    row().child(button).child(list)
}

/// The Input page's drawn caret, while one is being tried there: placed over the field's own,
/// which the page hides.
pub fn drawn_caret(s: &Studio, c: &C, cx: &mut rune::Cx<Studio>) -> Option<El> {
    use studio_ui::components::{Shape, caret};
    if s.route != Route::Story("input") {
        return None;
    }
    let story = studio_ui::stories::INPUT;
    let args = studio_ui::story::Args::new(&story, s.combo("input") % story.combinations());
    let shape = match args.choice("caret") {
        "Bar" => Shape::Bar,
        "Thin" => Shape::Thin,
        "Block" => Shape::Block,
        "Underline" => Shape::Underline,
        _ => return None,
    };
    let at = cx.caret("story/input")?;
    Some(caret(c, at, shape, args.toggle("glide")))
}
