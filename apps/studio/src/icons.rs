//! The few icons the Studio's frame draws. Paths from Lucide (ISC licence).

use rune::Icon;

macro_rules! lucide {
    ($name:ident, $id:literal, $body:literal) => {
        pub static $name: Icon = Icon::svg(
            $id,
            concat!(
                r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round">"#,
                $body,
                "</svg>"
            ),
        );
    };
}

lucide!(HOME, "studio-home", r#"<path d="M15 21v-8a1 1 0 0 0-1-1h-4a1 1 0 0 0-1 1v8"/><path d="M3 10a2 2 0 0 1 .709-1.528l7-5.999a2 2 0 0 1 2.582 0l7 5.999A2 2 0 0 1 21 10v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/>"#);
lucide!(LAYERS, "studio-layers", r#"<path d="M12.83 2.18a2 2 0 0 0-1.66 0L2.6 6.08a1 1 0 0 0 0 1.83l8.58 3.91a2 2 0 0 0 1.66 0l8.58-3.9a1 1 0 0 0 0-1.83Z"/><path d="m22 17.65-9.17 4.16a2 2 0 0 1-1.66 0L2 17.65"/><path d="m22 12.65-9.17 4.16a2 2 0 0 1-1.66 0L2 12.65"/>"#);
lucide!(BOX, "studio-box", r#"<path d="M21 8a2 2 0 0 0-1-1.73l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.73l7 4a2 2 0 0 0 2 0l7-4A2 2 0 0 0 21 16Z"/><path d="m3.3 7 8.7 5 8.7-5"/><path d="M12 22V12"/>"#);
lucide!(SEARCH, "studio-search", r#"<circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/>"#);
lucide!(ARROW_RIGHT, "studio-arrow-right", r#"<path d="M5 12h14"/><path d="m12 5 7 7-7 7"/>"#);
lucide!(ARROW_LEFT, "studio-arrow-left", r#"<path d="m12 19-7-7 7-7"/><path d="M19 12H5"/>"#);
lucide!(COPY, "studio-copy", r#"<rect width="14" height="14" x="8" y="8" rx="2" ry="2"/><path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"/>"#);
lucide!(CHECK, "studio-check", r#"<path d="M20 6 9 17l-5-5"/>"#);
lucide!(CHEVRON_DOWN, "studio-chevron-down", r#"<path d="m6 9 6 6 6-6"/>"#);
lucide!(CORNER_DOWN_LEFT, "studio-enter", r#"<path d="M20 4v7a4 4 0 0 1-4 4H4"/><path d="m9 10-5 5 5 5"/>"#);
lucide!(PLAY, "studio-play", r#"<path d="M6 3.9v16.2a1 1 0 0 0 1.5.86l13.5-8.1a1 1 0 0 0 0-1.72L7.5 3.04A1 1 0 0 0 6 3.9Z"/>"#);
lucide!(PAUSE, "studio-pause", r#"<rect x="14" y="4" width="4" height="16" rx="1"/><rect x="6" y="4" width="4" height="16" rx="1"/>"#);
lucide!(LOCK, "studio-lock", r#"<rect width="16" height="10" x="4" y="11" rx="2"/><path d="M8 11V7a4 4 0 0 1 8 0v4"/>"#);
lucide!(UNLOCK, "studio-unlock", r#"<rect width="16" height="10" x="4" y="11" rx="2"/><path d="M8 11V7a4 4 0 0 1 7.9-1"/>"#);
lucide!(MINUS, "studio-minus", r#"<path d="M5 12h14"/>"#);
lucide!(PLUS, "studio-plus", r#"<path d="M5 12h14"/><path d="M12 5v14"/>"#);
