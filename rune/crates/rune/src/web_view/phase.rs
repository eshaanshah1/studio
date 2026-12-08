//! One page's life in a window's host: whether it has a view, whether that view shows through
//! the hole, and parking it as a snapshot. A state machine, so the host only performs what it
//! returns; and which pages to park when a window holds more than it keeps live.
#![cfg_attr(not(any(test, target_os = "macos")), allow(dead_code))]

use crate::machine::Effects;

/// A page's view in one window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum State {
    /// No view: never drawn, or parked behind its snapshot.
    #[default]
    Parked,
    /// A view loading the page, under Rune's pixels: no hole yet.
    Loading,
    /// The view shows through the hole.
    Live,
    /// Live, while the snapshot that parks it is taken.
    Parking,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Event {
    /// The element drew this frame (in view or not).
    Drawn,
    /// The view finished loading its page.
    Loaded,
    /// The page's web process ended.
    Crashed,
    /// The window holds too many live pages: this one goes.
    Evict,
    /// The snapshot `Parking` asked for came back (`true`), or failed.
    Snapshotted(bool),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Effect {
    /// Make the view and load the page.
    MakeView,
    /// Load the page again in the view it has.
    Reload,
    /// Close the view and its web process.
    DropView,
    /// Take the view's snapshot and answer with `Snapshotted`.
    Snapshot,
    /// Draw the snapshot just taken where the page was.
    ShowSnapshot,
    /// Stop drawing the snapshot: the page is live over it.
    ClearSnapshot,
}

pub(crate) fn step(state: &mut State, event: Event) -> Effects<Effect> {
    use {Effect as F, Event as E, State as S};
    match (*state, event) {
        (S::Parked, E::Drawn) => { *state = S::Loading; Effects::one(F::MakeView) }
        (S::Loading, E::Loaded) => { *state = S::Live; Effects::one(F::ClearSnapshot) }
        (S::Loading | S::Live | S::Parking, E::Crashed) => { *state = S::Loading; Effects::one(F::Reload) }
        (S::Loading, E::Evict) => { *state = S::Parked; Effects::one(F::DropView) }
        (S::Live, E::Evict) => { *state = S::Parking; Effects::one(F::Snapshot) }
        // In view again before the snapshot came back: it stays, and the snapshot is dropped.
        (S::Parking, E::Drawn) => { *state = S::Live; Effects::none() }
        (S::Parking, E::Snapshotted(true)) => { *state = S::Parked; Effects::two(F::ShowSnapshot, F::DropView) }
        (S::Parking, E::Snapshotted(false)) => { *state = S::Parked; Effects::one(F::DropView) }
        _ => Effects::none(),
    }
}

impl State {
    /// Whether the page has a view in the window.
    #[cfg(test)]
    pub(crate) fn has_view(self) -> bool { self != State::Parked }

    /// Whether the renderer cuts the page's hole.
    pub(crate) fn shows(self) -> bool { matches!(self, State::Live | State::Parking) }

    pub(crate) fn phase(self) -> super::WebPhase {
        match self {
            State::Parked => super::WebPhase::Parked,
            State::Loading => super::WebPhase::Loading,
            State::Live | State::Parking => super::WebPhase::Live,
        }
    }
}

/// One page as the park choice sees it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Seen {
    pub(crate) id: u32,
    /// It has a view that isn't already being parked.
    pub(crate) live: bool,
    /// Some of it is in view this frame.
    pub(crate) visible: bool,
    /// The last frame it was in view.
    pub(crate) last: u64,
}

/// The pages to park so at most `cap` stay live: those out of view, least recently seen first.
/// Pages in view stay even past the cap.
pub(crate) fn to_park(pages: &[Seen], cap: usize) -> Vec<u32> {
    let live = pages.iter().filter(|p| p.live).count();
    if live <= cap { return Vec::new(); }
    let mut out: Vec<&Seen> = pages.iter().filter(|p| p.live && !p.visible).collect();
    out.sort_by_key(|p| p.last);
    out.into_iter().take(live - cap).map(|p| p.id).collect()
}
