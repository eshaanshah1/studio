//! Text styles: eight, by role. Components and apps pick one of these and never set a size or
//! weight of their own.

use rune::TextStyle;

/// The typefaces: IBM Plex Sans for everything and IBM Plex Mono for code and values (both under
/// the SIL Open Font License, `fonts/OFL.txt`). Apps pass these to Rune's `AppSpec`.
pub const FAMILIES: (&str, &str) = ("IBM Plex Sans", "IBM Plex Mono");
/// The font files `FAMILIES` names, bundled so every app gets them. Mono has two cuts, Regular
/// (400) and Bold (700, from IBM's `@ibm/plex-mono@2.5.0`), so mono asked for at 600 or more
/// draws in Bold and under that in Regular.
pub const FONTS: &[&[u8]] = &[
    include_bytes!("../fonts/IBMPlexSans.ttf"),
    include_bytes!("../fonts/IBMPlexMono-Regular.ttf"),
    include_bytes!("../fonts/IBMPlexMono-Bold.ttf"),
];

/// Mono's bold weight: the Bold cut's own, for a terminal's bold cells.
pub const MONO_BOLD: f32 = 700.0;

/// Captions, labels, meta. Settled 2026-12-05: 12, two steps under Body.
pub const SMALL: TextStyle = TextStyle::new(12.0, 400.0).lh(16.0);
/// A label that needs to stand out from small text around it.
pub const SMALL_STRONG: TextStyle = TextStyle::new(12.0, 500.0).lh(16.0);
/// Reading text and most controls. Settled 2026-12-05: 14, chosen on the Studio's specimen.
pub const BODY: TextStyle = TextStyle::new(14.0, 400.0).lh(20.0);
/// The selected or emphasised line in body text.
pub const BODY_STRONG: TextStyle = TextStyle::new(14.0, 500.0).lh(20.0);
/// An introduction under a title, or a field you type into on its own. Settled 2026-12-05: 16,
/// a step over Body.
pub const LEAD: TextStyle = TextStyle::new(16.0, 400.0).lh(22.0);
/// A section's or card's heading: 14 semibold, Body's size, set apart by weight (for now).
pub const HEADING: TextStyle = TextStyle::new(14.0, 600.0).lh(20.0);
/// A page's title.
pub const TITLE: TextStyle = TextStyle::new(26.0, 600.0).lh(32.0).tracking(-0.4);
/// Code, values, names of things in code.
pub const MONO: TextStyle = TextStyle::new(12.0, 400.0).mono().lh(18.0);

/// A text style with its name and its one job, for the Studio's specimen.
pub struct Role {
    pub id: &'static str,
    pub style: TextStyle,
    pub job: &'static str,
}

/// Every style, largest first.
pub const ROLES: [Role; 8] = [
    Role { id: "title", style: TITLE, job: "A page's title, one per view." },
    Role { id: "heading", style: HEADING, job: "A section's or panel's heading." },
    Role { id: "lead", style: LEAD, job: "The line under a title; a field typed into on its own." },
    Role { id: "body", style: BODY, job: "Everything else: labels, buttons, inputs, paragraphs." },
    Role { id: "body-strong", style: BODY_STRONG, job: "The selected or emphasised line in body text." },
    Role { id: "small", style: SMALL, job: "Captions, group labels, meta." },
    Role { id: "small-strong", style: SMALL_STRONG, job: "A small label that has to stand out." },
    Role { id: "mono", style: MONO, job: "Code, values, the names of things in code." },
];

macro_rules! styles {
    ($($f:ident = $c:ident $id:literal),* $(,)?) => {
        $(
            #[doc = concat!("[`", stringify!($c), "`], or the size the Studio is trying.")]
            pub fn $f() -> TextStyle {
                crate::live::style(concat!("text.", $id), $c)
            }
        )*
    };
}

styles!(
    title = TITLE "title",
    heading = HEADING "heading",
    lead = LEAD "lead",
    body = BODY "body",
    body_strong = BODY_STRONG "body-strong",
    small = SMALL "small",
    small_strong = SMALL_STRONG "small-strong",
    mono = MONO "mono",
);
