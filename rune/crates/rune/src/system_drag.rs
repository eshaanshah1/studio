//! Drags anywhere on screen ([`SystemDragEvent`]) and the event-loop watcher backing
//! [`App::on_system_drag`](crate::App::on_system_drag): files dragged out of Finder, text out of
//! a browser, an item out of this app, whether or not the pointer is over one of its windows.
//!
//! macOS needs no Accessibility permission: global and local `NSEvent` monitors hear the left
//! button go down, drag and come up, and while it is held a 40 Hz main-run-loop timer samples
//! `NSEvent.mouseLocation`, `NSEvent.pressedMouseButtons` and the drag pasteboard's
//! (`NSPasteboardNameDrag`) `changeCount`. A drag session writes that pasteboard, so a held
//! button whose press left the count unchanged is a plain mouse drag (selecting text, moving a
//! window) and reports nothing. Elsewhere the hook is never called.

#[cfg(target_os = "macos")]
#[path = "system_drag/macos.rs"]
mod macos;

use crate::ScreenEdge;
use crate::machine::Effects;

/// A drag anywhere on screen, delivered to [`App::on_system_drag`](crate::App::on_system_drag)
/// and [`WindowSpec::on_system_drag`](crate::WindowSpec::on_system_drag).
///
/// One drag is `Started`, then `Moved` each time the pointer moves (at most 40 times a second),
/// then `Ended` when the button comes up, whether the drag dropped somewhere or was cancelled.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum SystemDragEvent {
    /// A drag session began. `from_app` is true when the press that started it landed in one of
    /// this app's windows (its own [`El::drag_out`](crate::El::drag_out), say), false for a drag
    /// out of another app.
    Started { from_app: bool },
    /// The pointer moved during the drag.
    Moved(SystemDragPoint),
    /// The button came up: the drag dropped or was cancelled.
    Ended,
}

/// Where a system drag's pointer is, with the display under it.
///
/// Coordinates are points in the global, top-left space [`Display::native_bounds`](crate::Display::native_bounds)
/// uses on macOS (`CGDisplayBounds`): the primary display's top-left is the origin and y grows
/// down, so a display to the left or above has negative coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SystemDragPoint {
    /// The pointer, in global top-left points.
    pub at: (f64, f64),
    /// The display under the pointer (the main display if it's between displays), to target
    /// with [`DisplayTarget::Native`](crate::DisplayTarget::Native).
    pub display: Option<crate::NativeDisplayId>,
    /// That display's bounds `[x, y, width, height]` in global top-left points.
    pub display_bounds: [f64; 4],
    /// Edges another display continues past at the pointer: bit `edge_bit(e)` set means `e`
    /// leads onto another display rather than off the desktop.
    shared: u8,
}

impl SystemDragPoint {
    #[cfg_attr(not(any(test, target_os = "macos")), allow(dead_code))]
    pub(crate) fn new(at: (f64, f64), display: Option<crate::NativeDisplayId>, display_bounds: [f64; 4], others: &[[f64; 4]]) -> Self {
        Self { at, display, display_bounds, shared: shared_edges(at, display_bounds, others) }
    }

    /// The pointer relative to its display's top-left, in points: what
    /// [`OverlayPlacement`](crate::OverlayPlacement) rects on
    /// [`DisplayTarget::Native`](crate::DisplayTarget::Native) take.
    pub fn local(&self) -> (f64, f64) {
        (self.at.0 - self.display_bounds[0], self.at.1 - self.display_bounds[1])
    }

    /// The edge of the desktop the pointer is within `within` points of, if any: an edge of its
    /// display that no other display continues past at the pointer's height (or width), so a
    /// pointer crossing between two side-by-side displays touches no edge. When two edges are
    /// in reach (a corner) the nearer one wins, left and right before top and bottom on a tie.
    ///
    /// ```
    /// # fn demo(point: rune::SystemDragPoint) {
    /// if let Some(edge) = point.edge(3.0) {
    ///     // Show a shelf docked to `edge` on `point.display`.
    ///     let _ = edge;
    /// }
    /// # }
    /// ```
    pub fn edge(&self, within: f64) -> Option<ScreenEdge> {
        edge_within(self.at, self.display_bounds, self.shared, within)
    }
}

