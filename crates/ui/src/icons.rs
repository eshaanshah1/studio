//! The icons: IBM Carbon (Apache-2.0, see `icons/LICENSE`), drawn on a 32 grid; and the web's
//! snowflake, from Lucide (ISC), redrawn on the same grid. The named ones below are those the
//! apps share; all of Carbon is in [`carbon`].

use rune::{Color, El, Icon, el};

/// The size icons are drawn at beside text and in controls: Carbon's smallest, where its lines
/// land on whole pixels.
pub const SIZE: f32 = 16.0;

/// How much larger to draw an icon than its box so it looks the same size as the rest: Carbon
/// draws its simplest shapes (a plus, a cross, a chevron) small in the square, which reads as
/// tiny below 20.
pub fn balance(i: &Icon) -> f32 {
    match i.name {
        "carbon-add" | "carbon-subtract" | "carbon-close" => 1.25,
        "carbon-chevron-down" => 1.2,
        _ => 1.0,
    }
}

/// `i` in a `size` box, balanced (see [`balance`]), in `color`.
pub fn balanced(i: &'static Icon, size: f32, color: Color) -> El {
    el().size(size, size).center().child(rune::icon(i, size * balance(i)).color(color))
}

/// Every Carbon icon, by its name in screaming snake case: `carbon::WORKFLOW_AUTOMATION` is
/// Carbon's `workflow-automation`, and one led by a digit takes a `_` (`carbon::_3D_CURSOR`).
/// An app carries only the ones it names. Browse them at <https://carbondesignsystem.com/elements/icons/library/>.
#[allow(clippy::doc_markdown)]
pub mod carbon {
    use rune::Icon;
    include!(concat!(env!("OUT_DIR"), "/carbon.rs"));
}

