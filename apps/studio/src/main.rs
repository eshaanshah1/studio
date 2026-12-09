//! The Studio: every foundation and component in `studio-ui`, on one page each, to look at and
//! tune. `cargo run` opens it; `cargo run -- --snap out.png --scene button` renders a page
//! headless (`--list-scenes` lists them).

#![forbid(unsafe_code)]

mod chrome;
mod icons;
mod nav;
mod pages;
mod palette;
mod reel;
mod swatches;
mod tune;
mod widgets;

use std::collections::HashMap;

use rune::{AppSpec, Cx, El, Key, KeyEvent, Tx, col, row};

use chrome::C;
use studio_ui::space;

/// A page in the Studio.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    Home,
    Reel,
    Foundation(&'static str),
    Story(&'static str),
    /// A larger piece built from the components (a diff, say).
    View(&'static str),
    /// A real app's screens, redesigned on the library.
    Screen(&'static str),
}

impl Route {
    pub fn id(self) -> &'static str {
        match self {
            Route::Home => "home",
            Route::Reel => "reel",
            Route::Foundation(id) | Route::Story(id) | Route::View(id) | Route::Screen(id) => id,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scheme {
    Light,
    Dark,
    Auto,
}

pub struct Studio {
    pub route: Route,
    pub scheme: Scheme,
    /// The chosen combination on each story page, by story id.
    pub combos: HashMap<&'static str, usize>,
    /// The hours the Cue page's zoomable timeline shows.
    pub cue_view: (f32, f32),
    /// The Diff page's sample change.
    pub diff: rune_kit::diff::DiffState,
    /// Which push of the sample change the diff shows.
    pub diff_push: usize,
    /// The choice control whose options are showing: (story id, control index).
    pub open_choice: Option<(&'static str, usize)>,
    /// What was copied last, to say so on its button.
    pub copied: Option<String>,
    pub palette: Option<palette::Palette>,
    pub reel: reel::Reel,
    /// What's typed into the Input page's field.
    pub demo: rune::TextEdit,
    /// The Select page's live value, and whether its menu is open.
    pub demo_choice: usize,
    pub demo_open: bool,
    /// Token values being tried across the Studio, by `module.NAME` (see `studio_ui::live`).
    pub tuned: std::collections::BTreeMap<String, f32>,
    /// What the last Save said.
    pub tune_note: Option<String>,
    /// The Motion page's demos: its switch, its segmented controls' choice, and which end the
    /// springs' dots sit at.
    pub motion_on: bool,
    pub motion_pick: usize,
    pub motion_side: bool,
    /// The Chat page's composer and what it has sent.
    pub chat: pages::chat::Draft,
}

impl Default for Studio {
    fn default() -> Self {
        Studio { route: Route::Home, scheme: Scheme::Auto, combos: HashMap::new(), open_choice: None, copied: None, palette: None, reel: reel::Reel::default(), demo: rune::TextEdit::default(), demo_choice: 1, demo_open: false, tuned: Default::default(), tune_note: None, motion_on: false, motion_pick: 0, motion_side: false, cue_view: (8.0, 19.0), diff: pages::diff::sample(), diff_push: 0, chat: Default::default() }
    }
}

impl Studio {
    pub fn go(&mut self, route: Route) {
        self.route = route;
        self.open_choice = None;
        self.copied = None;
        self.palette = None;
        if route != Route::Reel {
            self.reel.pause();
        }
    }

    pub fn open_palette(&mut self) {
        self.palette = Some(palette::Palette::default());
    }

    pub fn combo(&self, id: &str) -> usize {
        self.combos.get(id).copied().unwrap_or(0)
    }
}

fn view(s: &Studio, cx: &mut Cx<Studio>) -> El {
    let dark = match s.scheme {
        Scheme::Light => false,
        Scheme::Dark => true,
        Scheme::Auto => cx.system_dark(),
    };
    let c = C::new(dark);
    studio_ui::live::set(&s.tuned);
    // Menus and other overlays a page opens, mounted at the root so nothing clips them.
    let mut layer = Vec::new();
    let page = match s.route {
        Route::Home => pages::home::view(&c),
        // The reel is a workspace: it fills the window rather than scrolling as a page.
        Route::Reel => {
            let width = cx.window_size().0;
            return frame(s, &c, col().key("main/reel").grow(1.0).h_full().min_w(0.0).child(reel::page::view(s, &c, width)));
        }
        Route::Foundation(id) => pages::foundation::view(s, &c, id),
        Route::View("chat") => pages::chat::view(s, &c),
        Route::View(_) => pages::diff::view(s, &c),
        Route::Screen("cue") => pages::cue::view(s, &c),
        Route::Screen(_) => pages::transfer::view(s, &c),
        Route::Story(id) => match nav::story(id) {
            Some(story) => pages::story::view(s, &c, &story, &mut layer),
            None => pages::home::view(&c),
        },
    };
    let main = col()
        .key(format!("main/{}", s.route.id()))
        .grow(1.0)
        .h_full()
        .min_w(0.0)
        .min_h(0.0)
        .scroll(rune::ScrollSpec::default())
        .child(col().w_full().max_w(1180.0).px(space::s10()).pt(space::s10()).pb(space::s16()).gap(space::s8()).child(page));
    let root = frame(s, &c, main).children(layer);
    match pages::story::drawn_caret(s, &c, cx) {
        Some(caret) => root.child(caret),
        None => root,
    }
}


/// The sidebar, the main area, and the palette over both.
fn frame(s: &Studio, c: &C, main: El) -> El {
    let c = *c;
    let mut root = row().key("root").w_full().h_full().fill(c.background).child(nav::sidebar(s, &c)).child(main);
    if let Some(p) = &s.palette {
        root = root.child(palette::view(p, &c));
    }
    root
}

fn on_key(s: &mut Studio, ev: &KeyEvent, _tx: &mut Tx) -> bool {
    if ev.mods.cmd && matches!(&ev.key, Key::Text(k) if k.eq_ignore_ascii_case("k")) {
        if s.palette.is_some() { s.palette = None } else { s.open_palette() }
        return true;
    }
    if let Some(p) = s.palette.as_mut() {
        return match palette::key(p, ev) {
            palette::Outcome::Kept => true,
            palette::Outcome::Close => {
                s.palette = None;
                true
            }
            palette::Outcome::Go(route) => {
                s.go(route);
                true
            }
            palette::Outcome::Ignored => false,
        };
    }
    if s.route == Route::Reel && !ev.mods.cmd {
        let dark = s.reel.shown.get();
        match &ev.key {
            Key::Text(k) if k == " " => {
                s.reel.pause();
                s.reel.generate(dark);
            }
            Key::Text(k) if k.eq_ignore_ascii_case("p") => s.reel.toggle(),
            Key::Left => s.reel.step(dark, -1),
            Key::Right => s.reel.step(dark, 1),
            _ => return false,
        }
        return true;
    }
    false
}

/// Runs the reel's clock while it plays.
fn poll(s: &mut Studio, clock: f64, tx: &mut Tx) -> bool {
    s.route == Route::Reel && s.reel.tick(s.reel.shown.get(), clock, tx)
}

/// `STUDIO_TRY="background:dark=0.145,0,0;surface:dark=0.19,0,0"` draws the Studio with those
/// token values in place of the library's, for comparing options. Values are l,c,h[,alpha].
fn try_tokens() {
    let Some(spec) = rune::env::var("STUDIO_TRY") else { return };
    for item in spec.split(';').filter(|s| !s.trim().is_empty()) {
        let Some((name, v)) = item.split_once('=') else { continue };
        let (id, mode) = name.split_once(':').unwrap_or((name, "both"));
        let n: Vec<f32> = v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
        if n.len() < 3 {
            continue;
        }
        let v = studio_ui::color::Oklch::new(n[0], n[1], n[2]).alpha(n.get(3).copied().unwrap_or(1.0));
        for dark in [true, false] {
            if mode == "both" || (mode == "dark") == dark {
                studio_ui::color::try_value(id.trim(), dark, v);
            }
        }
    }
}

fn main() {
    try_tokens();
    rune::prewarm_gpu();
    let spec = AppSpec::<Studio> {
        min_size: Some((900.0, 560.0)),
        on_key: Some(on_key),
        poll: Some(poll),
        scenes: &[
            ("home", |s| s.go(Route::Home)),
            ("colors", |s| s.go(Route::Foundation("colors"))),
            ("typography", |s| s.go(Route::Foundation("typography"))),
            ("spacing", |s| s.go(Route::Foundation("spacing"))),
            ("radii", |s| s.go(Route::Foundation("radii"))),
            ("icons", |s| s.go(Route::Foundation("icons"))),
            ("motion", |s| s.go(Route::Foundation("motion"))),
            ("button", |s| s.go(Route::Story("button"))),
            ("button-open", |s| {
                s.go(Route::Story("button"));
                s.open_choice = Some(("button", 0));
            }),
            ("switch-on", |s| {
                s.go(Route::Story("switch"));
                s.combos.insert("switch", 1);
            }),
            ("segmented", |s| s.go(Route::Story("segmented"))),
            ("card", |s| s.go(Route::Story("card"))),
            ("question", |s| s.go(Route::Story("question"))),
            ("timeline", |s| {
                s.go(Route::Story("timeline"));
                s.combos.insert("timeline", 7);
            }),
            ("input", |s| s.go(Route::Story("input"))),
            ("menu-open", |s| {
                s.go(Route::Story("menu"));
                s.demo_open = true;
            }),
            // Ghost with icons, open.
            ("select-icons", |s| {
                s.go(Route::Story("select"));
                s.combos.insert("select", 7);
            }),
            ("transfer", |s| s.go(Route::Screen("transfer"))),
            ("cue", |s| s.go(Route::Screen("cue"))),
            ("chat", |s| s.go(Route::View("chat"))),
            ("diff", |s| s.go(Route::View("diff"))),
            ("diff-split", |s| {
                s.go(Route::View("diff"));
                s.diff.set_mode(rune_kit::diff::DiffMode::Split);
            }),
            ("diff-raw", |s| {
                s.go(Route::View("diff"));
                s.diff.set_raw(true);
            }),
            ("diff-seen", |s| {
                s.go(Route::View("diff"));
                let ids = s.diff.run_ids();
                s.diff.set_seen(ids);
                s.diff_push = 1;
                s.diff.set_files(pages::diff::files(1));
            }),
            ("cue-zoom", |s| {
                s.go(Route::Screen("cue"));
                s.cue_view = (9.75, 12.75);
            }),
            ("select", |s| s.go(Route::Story("select"))),
            ("reel", |s| {
                s.go(Route::Reel);
                for _ in 0..6 {
                    s.reel.generate(true);
                }
            }),
            ("palette", |s| {
                s.open_palette();
                if let Some(p) = s.palette.as_mut() {
                    p.query = "co".into();
                }
            }),
            ("light", |s| s.scheme = Scheme::Light),
            ("dark", |s| s.scheme = Scheme::Dark),
        ],
        fonts: studio_ui::text::FONTS,
        families: studio_ui::text::FAMILIES,
        ..AppSpec::new("Studio", (1280.0, 820.0), Studio::default, view)
    };
    // The traffic lights sit in the sidebar's top band, lined up with its rows.
    let lights = (nav::INSET, (nav::BAND - rune::Chrome::TRAFFIC_LIGHT) / 2.0);
    rune::App::new(spec).chrome(rune::Chrome { traffic_lights: Some(lights), ..rune::Chrome::DEFAULT }).run();
}