/// How far past an edge a probe looks for another display.
const PROBE: f64 = 8.0;

fn edge_bit(edge: ScreenEdge) -> u8 {
    match edge {
        ScreenEdge::Left => 1,
        ScreenEdge::Right => 2,
        ScreenEdge::Top => 4,
        ScreenEdge::Bottom => 8,
    }
}

fn contains(rect: [f64; 4], (x, y): (f64, f64)) -> bool {
    x >= rect[0] && x < rect[0] + rect[2] && y >= rect[1] && y < rect[1] + rect[3]
}

/// The edges of `bounds` that lead onto one of `others` at `at`, as `edge_bit`s.
pub(crate) fn shared_edges(at: (f64, f64), bounds: [f64; 4], others: &[[f64; 4]]) -> u8 {
    let [x, y, w, h] = bounds;
    let probes = [
        (ScreenEdge::Left, (x - PROBE, at.1)),
        (ScreenEdge::Right, (x + w + PROBE - 1.0, at.1)),
        (ScreenEdge::Top, (at.0, y - PROBE)),
        (ScreenEdge::Bottom, (at.0, y + h + PROBE - 1.0)),
    ];
    probes.into_iter()
        .filter(|(_, p)| others.iter().any(|o| *o != bounds && contains(*o, *p)))
        .fold(0, |bits, (edge, _)| bits | edge_bit(edge))
}

/// The nearest open edge of `bounds` within `within` points of `at`.
pub(crate) fn edge_within(at: (f64, f64), bounds: [f64; 4], shared: u8, within: f64) -> Option<ScreenEdge> {
    if !within.is_finite() || within < 0.0 { return None; }
    let [x, y, w, h] = bounds;
    // Distance from the pointer to each edge's last row or column of points.
    let gaps = [
        (ScreenEdge::Left, at.0 - x),
        (ScreenEdge::Right, x + w - 1.0 - at.0),
        (ScreenEdge::Top, at.1 - y),
        (ScreenEdge::Bottom, y + h - 1.0 - at.1),
    ];
    gaps.into_iter()
        .filter(|&(edge, gap)| gap <= within && shared & edge_bit(edge) == 0)
        .min_by(|a, b| a.1.max(0.0).total_cmp(&b.1.max(0.0)))
        .map(|(edge, _)| edge)
}

/// [`App::on_system_drag`](crate::App::on_system_drag)'s hook: returns whether state the view
/// reads changed.
pub(crate) type OnSystemDrag<S> = fn(&mut S, SystemDragEvent, &mut crate::Tx) -> bool;

/// Where the watcher stands. The drag pasteboard's change count when the button went down is
/// the baseline a real drag moves away from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Watch {
    /// No button held.
    Idle { baseline: isize },
    /// The button is held; no drag session has written the drag pasteboard since the press.
    Held { baseline: isize, from_app: bool },
    /// A drag session is running; `last` is the pointer last reported.
    Dragging { from_app: bool, last: (f64, f64) },
}

/// What the watcher hears.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Signal {
    /// The left button went down, in this app (`from_app`) or another; `change` is the drag
    /// pasteboard's change count now.
    Down { change: isize, from_app: bool },
    /// A left-button drag event; polling starts if a press went unheard.
    Dragged { from_app: bool },
    /// A polling tick, or the button coming up: whether it is held, the drag pasteboard's
    /// change count and the pointer, in global top-left points.
    Tick { held: bool, change: isize, at: (f64, f64) },
}

/// What a transition asks the platform side to do.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Effect {
    StartPolling,
    StopPolling,
    Started { from_app: bool },
    /// Report the pointer at this point.
    Moved((f64, f64)),
    Ended,
}

