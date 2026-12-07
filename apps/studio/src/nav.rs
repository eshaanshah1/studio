//! What the Studio contains (sections and their pages) and the sidebar that lists them.

use rune::{Cursor, El, Icon, ScrollSpec, col, el, row, text};
use studio_ui::story::Story;

use crate::chrome::{C, ty};
use crate::{Route, Scheme, Studio, icons};
use studio_ui::components::{SegmentedLook, segmented_fill};
use studio_ui::{space, radius};

/// A foundation page: one family of tokens. Empty until its tokens are decided.
#[derive(Clone, Copy)]
pub struct Foundation {
    pub id: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
}

pub const FOUNDATIONS: &[Foundation] = &[
    Foundation { id: "colors", title: "Colors", summary: "Semantic colour tokens, live for the current appearance." },
    Foundation { id: "typography", title: "Typography", summary: "Families, the type scale and how text sits on a line." },
    Foundation { id: "spacing", title: "Spacing", summary: "The spacing unit and the steps built on it." },
    Foundation { id: "radii", title: "Radii", summary: "Corner radii, from hairline controls to sheets." },
    Foundation { id: "surfaces", title: "Surfaces", summary: "Fills, borders and elevation: how layers stack." },
    Foundation { id: "motion", title: "Motion", summary: "Springs and durations for things that move." },
    Foundation { id: "icons", title: "Icons", summary: "The icon set, its sizes and stroke." },
];

/// A sidebar section and the home page card for it.
pub struct Section {
    pub title: &'static str,
    pub icon: &'static Icon,
    pub blurb: &'static str,
    pub pages: Vec<Route>,
}

/// Every story in the library.
pub fn stories() -> Vec<Story> {
    studio_ui::stories()
}

pub fn story(id: &str) -> Option<Story> {
    stories().into_iter().find(|s| s.id == id)
}

pub fn sections() -> Vec<Section> {
    let stories = stories();
    vec![
        Section {
            title: "Foundations",
            icon: &icons::LAYERS,
            blurb: "Colour, type, spacing, radii, surfaces, motion and icons: the tokens everything is built from.",
            pages: FOUNDATIONS.iter().map(|f| Route::Foundation(f.id)).collect(),
        },
        Section {
            title: "Components",
            icon: &icons::BOX,
            blurb: "Every component, in every state, with the code that makes it.",
            pages: stories.iter().map(|s| Route::Story(s.id)).collect(),
        },
        Section {
            title: "Views",
            icon: &studio_ui::icons::FILE_DIFF,
            blurb: "Larger pieces built from the components, each a whole job.",
            pages: vec![Route::View("diff"), Route::View("chat")],
        },
        Section {
            title: "Screens",
            icon: &studio_ui::icons::SCREEN,
            blurb: "Real apps redesigned on the library, to find what it's missing.",
            pages: vec![Route::Screen("transfer"), Route::Screen("cue")],
        },
    ]
}

/// The title a route shows in the sidebar and the palette.
pub fn title(route: Route) -> &'static str {
    match route {
        Route::Home => "Home",
        Route::Reel => "Reel",
        Route::Foundation(id) => FOUNDATIONS.iter().find(|f| f.id == id).map_or("?", |f| f.title),
        Route::Story(id) => story(id).map_or("?", |s| s.title),
        Route::View("chat") => "Chat",
        Route::View(_) => "Diff",
        Route::Screen("cue") => "Cue",
        Route::Screen(_) => "Transfer",
    }
}

/// The section a route belongs to, for breadcrumbs.
pub fn section_of(route: Route) -> Option<(&'static str, &'static Icon)> {
    match route {
        Route::Home | Route::Reel => None,
        Route::Foundation(_) => Some(("Foundations", &icons::LAYERS)),
        Route::Story(_) => Some(("Components", &icons::BOX)),
        Route::View(_) => Some(("Views", &studio_ui::icons::FILE_DIFF)),
        Route::Screen(_) => Some(("Screens", &studio_ui::icons::SCREEN)),
    }
}

/// Every page in sidebar order, for the palette and keyboard paging.
pub fn all_routes() -> Vec<Route> {
    let mut out = vec![Route::Home, Route::Reel];
    for s in sections() {
        out.extend(s.pages);
    }
    out
}