macro_rules! carbon {
    ($name:ident, $id:literal, $body:literal) => {
        pub static $name: Icon = Icon::svg($id, concat!(r#"<svg viewBox="0 0 32 32" fill="currentColor">"#, $body, "</svg>"));
    };
}

carbon!(HOME, "carbon-home", r#"<path fill="currentColor" d="M16.612 2.214a1.01 1.01 0 0 0-1.242 0L1 13.419l1.243 1.572L4 13.621V26a2.004 2.004 0 0 0 2 2h20a2.004 2.004 0 0 0 2-2V13.63L29.757 15L31 13.428ZM18 26h-4v-8h4Zm2 0v-8a2 2 0 0 0-2-2h-4a2 2 0 0 0-2 2v8H6V12.062l10-7.79l10 7.8V26Z"/>"#);
carbon!(LAYERS, "carbon-layers", r#"<path fill="currentColor" d="M16 24a1 1 0 0 1-.474-.12l-13-7l.948-1.76L16 21.864l12.526-6.744l.948 1.76l-13 7A1 1 0 0 1 16 24"/><path fill="currentColor" d="M16 30a1 1 0 0 1-.474-.12l-13-7l.948-1.76L16 27.864l12.526-6.744l.948 1.76l-13 7A1 1 0 0 1 16 30m0-12a1 1 0 0 1-.474-.12l-13-7a1 1 0 0 1 0-1.76l13-7a1 1 0 0 1 .948 0l13 7a1 1 0 0 1 0 1.76l-13 7A1 1 0 0 1 16 18M5.11 10L16 15.864L26.89 10L16 4.136Z"/>"#);
carbon!(CUBE, "carbon-cube", r#"<path fill="currentColor" d="m28.504 8.136l-12-7a1 1 0 0 0-1.008 0l-12 7A1 1 0 0 0 3 9v14a1 1 0 0 0 .496.864l12 7a1 1 0 0 0 1.008 0l12-7A1 1 0 0 0 29 23V9a1 1 0 0 0-.496-.864M16 3.158L26.016 9L16 14.842L5.984 9ZM5 10.74l10 5.833V28.26L5 22.426Zm12 17.52V16.574l10-5.833v11.685Z"/>"#);
carbon!(SEARCH, "carbon-search", r#"<path fill="currentColor" d="m29 27.586l-7.552-7.552a11.018 11.018 0 1 0-1.414 1.414L27.586 29ZM4 13a9 9 0 1 1 9 9a9.01 9.01 0 0 1-9-9"/>"#);
carbon!(ARROW_RIGHT, "carbon-arrow-right", r#"<path fill="currentColor" d="m18 6l-1.43 1.393L24.15 15H4v2h20.15l-7.58 7.573L18 26l10-10z"/>"#);
carbon!(ARROW_LEFT, "carbon-arrow-left", r#"<path fill="currentColor" d="m14 26l1.41-1.41L7.83 17H28v-2H7.83l7.58-7.59L14 6L4 16z"/>"#);
carbon!(ARROW_UP, "carbon-arrow-up", r#"<path d="M16 4 6 14 7.41 15.41 15 7.83 15 28 17 28 17 7.83 24.59 15.41 26 14 16 4z"/>"#);
carbon!(USER, "carbon-user", r#"<path d="M16,4a5,5,0,1,1-5,5,5,5,0,0,1,5-5m0-2a7,7,0,1,0,7,7A7,7,0,0,0,16,2Z"/><path d="M26,30H24V25a5,5,0,0,0-5-5H13a5,5,0,0,0-5,5v5H6V25a7,7,0,0,1,7-7h6a7,7,0,0,1,7,7Z"/>"#);
carbon!(LINK, "carbon-link", r#"<path d="M29.25,6.76a6,6,0,0,0-8.5,0l1.42,1.42a4,4,0,1,1,5.67,5.67l-8,8a4,4,0,1,1-5.67-5.66l1.41-1.42-1.41-1.42-1.42,1.42a6,6,0,0,0,0,8.5A6,6,0,0,0,17,25a6,6,0,0,0,4.27-1.76l8-8A6,6,0,0,0,29.25,6.76Z"/><path d="M4.19,24.82a4,4,0,0,1,0-5.67l8-8a4,4,0,0,1,5.67,0A3.94,3.94,0,0,1,19,14a4,4,0,0,1-1.17,2.85L15.71,19l1.42,1.42,2.12-2.12a6,6,0,0,0-8.51-8.51l-8,8a6,6,0,0,0,0,8.51A6,6,0,0,0,7,28a6.07,6.07,0,0,0,4.28-1.76L9.86,24.82A4,4,0,0,1,4.19,24.82Z"/>"#);
carbon!(COPY, "carbon-copy", r#"<path fill="currentColor" d="M28 10v18H10V10zm0-2H10a2 2 0 0 0-2 2v18a2 2 0 0 0 2 2h18a2 2 0 0 0 2-2V10a2 2 0 0 0-2-2"/><path fill="currentColor" d="M4 18H2V4a2 2 0 0 1 2-2h14v2H4Z"/>"#);
carbon!(CHECKMARK, "carbon-checkmark", r#"<path fill="currentColor" d="m13 24l-9-9l1.414-1.414L13 21.171L26.586 7.586L28 9z"/>"#);
carbon!(RETURN, "carbon-return", r#"<path fill="currentColor" d="M22 8v2c2.206 0 4 1.794 4 4s-1.794 4-4 4H10v-5l-6 6l6 6v-5h12c3.309 0 6-2.691 6-6s-2.691-6-6-6"/>"#);
carbon!(PLAY, "carbon-play", r#"<path fill="currentColor" d="M7 28a1 1 0 0 1-1-1V5a1 1 0 0 1 1.482-.876l20 11a1 1 0 0 1 0 1.752l-20 11A1 1 0 0 1 7 28M8 6.69v18.62L24.925 16Z"/>"#);
carbon!(PAUSE, "carbon-pause", r#"<path fill="currentColor" d="M12 8v16H8V8zm0-2H8a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h4a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2m12 2v16h-4V8zm0-2h-4a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h4a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2"/>"#);
carbon!(LOCKED, "carbon-locked", r#"<path fill="currentColor" d="M24 14h-2V8a6 6 0 0 0-12 0v6H8a2 2 0 0 0-2 2v12a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2V16a2 2 0 0 0-2-2M12 8a4 4 0 0 1 8 0v6h-8Zm12 20H8V16h16Z"/>"#);
carbon!(UNLOCKED, "carbon-unlocked", r#"<path fill="currentColor" d="M24 14H12V8a4 4 0 0 1 8 0h2a6 6 0 0 0-12 0v6H8a2 2 0 0 0-2 2v12a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2V16a2 2 0 0 0-2-2m0 14H8V16h16Z"/>"#);
carbon!(SUBTRACT, "carbon-subtract", r#"<path fill="currentColor" d="M8 15h16v2H8z"/>"#);
carbon!(ADD, "carbon-add", r#"<path fill="currentColor" d="M17 15V8h-2v7H8v2h7v7h2v-7h7v-2z"/>"#);
// Carbon's stop sign with a bar across it, for stopping something at work: the bare octagon
// reads as a circle at 14px.
carbon!(STOP, "studio-stop", r#"<path fill="currentColor" d="M20.586 29h-9.172A2 2 0 0 1 10 28.414L3.586 22A2 2 0 0 1 3 20.586v-9.172A2 2 0 0 1 3.586 10L10 3.586A2 2 0 0 1 11.414 3h9.172A2 2 0 0 1 22 3.586L28.414 10A2 2 0 0 1 29 11.414v9.172A2 2 0 0 1 28.414 22L22 28.414a2 2 0 0 1-1.414.586M11.414 5L5 11.414v9.172L11.414 27h9.172L27 20.586v-9.172L20.586 5zM10 15h12v2H10z"/>"#);
carbon!(CLOSE, "carbon-close", r#"<path fill="currentColor" d="M17.414 16L24 9.414L22.586 8L16 14.586L9.414 8L8 9.414L14.586 16L8 22.586L9.414 24L16 17.414L22.586 24L24 22.586z"/>"#);
carbon!(CHEVRON_DOWN, "carbon-chevron-down", r#"<path fill="currentColor" d="M16 22L6 12l1.4-1.4l8.6 8.6l8.6-8.6L26 12z"/>"#);

carbon!(SCREEN, "carbon-screen", r#"<path fill="currentColor" d="M28 4H4a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h8v4H8v2h16v-2h-4v-4h8a2 2 0 0 0 2-2V6a2 2 0 0 0-2-2M18 28h-4v-4h4Zm10-6H4V6h24Z"/>"#);
carbon!(DOWNLOAD, "carbon-download", r#"<path fill="currentColor" d="M26 24v4H6v-4H4v4a2 2 0 0 0 2 2h20a2 2 0 0 0 2-2v-4Zm0-10l-1.41-1.41L17 20.17V2h-2v18.17l-7.59-7.58L6 14l10 10z"/>"#);
carbon!(RENEW, "carbon-renew", r#"<path fill="currentColor" d="M12 10H6.78A11 11 0 0 1 27 16h2A13 13 0 0 0 6 7.68V4H4v8h8Zm8 12h5.22A11 11 0 0 1 5 16H3a13 13 0 0 0 23 8.32V28h2v-8h-8Z"/>"#);
// Calendar and app icons, for Cue.
carbon!(VIDEO, "carbon-video", r#"<path fill="currentColor" d="M21 26H4a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h17a2 2 0 0 1 2 2v4.06l5.42-3.87A1 1 0 0 1 30 9v14a1 1 0 0 1-1.58.81L23 19.94V24a2 2 0 0 1-2 2M4 8v16h17v-6a1 1 0 0 1 1.58-.81L28 21.06V10.94l-5.42 3.87A1 1 0 0 1 21 14V8Z"/>"#);
carbon!(CALENDAR, "carbon-calendar", r#"<path fill="currentColor" d="M26 4h-4V2h-2v2h-8V2h-2v2H6c-1.1 0-2 .9-2 2v20c0 1.1.9 2 2 2h20c1.1 0 2-.9 2-2V6c0-1.1-.9-2-2-2m0 22H6V12h20zm0-16H6V6h4v2h2V6h8v2h2V6h4z"/>"#);
carbon!(LOCATION, "carbon-location", r#"<path fill="currentColor" d="M16 18a5 5 0 1 1 5-5a5.006 5.006 0 0 1-5 5m0-8a3 3 0 1 0 3 3a3.003 3.003 0 0 0-3-3"/><path fill="currentColor" d="m16 30l-8.436-9.949a35 35 0 0 1-.348-.451A10.9 10.9 0 0 1 5 13a11 11 0 0 1 22 0a10.9 10.9 0 0 1-2.215 6.597l-.001.003s-.3.394-.345.447ZM8.813 18.395s.233.308.286.374L16 26.908l6.91-8.15c.044-.055.278-.365.279-.366A8.9 8.9 0 0 0 25 13a9 9 0 1 0-18 0a8.9 8.9 0 0 0 1.813 5.395"/>"#);
carbon!(SETTINGS, "carbon-settings", r#"<path fill="currentColor" d="M27 16.76v-1.53l1.92-1.68A2 2 0 0 0 29.3 11l-2.36-4a2 2 0 0 0-1.73-1a2 2 0 0 0-.64.1l-2.43.82a11 11 0 0 0-1.31-.75l-.51-2.52a2 2 0 0 0-2-1.61h-4.68a2 2 0 0 0-2 1.61l-.51 2.52a11.5 11.5 0 0 0-1.32.75l-2.38-.86A2 2 0 0 0 6.79 6a2 2 0 0 0-1.73 1L2.7 11a2 2 0 0 0 .41 2.51L5 15.24v1.53l-1.89 1.68A2 2 0 0 0 2.7 21l2.36 4a2 2 0 0 0 1.73 1a2 2 0 0 0 .64-.1l2.43-.82a11 11 0 0 0 1.31.75l.51 2.52a2 2 0 0 0 2 1.61h4.72a2 2 0 0 0 2-1.61l.51-2.52a11.5 11.5 0 0 0 1.32-.75l2.42.82a2 2 0 0 0 .64.1a2 2 0 0 0 1.73-1l2.28-4a2 2 0 0 0-.41-2.51ZM25.21 24l-3.43-1.16a8.9 8.9 0 0 1-2.71 1.57L18.36 28h-4.72l-.71-3.55a9.4 9.4 0 0 1-2.7-1.57L6.79 24l-2.36-4l2.72-2.4a8.9 8.9 0 0 1 0-3.13L4.43 12l2.36-4l3.43 1.16a8.9 8.9 0 0 1 2.71-1.57L13.64 4h4.72l.71 3.55a9.4 9.4 0 0 1 2.7 1.57L25.21 8l2.36 4l-2.72 2.4a8.9 8.9 0 0 1 0 3.13L27.57 20Z"/><path fill="currentColor" d="M16 22a6 6 0 1 1 6-6a5.94 5.94 0 0 1-6 6m0-10a3.91 3.91 0 0 0-4 4a3.91 3.91 0 0 0 4 4a3.91 3.91 0 0 0 4-4a3.91 3.91 0 0 0-4-4"/>"#);
carbon!(TIME, "carbon-time", r#"<path fill="currentColor" d="M16 30a14 14 0 1 1 14-14a14 14 0 0 1-14 14m0-26a12 12 0 1 0 12 12A12 12 0 0 0 16 4"/><path fill="currentColor" d="M20.59 22L15 16.41V7h2v8.58l5 5.01z"/>"#);
carbon!(USERS, "carbon-user-multiple", r#"<path fill="currentColor" d="M30 30h-2v-5a5.006 5.006 0 0 0-5-5v-2a7.01 7.01 0 0 1 7 7Zm-8 0h-2v-5a5.006 5.006 0 0 0-5-5H9a5.006 5.006 0 0 0-5 5v5H2v-5a7.01 7.01 0 0 1 7-7h6a7.01 7.01 0 0 1 7 7ZM20 2v2a5 5 0 0 1 0 10v2a7 7 0 0 0 0-14m-8 2a5 5 0 1 1-5 5a5 5 0 0 1 5-5m0-2a7 7 0 1 0 7 7a7 7 0 0 0-7-7"/>"#);
carbon!(MORE, "carbon-overflow-menu-horizontal", r#"<circle cx="8" cy="16" r="2" fill="currentColor"/><circle cx="16" cy="16" r="2" fill="currentColor"/><circle cx="24" cy="16" r="2" fill="currentColor"/>"#);
carbon!(LAUNCH, "carbon-launch", r#"<path fill="currentColor" d="M26 28H6a2.003 2.003 0 0 1-2-2V6a2.003 2.003 0 0 1 2-2h10v2H6v20h20V16h2v10a2.003 2.003 0 0 1-2 2"/><path fill="currentColor" d="M20 2v2h6.586L18 12.586L19.414 14L28 5.414V12h2V2z"/>"#);
carbon!(TRASH, "carbon-trash-can", r#"<path fill="currentColor" d="M12 12h2v12h-2zm6 0h2v12h-2z"/><path fill="currentColor" d="M4 6v2h2v20a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2V8h2V6Zm4 22V8h16v20Zm4-26h8v2h-8z"/>"#);
carbon!(EDIT, "carbon-edit", r#"<path fill="currentColor" d="M2 26h28v2H2zM25.4 9c.8-.8.8-2 0-2.8l-3.6-3.6c-.8-.8-2-.8-2.8 0l-15 15V24h6.4zm-5-5L24 7.6l-3 3L17.4 7zM6 22v-3.6l10-10l3.6 3.6l-10 10z"/>"#);
// Session actions: sharing, pins, folders, replies.
carbon!(SHARE, "carbon-share", r#"<path fill="currentColor" d="M23 20a5 5 0 0 0-3.89 1.89l-7.31-4.57a4.46 4.46 0 0 0 0-2.64l7.31-4.57A5 5 0 1 0 18 7a4.8 4.8 0 0 0 .2 1.32l-7.31 4.57a5 5 0 1 0 0 6.22l7.31 4.57A4.8 4.8 0 0 0 18 25a5 5 0 1 0 5-5m0-16a3 3 0 1 1-3 3a3 3 0 0 1 3-3M7 19a3 3 0 1 1 3-3a3 3 0 0 1-3 3m16 9a3 3 0 1 1 3-3a3 3 0 0 1-3 3"/>"#);
carbon!(UNLINK, "carbon-unlink", r#"<path fill="currentColor" d="m3.584 5.002l1.414-1.414l3.416 3.414L7 8.417zm19.997 19.99l1.415-1.414l3.414 3.416l-1.414 1.414zM11 2h2v4h-2zm-9 9h4v2H2zm24 8h4v2h-4zm-7 7h2v4h-2zm-2.42-4.93l-3.71 3.72a4 4 0 1 1-5.66-5.66l3.72-3.72L9.51 14L5.8 17.72a6 6 0 0 0-.06 8.54A6 6 0 0 0 10 28a6.07 6.07 0 0 0 4.32-1.8L18 22.49Zm-1.17-10.14l3.72-3.72a4 4 0 1 1 5.66 5.66l-3.72 3.72L22.49 18l3.71-3.72a6 6 0 0 0 .06-8.54A6 6 0 0 0 22 4a6.07 6.07 0 0 0-4.32 1.8L14 9.51Z"/>"#);
carbon!(PIN, "carbon-pin", r#"<path fill="currentColor" d="M28.59 13.31L30 11.9L20 2l-1.31 1.42l1.18 1.18l-11.49 9.72l-1.72-1.71L5.25 14l5.66 5.68L2 28.58L3.41 30l8.91-8.91L18 26.75l1.39-1.42l-1.71-1.71l9.72-11.49ZM16.26 22.2L9.8 15.74L21.29 6L26 10.71Z"/>"#);
carbon!(FOLDER, "carbon-folder", r#"<path fill="currentColor" d="m11.17 6l3.42 3.41l.58.59H28v16H4V6zm0-2H4a2 2 0 0 0-2 2v20a2 2 0 0 0 2 2h24a2 2 0 0 0 2-2V10a2 2 0 0 0-2-2H16l-3.41-3.41A2 2 0 0 0 11.17 4"/>"#);
carbon!(FOLDER_ADD, "carbon-folder-add", r#"<path fill="currentColor" d="M26 20h-2v4h-4v2h4v4h2v-4h4v-2h-4z"/><path fill="currentColor" d="M28 8H16l-3.4-3.4c-.4-.4-.9-.6-1.4-.6H4c-1.1 0-2 .9-2 2v20c0 1.1.9 2 2 2h14v-2H4V6h7.2l3.4 3.4l.6.6H28v8h2v-8c0-1.1-.9-2-2-2"/>"#);
carbon!(SETTINGS_ADJUST, "carbon-settings-adjust", r#"<path fill="currentColor" d="M30 8h-4.1c-.5-2.3-2.5-4-4.9-4s-4.4 1.7-4.9 4H2v2h14.1c.5 2.3 2.5 4 4.9 4s4.4-1.7 4.9-4H30zm-9 4c-1.7 0-3-1.3-3-3s1.3-3 3-3s3 1.3 3 3s-1.3 3-3 3M2 24h4.1c.5 2.3 2.5 4 4.9 4s4.4-1.7 4.9-4H30v-2H15.9c-.5-2.3-2.5-4-4.9-4s-4.4 1.7-4.9 4H2zm9-4c1.7 0 3 1.3 3 3s-1.3 3-3 3s-3-1.3-3-3s1.3-3 3-3"/>"#);
carbon!(REPLY, "carbon-reply", r#"<path fill="currentColor" d="M28.88 30a1 1 0 0 1-.88-.5A15.19 15.19 0 0 0 15 22v6a1 1 0 0 1-.62.92a1 1 0 0 1-1.09-.21l-12-12a1 1 0 0 1 0-1.42l12-12a1 1 0 0 1 1.09-.21A1 1 0 0 1 15 4v6.11a17.19 17.19 0 0 1 15 17a16 16 0 0 1-.13 2a1 1 0 0 1-.79.86ZM14.5 20A17.62 17.62 0 0 1 28 26a15.31 15.31 0 0 0-14.09-14a1 1 0 0 1-.91-1V6.41L3.41 16L13 25.59V21a1 1 0 0 1 1-1h.54Z"/>"#);
carbon!(RESET, "carbon-reset", r#"<path fill="currentColor" d="M18 28A12 12 0 1 0 6 16v6.2l-3.6-3.6L1 20l6 6l6-6l-1.4-1.4L8 22.2V16a10 10 0 1 1 10 10Z"/>"#);
carbon!(HASHTAG, "carbon-hashtag", r#"<path fill="currentColor" d="M28 12v-2h-6V4h-2v6h-8V4h-2v6H4v2h6v8H4v2h6v6h2v-6h8v6h2v-6h6v-2h-6v-8Zm-8 8h-8v-8h8Z"/>"#);
carbon!(PACKAGE, "carbon-package", r#"<path fill="currentColor" d="M26 30H6a2 2 0 0 1-2-2V16a2 2 0 0 1 2-2h3v2H6v12h20V16h-3v-2h3a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2"/><path fill="currentColor" d="M13 20h6v2h-6zm7.59-11.41L17 12.17V2h-2v10.17l-3.59-3.58L10 10l6 6l6-6z"/>"#);
carbon!(BOT, "carbon-bot", r#"<path fill="currentColor" d="M18 10h2v2h-2zm-6 0h2v2h-2z"/><path fill="currentColor" d="M26 20h-5v-2h1a2 2 0 0 0 2-2v-4h2v-2h-2V8a2 2 0 0 0-2-2h-2V2h-2v4h-4V2h-2v4h-2a2 2 0 0 0-2 2v2H6v2h2v4a2 2 0 0 0 2 2h1v2H6a2 2 0 0 0-2 2v8h2v-8h20v8h2v-8a2 2 0 0 0-2-2M10 8h12v8H10Zm3 10h6v2h-6Z"/>"#);
// Source control.
carbon!(BRANCH, "carbon-branch", r#"<path fill="currentColor" d="M20 6c0 1.859 1.28 3.41 3 3.858V14c0 1.654-1.346 3-3 3h-8c-1.13 0-2.162.391-3 1.026V9.858c1.72-.447 3-2 3-3.858c0-2.206-1.794-4-4-4S4 3.794 4 6c0 1.859 1.28 3.41 3 3.858v12.284c-1.72.447-3 2-3 3.858c0 2.206 1.794 4 4 4s4-1.794 4-4c0-1.858-1.28-3.41-3-3.858V22c0-1.654 1.346-3 3-3h8c2.757 0 5-2.243 5-5V9.858c1.72-.447 3-2 3-3.858c0-2.206-1.794-4-4-4s-4 1.794-4 4M6 6c0-1.102.897-2 2-2s2 .898 2 2c0 1.103-.897 2-2 2s-2-.897-2-2m4 20c0 1.103-.897 2-2 2s-2-.897-2-2s.897-2 2-2s2 .897 2 2M26 6c0 1.103-.897 2-2 2s-2-.897-2-2s.898-2 2-2s2 .898 2 2"/>"#);
carbon!(COMMIT, "carbon-commit", r#"<path fill="currentColor" d="M30 15h-8.09a5.993 5.993 0 0 0-11.82 0H2v2h8.09a5.993 5.993 0 0 0 11.82 0H30Zm-14 5a4 4 0 1 1 4-4a4.005 4.005 0 0 1-4 4"/>"#);
carbon!(MERGE, "carbon-merge", r#"<path fill="currentColor" d="M24 13c-1.858 0-3.41 1.28-3.858 3H14c-2.757 0-5-2.243-5-5V9.858c1.72-.447 3-2 3-3.858c0-2.206-1.794-4-4-4S4 3.794 4 6c0 1.858 1.28 3.41 3 3.858v12.284c-1.72.447-3 2-3 3.858c0 2.206 1.794 4 4 4s4-1.794 4-4c0-1.858-1.28-3.411-3-3.858V15.89A6.98 6.98 0 0 0 14 18h6.142c.447 1.72 2 3 3.858 3c2.206 0 4-1.794 4-4s-1.794-4-4-4M10 26c0 1.103-.897 2-2 2s-2-.897-2-2s.897-2 2-2s2 .898 2 2M6 6c0-1.103.897-2 2-2s2 .897 2 2s-.897 2-2 2s-2-.897-2-2m18 13c-1.103 0-2-.897-2-2s.897-2 2-2s2 .898 2 2s-.897 2-2 2"/>"#);
carbon!(FORK, "carbon-fork", r#"<path fill="currentColor" d="M20 6c0 1.858 1.28 3.41 3 3.858V15H9V9.858c1.72-.447 3-2 3-3.858c0-2.206-1.794-4-4-4S4 3.794 4 6c0 1.858 1.28 3.41 3 3.858V15c0 1.103.897 2 2 2h6v5.142c-1.72.447-3 2-3 3.858c0 2.206 1.794 4 4 4s4-1.794 4-4c0-1.858-1.28-3.41-3-3.858V17h6c1.103 0 2-.897 2-2V9.858c1.72-.447 3-2 3-3.858c0-2.206-1.794-4-4-4s-4 1.794-4 4M6 6c0-1.103.897-2 2-2s2 .897 2 2s-.897 2-2 2s-2-.897-2-2m12 20c0 1.103-.897 2-2 2s-2-.897-2-2s.897-2 2-2s2 .897 2 2m8-20c0 1.103-.897 2-2 2s-2-.897-2-2s.897-2 2-2s2 .897 2 2"/>"#);
carbon!(PULL_REQUEST, "carbon-pull-request", r#"<path fill="currentColor" d="M25 22.142V9c0-2.206-1.794-4-4-4h-4.172l2.586-2.586L18 1l-5 5l5 5l1.414-1.414L16.828 7H21c1.103 0 2 .898 2 2v13.142c-1.72.447-3 2-3 3.858c0 2.206 1.794 4 4 4s4-1.794 4-4c0-1.858-1.28-3.41-3-3.858M24 28c-1.103 0-2-.897-2-2s.897-2 2-2s2 .898 2 2s-.897 2-2 2M4 6c0 1.858 1.28 3.41 3 3.858v12.284c-1.72.447-3 2-3 3.858c0 2.206 1.794 4 4 4s4-1.794 4-4c0-1.859-1.28-3.41-3-3.858V9.858c1.72-.447 3-2 3-3.858c0-2.206-1.794-4-4-4S4 3.794 4 6m6 20c0 1.103-.897 2-2 2s-2-.897-2-2s.897-2 2-2s2 .898 2 2m0-20c0 1.103-.897 2-2 2s-2-.897-2-2s.897-2 2-2s2 .897 2 2"/>"#);
// A pull request still a draft: Carbon's pull request with its merge line dashed, as GitHub draws one.
carbon!(PULL_REQUEST_DRAFT, "studio-pull-request-draft", r#"<path fill="currentColor" d="M4 6c0 1.858 1.28 3.41 3 3.858v12.284c-1.72.447-3 2-3 3.858c0 2.206 1.794 4 4 4s4-1.794 4-4c0-1.859-1.28-3.41-3-3.858V9.858c1.72-.447 3-2 3-3.858c0-2.206-1.794-4-4-4S4 3.794 4 6m6 20c0 1.103-.897 2-2 2s-2-.897-2-2s.897-2 2-2s2 .898 2 2m0-20c0 1.103-.897 2-2 2s-2-.897-2-2s.897-2 2-2s2 .897 2 2M24 22c-2.206 0-4 1.794-4 4s1.794 4 4 4s4-1.794 4-4s-1.794-4-4-4m0 6c-1.103 0-2-.897-2-2s.897-2 2-2s2 .898 2 2s-.897 2-2 2M23 15h2v4h-2zm0-7h2v4h-2z"/>"#);
// A pull request closed unmerged: Carbon's pull request with a cross where its merge line went, as GitHub draws one.
carbon!(PULL_REQUEST_CLOSED, "studio-pull-request-closed", r#"<path fill="currentColor" d="M4 6c0 1.858 1.28 3.41 3 3.858v12.284c-1.72.447-3 2-3 3.858c0 2.206 1.794 4 4 4s4-1.794 4-4c0-1.859-1.28-3.41-3-3.858V9.858c1.72-.447 3-2 3-3.858c0-2.206-1.794-4-4-4S4 3.794 4 6m6 20c0 1.103-.897 2-2 2s-2-.897-2-2s.897-2 2-2s2 .898 2 2m0-20c0 1.103-.897 2-2 2s-2-.897-2-2s.897-2 2-2s2 .897 2 2M24 22c-2.206 0-4 1.794-4 4s1.794 4 4 4s4-1.794 4-4s-1.794-4-4-4m0 6c-1.103 0-2-.897-2-2s.897-2 2-2s2 .898 2 2s-.897 2-2 2M23 13h2v9h-2zM21.4 2L20 3.4L22.6 6L20 8.6L21.4 10L24 7.4L26.6 10L28 8.6L25.4 6L28 3.4L26.6 2L24 4.6z"/>"#);
carbon!(COMPARE, "carbon-compare", r#"<path fill="currentColor" d="M28 6H18V4a2 2 0 0 0-2-2H4a2 2 0 0 0-2 2v20a2 2 0 0 0 2 2h10v2a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2M4 15h6.17l-2.58 2.59L9 19l5-5l-5-5l-1.41 1.41L10.17 13H4V4h12v20H4Zm12 13v-2a2 2 0 0 0 2-2V8h10v9h-6.17l2.58-2.59L23 13l-5 5l5 5l1.41-1.41L21.83 19H28v9Z"/>"#);
carbon!(FILE_DIFF, "carbon-file-diff", r#"<path fill="currentColor" d="M29 30h-8v-2h8zm-11 0H8c-1.103 0-2-.897-2-2V4c0-1.103.897-2 2-2h10a1 1 0 0 1 .707.293l7 7A1 1 0 0 1 26 10v6h-2v-4h-6c-1.103 0-2-.897-2-2V4H8v24h10zm0-25.586V10h5.586zM26 26h-2v-3h-3v-2h3v-3h2v3h3v2h-3z"/>"#);
carbon!(GIT_REPO, "carbon-git-repo", r#"<path fill="currentColor" d="M27 2H8C5.79 2 4 3.79 4 6v17c0 2.21 1.79 4 4 4h1v-2H8c-1.1 0-2-.9-2-2s.9-2 2-2h18v4h-8v2h9c.55 0 1-.45 1-1V3c0-.55-.45-1-1-1m-1 17H8c-.73 0-1.41.2-2 .54V6c0-1.1.9-2 2-2h18zm-15 4h5v7l-2.5-2l-2.5 2z"/>"#);
carbon!(REPO_SOURCE_CODE, "carbon-repo-source-code", r#"<path fill="currentColor" d="m23.6 21.4l3.6 3.6l-3.6 3.6L25 30l5-5l-5-5zm-3.2 0L16.8 25l3.6 3.6L19 30l-5-5l5-5z"/><path fill="currentColor" d="M28 8H16l-3.4-3.4c-.4-.4-.9-.6-1.4-.6H4c-1.1 0-2 .9-2 2v20c0 1.1.9 2 2 2h7v-2H4V6h7.2l3.4 3.4l.6.6H28v8h2v-8c0-1.1-.9-2-2-2"/>"#);
carbon!(TAG, "carbon-tag", r#"<path fill="currentColor" d="M10 14a4 4 0 1 1 4-4a4.005 4.005 0 0 1-4 4m0-6a2 2 0 1 0 1.998 2.004A2 2 0 0 0 10 8"/><path fill="currentColor" d="M16.644 29.415L2.586 15.355A2 2 0 0 1 2 13.942V4a2 2 0 0 1 2-2h9.941a2 2 0 0 1 1.414.586l14.06 14.058a2 2 0 0 1 0 2.828l-9.943 9.943a2 2 0 0 1-2.828 0M4 4v9.942L18.058 28L28 18.058L13.942 4Z"/>"#);
carbon!(VERSION, "carbon-version", r#"<path fill="currentColor" d="M16 2v2h10v15h2V4a2 2 0 0 0-2-2Z"/><path fill="currentColor" d="M11 7v2h10v15h2V9a2 2 0 0 0-2-2Z"/><path fill="currentColor" d="M6 12h10a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V14a2 2 0 0 1 2-2m10 2l-10-.001V28h10Z"/>"#);
carbon!(HISTORY, "carbon-history", r#"<path fill="currentColor" d="m18.312 29.81l-.329-1.973A11.954 11.954 0 0 0 28 16c0-6.617-5.383-12-12-12S4 9.383 4 16H2C2 8.28 8.28 2 16 2s14 6.28 14 14a13.95 13.95 0 0 1-11.688 13.81m-4.758-.024a13.9 13.9 0 0 1-4.577-1.672l1.004-1.73a11.9 11.9 0 0 0 3.92 1.433zM5.293 25.02a14 14 0 0 1-2.435-4.184l1.877-.691a12 12 0 0 0 2.087 3.586zm15.266-3.047L15 16.414V7h2v8.586l4.973 4.973z"/>"#);
carbon!(UNDO, "carbon-undo", r#"<path fill="currentColor" d="M20 10H7.815l3.587-3.586L10 5l-6 6l6 6l1.402-1.415L7.818 12H20a6 6 0 0 1 0 12h-8v2h8a8 8 0 0 0 0-16"/>"#);
carbon!(REDO, "carbon-redo", r#"<path fill="currentColor" d="M12 10h12.185l-3.587-3.586L22 5l6 6l-6 6l-1.402-1.415L24.182 12H12a6 6 0 0 0 0 12h8v2h-8a8 8 0 0 1 0-16"/>"#);
carbon!(CODE, "carbon-code", r#"<path fill="currentColor" d="m31 16l-7 7l-1.41-1.41L28.17 16l-5.58-5.59L24 9zM1 16l7-7l1.41 1.41L3.83 16l5.58 5.59L8 23zm11.42 9.484L17.64 6l1.932.517L14.352 26z"/>"#);
carbon!(TERMINAL, "carbon-terminal", r#"<path fill="currentColor" d="M26 4.01H6a2 2 0 0 0-2 2v20a2 2 0 0 0 2 2h20a2 2 0 0 0 2-2v-20a2 2 0 0 0-2-2m0 2v4H6v-4Zm-20 20v-14h20v14Z"/><path fill="currentColor" d="m10.76 16.18l2.82 2.83l-2.82 2.83l1.41 1.41l4.24-4.24l-4.24-4.24z"/>"#);
carbon!(LOGO_GIT, "carbon-logo-git", r#"<path fill="currentColor" d="M29.524 14.802L17.202 2.524a1.76 1.76 0 0 0-2.504 0L12.193 5.02L15.4 8.214c.801-.3 1.603 0 2.204.499c.6.599.801 1.398.5 2.196l3.106 3.095c.802-.3 1.603 0 2.204.499c.802.798.802 2.196 0 2.994c-.801.799-2.204.799-3.005 0a2.17 2.17 0 0 1-.501-2.296l-2.905-2.894v7.586c1.102.5 1.502 1.797 1.001 2.895c-.1.2-.2.4-.4.599c-.802.799-2.204.799-3.006 0s-.801-2.196 0-2.995c.2-.2.401-.4.702-.499v-7.686c-.3-.1-.501-.3-.702-.5a2.17 2.17 0 0 1-.5-2.295L10.89 6.218l-8.415 8.484c-.701.7-.701 1.797 0 2.596l12.222 12.178a1.76 1.76 0 0 0 2.504 0l12.222-12.178c.701-.7.701-1.797 0-2.596"/>"#);
carbon!(LOGO_GITHUB, "carbon-logo-github", r#"<path fill="currentColor" fill-rule="evenodd" d="M16 2a14 14 0 0 0-4.43 27.28c.7.13 1-.3 1-.67v-2.38c-3.89.84-4.71-1.88-4.71-1.88a3.7 3.7 0 0 0-1.62-2.05c-1.27-.86.1-.85.1-.85a2.94 2.94 0 0 1 2.14 1.45a3 3 0 0 0 4.08 1.16a2.93 2.93 0 0 1 .88-1.87c-3.1-.36-6.37-1.56-6.37-6.92a5.4 5.4 0 0 1 1.44-3.76a5 5 0 0 1 .14-3.7s1.17-.38 3.85 1.43a13.3 13.3 0 0 1 7 0c2.67-1.81 3.84-1.43 3.84-1.43a5 5 0 0 1 .14 3.7a5.4 5.4 0 0 1 1.44 3.76c0 5.38-3.27 6.56-6.39 6.91a3.33 3.33 0 0 1 .95 2.59v3.84c0 .46.25.81 1 .67A14 14 0 0 0 16 2"/>"#);

// For the composer's commands: the stash, files and sessions named with @, the next row, sending
// later, a plugin's commands.
carbon!(BOOKMARK, "carbon-bookmark", r#"<path fill="currentColor" d="M24 4v22.75l-7.1-3.59l-.9-.45l-.9.45L8 26.75V4zm0-2H8a2 2 0 0 0-2 2v26l10-5l10 5V4a2 2 0 0 0-2-2"/>"#);
carbon!(DOCUMENT, "carbon-document", r#"<path fill="currentColor" d="m25.7 9.3l-7-7c-.2-.2-.4-.3-.7-.3H8c-1.1 0-2 .9-2 2v24c0 1.1.9 2 2 2h16c1.1 0 2-.9 2-2V10c0-.3-.1-.5-.3-.7M18 4.4l5.6 5.6H18zM24 28H8V4h8v6c0 1.1.9 2 2 2h6z"/><path fill="currentColor" d="M10 22h12v2H10zm0-6h12v2H10z"/>"#);
carbon!(CHAT, "carbon-chat", r#"<path fill="currentColor" d="M17.74 30L16 29l4-7h6a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v12a2 2 0 0 0 2 2h9v2H6a4 4 0 0 1-4-4V8a4 4 0 0 1 4-4h20a4 4 0 0 1 4 4v12a4 4 0 0 1-4 4h-4.84Z"/><path fill="currentColor" d="M8 10h16v2H8zm0 6h10v2H8z"/>"#);
carbon!(LIST, "carbon-list", r#"<path fill="currentColor" d="M10 6h18v2H10zm0 18h18v2H10zm0-9h18v2H10zm-6 0h2v2H4zm0-9h2v2H4zm0 18h2v2H4z"/>"#);
carbon!(ARROW_DOWN, "carbon-arrow-down", r#"<path fill="currentColor" d="M24.59 16.59L17 24.17V4h-2v20.17l-7.59-7.58L6 18l10 10l10-10z"/>"#);
carbon!(PLUG, "carbon-plug", r#"<path fill="currentColor" d="M22 8h-1V2h-2v6h-6V2h-2v6h-1a2 2 0 0 0-2 2v6a8.01 8.01 0 0 0 7 7.93V30h2v-6.07A8.01 8.01 0 0 0 24 16v-6a2 2 0 0 0-2-2m0 8a6 6 0 0 1-12 0v-6h12Z"/>"#);
carbon!(LIST_CHECKED, "carbon-list-checked", r#"<path fill="currentColor" d="M16 22h14v2H16zm-2-2.6L12.6 18L6 24.6L3.4 22L2 23.4l4 4zM16 8h14v2H16zm-2-2.6L12.6 4L6 10.6L3.4 8L2 9.4l4 4z"/>"#);
carbon!(ACTIVITY, "carbon-activity", r#"<path fill="currentColor" d="M12 29a1 1 0 0 1-.92-.62L6.33 17H2v-2h5a1 1 0 0 1 .92.62L12 25.28l8.06-21.63A1 1 0 0 1 21 3a1 1 0 0 1 .93.68L25.72 15H30v2h-5a1 1 0 0 1-.95-.68L21 7l-8.06 21.35A1 1 0 0 1 12 29"/>"#);
carbon!(TIMER, "carbon-timer", r#"<path fill="currentColor" d="M15 11h2v9h-2zm-2-9h6v2h-6z"/><path fill="currentColor" d="m28 9l-1.42-1.41l-2.25 2.25a10.94 10.94 0 1 0 1.18 1.65ZM16 26a9 9 0 1 1 9-9a9 9 0 0 1-9 9"/>"#);
carbon!(ARROW_UP_RIGHT, "carbon-arrow-up-right", r#"<path fill="currentColor" d="M10 6v2h12.59L6 24.59L7.41 26L24 9.41V22h2V6z"/>"#);
carbon!(ATTACHMENT, "carbon-attachment", r#"<path fill="currentColor" d="m28.1 18.9l-15-15c-2.5-2.6-6.6-2.6-9.2-.1s-2.6 6.7 0 9.2l.1.1L6.8 16l1.4-1.4l-2.9-2.9c-1.7-1.7-1.7-4.6 0-6.3s4.6-1.8 6.3-.1l.1.1l14.9 14.9c1.8 1.7 1.8 4.6.1 6.3c-1.7 1.8-4.6 1.8-6.3.1l-.1-.1l-7.4-7.4c-1-1-.9-2.6 0-3.5c1-.9 2.5-.9 3.5 0l4.1 4.1l1.4-1.4l-4.2-4.2c-1.8-1.7-4.6-1.6-6.3.2c-1.6 1.7-1.6 4.4 0 6.2l7.5 7.5c2.5 2.6 6.6 2.6 9.2.1s2.6-6.7 0-9.3c0 .1 0 0 0 0"/>"#);
// The cold cache's mark: the web's snowflake (Lucide's, ISC), drawn on the 32 grid at Carbon's line
// weight so it sits with the rest.
carbon!(SNOWFLAKE, "foundry-snowflake", r#"<g fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" transform="scale(1.3333)"><path d="m10 20-1.25-2.5L6 18M10 4 8.75 6.5 6 6m8 14 1.25-2.5L18 18M14 4l1.25 2.5L18 6m-1 15-3-6h-4m7-12-3 6 1.5 3M2 12h6.5L10 9m10 1-1.5 2 1.5 2m2-2h-6.5L14 15M4 10l1.5 2L4 14m3 7 3-6-1.5-3M7 3l3 6h4"/></g>"#);

carbon!(QUOTES, "carbon-quotes", r#"<path fill="currentColor" d="M12 15H6.11A9 9 0 0 1 10 8.86l1.79-1.2L10.69 6L8.9 7.2A11 11 0 0 0 4 16.35V23a2 2 0 0 0 2 2h6a2 2 0 0 0 2-2v-6a2 2 0 0 0-2-2m14 0h-5.89A9 9 0 0 1 24 8.86l1.79-1.2L24.7 6l-1.8 1.2a11 11 0 0 0-4.9 9.15V23a2 2 0 0 0 2 2h6a2 2 0 0 0 2-2v-6a2 2 0 0 0-2-2"/>"#);

// Settings, pairing, the lightbox and reporting a glitch.
carbon!(CHEVRON_UP, "carbon-chevron-up", r#"<path fill="currentColor" d="m16 10l10 10l-1.4 1.4l-8.6-8.6l-8.6 8.6L6 20z"/>"#);
carbon!(CHEVRON_LEFT, "carbon-chevron-left", r#"<path fill="currentColor" d="M10 16L20 6l1.4 1.4l-8.6 8.6l8.6 8.6L20 26z"/>"#);
carbon!(CHEVRON_RIGHT, "carbon-chevron-right", r#"<path fill="currentColor" d="M22 16L12 26l-1.4-1.4l8.6-8.6l-8.6-8.6L12 6z"/>"#);
carbon!(BELL, "carbon-notification", r#"<path fill="currentColor" d="M28.707 19.293L26 16.586V13a10.014 10.014 0 0 0-9-9.95V1h-2v2.05A10.014 10.014 0 0 0 6 13v3.586l-2.707 2.707A1 1 0 0 0 3 20v3a1 1 0 0 0 1 1h7v.777a5.15 5.15 0 0 0 4.5 5.199A5.006 5.006 0 0 0 21 25v-1h7a1 1 0 0 0 1-1v-3a1 1 0 0 0-.293-.707M19 25a3 3 0 0 1-6 0v-1h6Zm8-3H5v-1.586l2.707-2.707A1 1 0 0 0 8 17v-4a8 8 0 0 1 16 0v4a1 1 0 0 0 .293.707L27 20.414Z"/>"#);
carbon!(PALETTE, "carbon-color-palette", r#"<circle cx="10" cy="12" r="2" fill="currentColor"/><circle cx="16" cy="9" r="2" fill="currentColor"/><circle cx="22" cy="12" r="2" fill="currentColor"/><circle cx="23" cy="18" r="2" fill="currentColor"/><circle cx="19" cy="23" r="2" fill="currentColor"/><path fill="currentColor" d="M16.54 2A14 14 0 0 0 2 16a4.82 4.82 0 0 0 6.09 4.65l1.12-.31a3 3 0 0 1 3.79 2.9V27a3 3 0 0 0 3 3a14 14 0 0 0 14-14.54A14.05 14.05 0 0 0 16.54 2m8.11 22.31A11.93 11.93 0 0 1 16 28a1 1 0 0 1-1-1v-3.76a5 5 0 0 0-5-5a5 5 0 0 0-1.33.18l-1.12.31A2.82 2.82 0 0 1 4 16A12 12 0 0 1 16.47 4A12.18 12.18 0 0 1 28 15.53a11.9 11.9 0 0 1-3.35 8.79Z"/>"#);
carbon!(LOGIN, "carbon-login", r#"<path fill="currentColor" d="M26 30H14a2 2 0 0 1-2-2v-3h2v3h12V4H14v3h-2V4a2 2 0 0 1 2-2h12a2 2 0 0 1 2 2v24a2 2 0 0 1-2 2"/><path fill="currentColor" d="M14.59 20.59L18.17 17H4v-2h14.17l-3.58-3.59L16 10l6 6l-6 6z"/>"#);
carbon!(ZOOM_IN, "carbon-zoom-in", r#"<path fill="currentColor" d="M18 12h-4V8h-2v4H8v2h4v4h2v-4h4z"/><path fill="currentColor" d="M21.448 20A10.86 10.86 0 0 0 24 13a11 11 0 1 0-11 11a10.86 10.86 0 0 0 7-2.552L27.586 29L29 27.586ZM13 22a9 9 0 1 1 9-9a9.01 9.01 0 0 1-9 9"/>"#);
carbon!(ZOOM_OUT, "carbon-zoom-out", r#"<path fill="currentColor" d="M8 12h10v2H8z"/><path fill="currentColor" d="M21.448 20A10.86 10.86 0 0 0 24 13a11 11 0 1 0-11 11a10.86 10.86 0 0 0 7-2.552L27.586 29L29 27.586ZM13 22a9 9 0 1 1 9-9a9.01 9.01 0 0 1-9 9"/>"#);
carbon!(BUG, "carbon-debug", r#"<path fill="currentColor" d="m29.83 20l.34-2l-5.17-.85v-4.38l5.06-1.36l-.51-1.93l-4.83 1.29A9 9 0 0 0 20 5V2h-2v2.23a8.8 8.8 0 0 0-4 0V2h-2v3a9 9 0 0 0-4.71 5.82L2.46 9.48L2 11.41l5 1.36v4.38L1.84 18l.32 2L7 19.18a8.9 8.9 0 0 0 .82 3.57l-4.53 4.54l1.42 1.42l4.19-4.2a9 9 0 0 0 14.2 0l4.19 4.2l1.42-1.42l-4.54-4.54a8.9 8.9 0 0 0 .83-3.57ZM15 25.92A7 7 0 0 1 9 19v-6h6ZM9.29 11a7 7 0 0 1 13.42 0ZM23 19a7 7 0 0 1-6 6.92V13h6Z"/>"#);
carbon!(CROSSHAIR, "carbon-center-circle", r#"<path fill="currentColor" d="M30 15h-2.05A12.01 12.01 0 0 0 17 4.05V2h-2v2.05A12.01 12.01 0 0 0 4.05 15H2v2h2.05A12.01 12.01 0 0 0 15 27.95V30h2v-2.05A12.01 12.01 0 0 0 27.95 17H30ZM17 25.95V22h-2v3.95A10.02 10.02 0 0 1 6.05 17H10v-2H6.05A10.02 10.02 0 0 1 15 6.05V10h2V6.05A10.02 10.02 0 0 1 25.95 15H22v2h3.95A10.02 10.02 0 0 1 17 25.95"/>"#);
carbon!(USER_ADD, "carbon-user-follow", r#"<path fill="currentColor" d="M32 14h-4v-4h-2v4h-4v2h4v4h2v-4h4zM12 4a5 5 0 1 1-5 5a5 5 0 0 1 5-5m0-2a7 7 0 1 0 7 7a7 7 0 0 0-7-7m10 28h-2v-5a5 5 0 0 0-5-5H9a5 5 0 0 0-5 5v5H2v-5a7 7 0 0 1 7-7h6a7 7 0 0 1 7 7Z"/>"#);
carbon!(SHOW_PANEL, "carbon-side-panel-open", r#"<path fill="currentColor" d="M28 4H4c-1.1 0-2 .9-2 2v20c0 1.1.9 2 2 2h24c1.1 0 2-.9 2-2V6c0-1.1-.9-2-2-2M10 26H4V6h6zm18 0H12v-9h10.2l-3.6 3.6L20 22l6-6l-6-6l-1.4 1.4l3.6 3.6H12V6h16z"/>"#);
carbon!(KEY, "carbon-password", r#"<path fill="currentColor" d="M21 2a8.998 8.998 0 0 0-8.612 11.612L2 24v6h6l10.388-10.388A9 9 0 1 0 21 2m0 16a7 7 0 0 1-2.032-.302l-1.147-.348l-.847.847l-3.181 3.181L12.414 20L11 21.414l1.379 1.379l-1.586 1.586L9.414 23L8 24.414l1.379 1.379L7.172 28H4v-3.172l9.802-9.802l.848-.847l-.348-1.147A7 7 0 1 1 21 18"/><circle cx="22" cy="10" r="2" fill="currentColor"/>"#);
carbon!(PHONE, "carbon-mobile", r#"<path fill="currentColor" d="M22 4H10a2 2 0 0 0-2 2v22a2 2 0 0 0 2 2h12a2.003 2.003 0 0 0 2-2V6a2 2 0 0 0-2-2m0 2v2H10V6ZM10 28V10h12v18Z"/>"#);
carbon!(VIEW, "carbon-view", r#"<path fill="currentColor" d="M30.94 15.66A16.69 16.69 0 0 0 16 5A16.69 16.69 0 0 0 1.06 15.66a1 1 0 0 0 0 .68A16.69 16.69 0 0 0 16 27a16.69 16.69 0 0 0 14.94-10.66a1 1 0 0 0 0-.68M16 25c-5.3 0-10.9-3.93-12.93-9C5.1 10.93 10.7 7 16 7s10.9 3.93 12.93 9C26.9 21.07 21.3 25 16 25"/><path fill="currentColor" d="M16 10a6 6 0 1 0 6 6a6 6 0 0 0-6-6m0 10a4 4 0 1 1 4-4a4 4 0 0 1-4 4"/>"#);

carbon!(BROOM, "carbon-clean", r#"<path fill="currentColor" d="M26 20h-6v-2h6zm4 8h-6v-2h6zm-2-4h-6v-2h6z"/><path fill="currentColor" d="M17.003 20a4.9 4.9 0 0 0-2.404-4.173L22 3l-1.73-1l-7.577 13.126a5.7 5.7 0 0 0-5.243 1.503C3.706 20.24 3.996 28.682 4.01 29.04a1 1 0 0 0 1 .96h14.991a1 1 0 0 0 .6-1.8c-3.54-2.656-3.598-8.146-3.598-8.2m-5.073-3.003A3.11 3.11 0 0 1 15.004 20c0 .038.002.208.017.469l-5.9-2.624a3.8 3.8 0 0 1 2.809-.848M15.45 28A5.2 5.2 0 0 1 14 25h-2a6.5 6.5 0 0 0 .968 3h-2.223A16.6 16.6 0 0 1 10 24H8a17.3 17.3 0 0 0 .665 4H6c.031-1.836.29-5.892 1.803-8.553l7.533 3.35A13 13 0 0 0 17.596 28Z"/>"#);
// Not Carbon's: its clock, drawn smaller and lower, with two z's rising off it, on Carbon's grid
// and stroke, for putting something off.
carbon!(SNOOZE, "foundry-snooze", r#"<path fill="currentColor" d="M13 31a12 12 0 1 1 12-12a12 12 0 0 1-12 12m0-22a10 10 0 1 0 10 10a10 10 0 0 0-10-10"/><path fill="currentColor" d="M12 12h2v6.6l4.2 4.2l-1.4 1.4L12 19.4z"/><path fill="currentColor" d="M18 3h5v2l-2.6 2H23v2h-5V7l2.6-2H18z"/><path fill="currentColor" d="M25 0h7v2.2l-4.2 3.6H32V8h-7V5.8l4.2-3.6H25z"/>"#);
/// Every icon, by name, for the Studio.
pub static ALL: [(&str, &Icon); 75] = [
    ("home", &HOME),
    ("layers", &LAYERS),
    ("cube", &CUBE),
    ("search", &SEARCH),
    ("arrow-right", &ARROW_RIGHT),
    ("arrow-left", &ARROW_LEFT),
    ("arrow-up", &ARROW_UP),
    ("copy", &COPY),
    ("link", &LINK),
    ("checkmark", &CHECKMARK),
    ("return", &RETURN),
    ("play", &PLAY),
    ("pause", &PAUSE),
    ("locked", &LOCKED),
    ("unlocked", &UNLOCKED),
    ("subtract", &SUBTRACT),
    ("add", &ADD),
    ("stop", &STOP),
    ("close", &CLOSE),
    ("chevron-down", &CHEVRON_DOWN),
    ("screen", &SCREEN),
    ("download", &DOWNLOAD),
    ("renew", &RENEW),
    ("video", &VIDEO),
    ("calendar", &CALENDAR),
    ("location", &LOCATION),
    ("settings", &SETTINGS),
    ("time", &TIME),
    ("snooze", &SNOOZE),
    ("broom", &BROOM),
    ("user", &USER),
    ("user-multiple", &USERS),
    ("more", &MORE),
    ("launch", &LAUNCH),
    ("trash-can", &TRASH),
    ("edit", &EDIT),
    ("share", &SHARE),
    ("unlink", &UNLINK),
    ("pin", &PIN),
    ("folder", &FOLDER),
    ("folder-add", &FOLDER_ADD),
    ("settings-adjust", &SETTINGS_ADJUST),
    ("reply", &REPLY),
    ("reset", &RESET),
    ("hashtag", &HASHTAG),
    ("package", &PACKAGE),
    ("bot", &BOT),
    ("bookmark", &BOOKMARK),
    ("document", &DOCUMENT),
    ("chat", &CHAT),
    ("list", &LIST),
    ("arrow-down", &ARROW_DOWN),
    ("plug", &PLUG),
    ("list-checked", &LIST_CHECKED),
    ("activity", &ACTIVITY),
    ("timer", &TIMER),
    ("arrow-up-right", &ARROW_UP_RIGHT),
    ("attachment", &ATTACHMENT),
    ("snowflake", &SNOWFLAKE),
    ("quotes", &QUOTES),
    ("chevron-up", &CHEVRON_UP),
    ("chevron-left", &CHEVRON_LEFT),
    ("chevron-right", &CHEVRON_RIGHT),
    ("notification", &BELL),
    ("color-palette", &PALETTE),
    ("login", &LOGIN),
    ("zoom-in", &ZOOM_IN),
    ("zoom-out", &ZOOM_OUT),
    ("debug", &BUG),
    ("center-circle", &CROSSHAIR),
    ("user-follow", &USER_ADD),
    ("side-panel-open", &SHOW_PANEL),
    ("password", &KEY),
    ("mobile", &PHONE),
    ("view", &VIEW),
];

/// The source-control icons, by name, for the Studio.
pub static GIT: [(&str, &Icon); 20] = [
    ("branch", &BRANCH),
    ("commit", &COMMIT),
    ("merge", &MERGE),
    ("fork", &FORK),
    ("pull-request", &PULL_REQUEST),
    ("pull-request-draft", &PULL_REQUEST_DRAFT),
    ("pull-request-closed", &PULL_REQUEST_CLOSED),
    ("compare", &COMPARE),
    ("file-diff", &FILE_DIFF),
    ("git-repo", &GIT_REPO),
    ("repo-source-code", &REPO_SOURCE_CODE),
    ("tag", &TAG),
    ("version", &VERSION),
    ("history", &HISTORY),
    ("undo", &UNDO),
    ("redo", &REDO),
    ("code", &CODE),
    ("terminal", &TERMINAL),
    ("logo-git", &LOGO_GIT),
    ("logo-github", &LOGO_GITHUB),
];