/// The watcher's transition.
pub(crate) fn step(state: &mut Watch, signal: Signal) -> Effects<Effect> {
    match (*state, signal) {
        (Watch::Idle { .. }, Signal::Down { change, from_app }) => {
            *state = Watch::Held { baseline: change, from_app };
            Effects::one(Effect::StartPolling)
        }
        (Watch::Idle { baseline }, Signal::Dragged { from_app }) => {
            *state = Watch::Held { baseline, from_app };
            Effects::one(Effect::StartPolling)
        }
        // A press while one was thought held: the release went unheard.
        (Watch::Held { .. }, Signal::Down { change, from_app }) => {
            *state = Watch::Held { baseline: change, from_app };
            Effects::none()
        }
        (Watch::Dragging { .. }, Signal::Down { change, from_app }) => {
            *state = Watch::Held { baseline: change, from_app };
            Effects::one(Effect::Ended)
        }
        (Watch::Held { baseline, .. }, Signal::Tick { held: false, .. }) => {
            *state = Watch::Idle { baseline };
            Effects::one(Effect::StopPolling)
        }
        (Watch::Dragging { .. }, Signal::Tick { held: false, change, .. }) => {
            *state = Watch::Idle { baseline: change };
            Effects::two(Effect::StopPolling, Effect::Ended)
        }
        (Watch::Held { baseline, from_app }, Signal::Tick { held: true, change, at }) if change != baseline => {
            *state = Watch::Dragging { from_app, last: at };
            Effects::two(Effect::Started { from_app }, Effect::Moved(at))
        }
        (Watch::Dragging { from_app, last }, Signal::Tick { held: true, at, .. }) if at != last => {
            *state = Watch::Dragging { from_app, last: at };
            Effects::one(Effect::Moved(at))
        }
        // A tick with nothing new, a drag event while already polling, or a tick after
        // polling stopped.
        _ => Effects::none(),
    }
}

/// Sends a [`SystemDragEvent`] to the event loop.
#[cfg(not(target_arch = "wasm32"))]
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub(crate) type SystemDragEmit = std::sync::Arc<dyn Fn(SystemDragEvent) + Send + Sync>;

/// Event-loop subsystem owning the platform drag watcher.
///
/// Starts when a live host registers [`App::on_system_drag`](crate::App::on_system_drag) and
/// tears down when none does or the event loop exits, so an app without the hook installs no
/// monitors.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Default)]
pub(crate) struct SystemDragWatch {
    #[cfg(target_os = "macos")]
    platform: Option<macos::MacDragWatch>,
    #[cfg(not(target_os = "macos"))]
    platform: Option<()>,
}

#[cfg(not(target_arch = "wasm32"))]
impl SystemDragWatch {
    /// Starts the platform watcher once any live host has `App::on_system_drag`, or tears it
    /// down when none does.
    pub(crate) fn sync(
        &mut self,
        hosts: &[Option<Box<dyn crate::window::AnyHost>>],
        proxy: &winit::event_loop::EventLoopProxy<crate::window::WakeEvent>,
    ) {
        let needed = hosts.iter().flatten().any(|h| !h.finished() && h.has_system_drag_hook());
        if !needed {
            self.shutdown();
            return;
        }
        if self.platform.is_some() {
            return;
        }
        #[cfg(target_os = "macos")]
        {
            let wake_proxy = proxy.clone();
            let emit: SystemDragEmit = std::sync::Arc::new(move |event| {
                wake_proxy.send_event(crate::window::WakeEvent::SystemDrag(event)).ok();
            });
            self.platform = macos::MacDragWatch::new(emit);
        }
        #[cfg(not(target_os = "macos"))]
        let _ = proxy;
    }

    /// Removes the monitors and stops polling.
    pub(crate) fn shutdown(&mut self) {
        self.platform = None;
    }
}

#[cfg(test)]
#[path = "system_drag/tests.rs"]
mod tests;