/// Height of the sidebar's top band, where the window's traffic lights sit.
pub const BAND: f32 = 40.0;
/// The sidebar's width.
pub const WIDTH: f32 = 248.0;
/// Left edge of the sidebar's content (and of the traffic lights).
pub const INSET: f32 = 20.0;

pub fn sidebar(s: &Studio, c: &C) -> El {
    let mut list = col().key("nav").w_full().gap(space::s0_5()).child(nav_row(c, s.route, Route::Home, Some(&icons::HOME), false))
        .child(nav_row(c, s.route, Route::Reel, Some(&icons::PLAY), false));
    for section in sections() {
        list = list.child(
            row()
                .w_full()
                .h(28.0)
                .mt(space::s4())
                .px(space::s2())
                .gap(space::s2())
                .center_y()
                .child(studio_ui::icons::balanced(section.icon, studio_ui::icons::SIZE, c.text_muted))
                .child(text(section.title).font(ty::small_strong()).color(c.text_muted)),
        );
        if section.pages.is_empty() {
            list = list.child(text("Nothing yet").font(ty::body()).color(c.text_faint).pl(space::s8()).h(30.0).align_y(rune::Align::Center));
        }
        for page in section.pages {
            list = list.child(nav_row(c, s.route, page, None, true));
        }
    }
    let scroll = col().key("nav-scroll").w_full().grow(1.0).min_h(0.0).scroll(ScrollSpec::default()).px(space::s3()).pb(space::s3()).child(list);

    // A band for the window's traffic lights, then the brand under it.
    let band = el().w_full().h(BAND).window_drag();
    let brand = row()
        .w_full()
        .h(32.0)
        .px(INSET)
        .mb(space::s1_5())
        .gap(space::s2())
        .center_y()
        .window_drag()
        .child(el().size(18.0, 18.0).radius(radius::sm()).fill(c.text))
        .child(text("Studio").font(ty::heading()).color(c.text));

    let palette = row()
        .key("open-palette")
        .role("button")
        .label("Go to a page")
        .focusable(true)
        .w_full()
        .h(32.0)
        .px(space::s3())
        .gap(space::s2())
        .center_y()
        .radius(radius::md())
        .fill(c.selected)
        .hover(c.hover)
        .cursor(Cursor::Pointer)
        .on_press(|s: &mut Studio| s.open_palette())
        .child(studio_ui::icons::balanced(&icons::SEARCH, studio_ui::icons::SIZE, c.text_muted))
        .child(text("Go to a page").font(ty::body()).color(c.text_muted).grow(1.0))
        .child(text("⌘K").font(ty::small()).color(c.text_faint));

    let footer = col().w_full().px(space::s3()).pb(space::s3()).pt(space::s2()).gap(space::s2()).child(palette).child(scheme_switch(s, c));

    col()
        .key("sidebar")
        .w(WIDTH)
        .h_full()
        .fill(c.background)
        .border_sides([0.0, 1.0, 0.0, 0.0], c.border)
        .child(band)
        .child(brand)
        .child(scroll)
        .child(footer)
}

fn nav_row(c: &C, current: Route, route: Route, glyph: Option<&'static Icon>, indent: bool) -> El {
    let on = current == route;
    let mut r = row()
        .key(format!("nav/{}", route.id()))
        .role("link")
        .label(title(route))
        .focusable(true)
        .w_full()
        .h(26.0)
        .pl(if indent { 30.0 } else { 8.0 })
        .pr(space::s2())
        .gap(space::s2())
        .center_y()
        .radius(radius::sm())
        .cursor(Cursor::Pointer)
        .on_press(move |s: &mut Studio| s.go(route));
    r = if on { r.fill(c.selected) } else { r.hover(c.hover) };
    if let Some(g) = glyph {
        r = r.child(studio_ui::icons::balanced(g, studio_ui::icons::SIZE, if on { c.text } else { c.text_muted }));
    }
    r.child(text(title(route)).font(if on { ty::body_strong() } else { ty::body() }).color(c.text).truncate())
}

fn scheme_switch(s: &Studio, c: &C) -> El {
    const ALL: [Scheme; 3] = [Scheme::Light, Scheme::Dark, Scheme::Auto];
    let chosen = ALL.iter().position(|x| *x == s.scheme).unwrap_or(2);
    segmented_fill(c, "scheme", "Appearance", &["Light", "Dark", "Auto"], chosen, SegmentedLook::Ink, |s: &mut Studio, i| s.scheme = ALL[i])
}
