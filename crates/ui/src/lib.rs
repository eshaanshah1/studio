//! The shared UI for every app: components built on Rune, each with a story the Studio shows.
//! Tokens and components land here one at a time, as they are decided.

#![forbid(unsafe_code)]

pub mod color;
pub mod components;
pub mod icons;
pub mod kit;
pub mod live;
pub mod motion;
pub mod radius;
pub mod space;
pub mod stories;
pub mod story;
pub mod text;
pub mod views;

/// Every story in the library, in sidebar order. A new component adds its story here.
pub fn stories() -> Vec<story::Story> {
    stories::all()
}
