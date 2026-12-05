//! A foundation page. Each family of tokens gets its own view once its tokens are decided;
//! until then the page says so. Spacing, radii and type can be tuned here: − and + try a value
//! across the whole Studio, and Save writes what's being tried into the library.

use rune::{Cursor, El, TextStyle, col, el, icon, row, text};
use studio_ui::components::{Button, Kind};

use crate::chrome::{C, ty};
use crate::nav::FOUNDATIONS;
use crate::{Route, Studio, icons, swatches, tune, widgets};
use studio_ui::{radius, space};

pub fn view(s: &Studio, c: &C, id: &'static str) -> El {
    let Some(f) = FOUNDATIONS.iter().find(|f| f.id == id) else {
        return text("No such page").font(ty::lead()).color(c.text_muted);
    };
    let page = col().w_full().gap(space::s8()).child(widgets::header(c, Route::Foundation(id), f.title, f.summary));
    match id {
        "colors" => {
            let look = swatches::Look { text: c.text, muted: c.text_muted, faint: c.text_faint, edge: c.border, dot: c.text.alpha(0.1) };
            page.child(swatches::grid("colors", look, |t| Some(t.value(c.dark))))
        }
        "spacing" => page.child(tuning(s, c)).child(widgets::section(c, "Scale", Some("Padding, gaps and margins, on 4 points. Bars are drawn at 3×."))).child(spacing(s, c)),
        "radii" => page.child(tuning(s, c)).child(widgets::section(c, "Steps", Some("Four corner sizes, from controls to cards. Round things use half their height."))).child(radii(s, c)),
        "typography" => page.child(tuning(s, c)).child(widgets::section(c, "Roles", Some("Every piece of text uses one of these."))).child(specimen(s, c)),
        _ => {
            let empty = col()
                .center()
                .gap(space::s1_5())
                .child(text("Nothing decided yet").font(ty::heading()).color(c.text))
                .child(text(format!("{} tokens land here as we settle them, one at a time.", f.title)).font(ty::body()).color(c.text_muted).w_full().wrap());
            page.child(col().w_full().radius(radius::xl()).clip_rounded(radius::xl()).border(1.0, c.border).child(widgets::stage(c, "empty", 280.0, empty)))
        }
    }
}

/// What's being tried, with Reset and Save; a hint when nothing is.
fn tuning(s: &Studio, c: &C) -> El {
    let n = s.tuned.len();
    let bar = row().key("tuning").w_full().h(32.0).gap(space::s2()).center_y();
    if n == 0 {
        let hint = s.tune_note.clone().unwrap_or_else(|| "− and + try a value across the whole Studio. Save writes it into the library.".into());
        return bar.child(text(hint).font(ty::body()).color(c.text_muted));
    }
    let list: Vec<String> = s.tuned.iter().map(|(k, v)| format!("{k} {v}")).collect();
    bar.child(text(format!("Trying {}", list.join(", "))).font(ty::body()).color(c.caret).grow(1.0).min_w(0.0).truncate())
        .child(Button::new("tuning/reset", "Reset").kind(Kind::Ghost).build(c).on_press(|s: &mut Studio| s.tuned.clear()))
        .child(Button::new("tuning/save", "Save to library").kind(Kind::Primary).build(c).on_press(|s: &mut Studio| {
            s.tune_note = Some(match tune::save(&s.tuned) {
                Ok(n) => format!("Saved {n} value{} to the library.", if n == 1 { "" } else { "s" }),
                Err(e) => format!("Couldn't save: {e}"),
            });
            s.tuned.clear();
        }))
}

/// − and + for the value under `key`, stepping by `by` from the library's `base`.
fn stepper(c: &C, key: String, base: f32, by: f32) -> El {
    let step = |delta: f32, glyph: &'static rune::Icon, label: &'static str| {
        let key = key.clone();
        el().key(format!("tune/{key}/{label}"))
            .role("button")
            .label(format!("{label} {key}"))
            .focusable(true)
            .size(22.0, 22.0)
            .center()
            .radius(radius::sm())
            .hover(c.hover)
            .cursor(Cursor::Pointer)
            .on_press(move |s: &mut Studio| {
                let next = (s.tuned.get(&key).copied().unwrap_or(base) + delta).clamp(0.0, 96.0);
                if next == base {
                    s.tuned.remove(&key);
                } else {
                    s.tuned.insert(key.clone(), next);
                }
            })
            .child(icon(glyph, 12.0).color(c.text_muted))
    };
    row().gap(space::s0_5()).child(step(-by, &icons::MINUS, "Smaller")).child(step(by, &icons::PLUS, "Larger"))
}

/// The value shown for a token: brighter while it's being tried.
fn value(s: &Studio, c: &C, key: &str, shown: String) -> El {
    text(shown).font(ty::mono()).color(if s.tuned.contains_key(key) { c.caret } else { c.text_muted })
}

/// A table on the surface: one line per token, a hairline between lines.
fn table(key: &str, c: &C, rows: Vec<El>) -> El {
    let mut t = col().key(key.to_owned()).w_full().radius(radius::xl()).clip_rounded(radius::xl()).fill(c.surface).border(1.0, c.border);
    for (i, r) in rows.into_iter().enumerate() {
        let line = if i == 0 { [0.0; 4] } else { [1.0, 0.0, 0.0, 0.0] };
        t = t.child(r.w_full().px(space::s6()).py(space::s2()).gap(space::s4()).center_y().border_sides(line, c.border));
    }
    t
}

fn spacing(s: &Studio, c: &C) -> El {
    let rows = space::STEPS
        .iter()
        .map(|&(name, base)| {
            let key = format!("space.{name}");
            let v = studio_ui::live::num(&key, base);
            row()
                .child(text(format!("space::{name}")).font(ty::mono()).color(c.text).w(120.0))
                .child(value(s, c, &key, format!("{v}")).w(32.0))
                .child(stepper(c, key, base, 1.0))
                .child(el().w(v * 3.0).h(12.0).radius(2.0).fill(c.text_muted))
        })
        .collect();
    table("spacing", c, rows)
}

fn radii(s: &Studio, c: &C) -> El {
    let rows = radius::STEPS
        .iter()
        .map(|&(name, base)| {
            let key = format!("radius.{name}");
            let v = studio_ui::live::num(&key, base);
            row()
                .child(text(format!("radius::{name}")).font(ty::mono()).color(c.text).w(120.0))
                .child(value(s, c, &key, format!("{v}")).w(32.0))
                .child(stepper(c, key, base, 1.0))
                .child(el().size(64.0, 32.0).radius(v).fill(c.background).border(1.0, c.text_muted))
                .child(text(radius::job(name)).font(ty::body()).color(c.text_muted).grow(1.0).min_w(0.0).truncate())
        })
        .collect();
    table("radii", c, rows)
}

const SAMPLE: &str = "The quick brown fox jumps over the lazy dog";

/// One row per text style: its name and numbers, a sample set in it, and its job.
fn specimen(s: &Studio, c: &C) -> El {
    let rows = studio_ui::text::ROLES
        .iter()
        .map(|role| {
            let key = format!("text.{}", role.id);
            let style: TextStyle = studio_ui::live::style(&key, role.style);
            let meta = col()
                .w(200.0)
                .gap(space::s1())
                .child(text(role.id).font(ty::mono()).color(c.text))
                .child(
                    row()
                        .gap(space::s2())
                        .center_y()
                        .child(value(s, c, &key, format!("{} / {} · {}", style.size, style.line_height, style.weight as u32)))
                        .child(stepper(c, key, role.style.size, 1.0)),
                );
            let sample = col()
                .grow(1.0)
                .min_w(0.0)
                .gap(space::s1_5())
                .child(text(SAMPLE).font(style).color(c.text).w_full().truncate())
                .child(text(role.job).font(ty::body()).color(c.text_muted).w_full().wrap());
            row().items_start().py(space::s3()).child(meta).child(sample)
        })
        .collect();
    table("specimen", c, rows)
}
