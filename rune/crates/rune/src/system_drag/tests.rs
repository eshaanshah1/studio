use super::*;

fn run(state: &mut Watch, signals: &[Signal]) -> Vec<Effect> {
    signals.iter().flat_map(|&s| step(state, s)).collect()
}

const DOWN: Signal = Signal::Down { change: 7, from_app: false };

fn tick(held: bool, change: isize, at: (f64, f64)) -> Signal { Signal::Tick { held, change, at } }

#[test]
fn a_plain_mouse_drag_reports_nothing() {
    let mut s = Watch::Idle { baseline: 3 };
    let effects = run(&mut s, &[DOWN, Signal::Dragged { from_app: false }, tick(true, 7, (5.0, 5.0)), tick(true, 7, (9.0, 5.0)), tick(false, 7, (9.0, 5.0))]);
    assert_eq!(effects, [Effect::StartPolling, Effect::StopPolling]);
    assert_eq!(s, Watch::Idle { baseline: 7 });
}

#[test]
fn a_drag_session_starts_moves_and_ends() {
    let mut s = Watch::Idle { baseline: 3 };
    let effects = run(&mut s, &[
        DOWN,
        tick(true, 7, (5.0, 5.0)),
        tick(true, 8, (6.0, 5.0)),
        tick(true, 8, (6.0, 5.0)),
        tick(true, 8, (7.0, 5.0)),
        tick(false, 8, (7.0, 5.0)),
    ]);
    assert_eq!(effects, [
        Effect::StartPolling,
        Effect::Started { from_app: false },
        Effect::Moved((6.0, 5.0)),
        Effect::Moved((7.0, 5.0)),
        Effect::StopPolling,
        Effect::Ended,
    ]);
    assert_eq!(s, Watch::Idle { baseline: 8 }, "the next press measures from the count the drag left");
}

#[test]
fn a_drag_from_this_app_says_so() {
    let mut s = Watch::Idle { baseline: 0 };
    let effects = run(&mut s, &[Signal::Down { change: 1, from_app: true }, tick(true, 2, (1.0, 1.0))]);
    assert_eq!(effects[1], Effect::Started { from_app: true });
}

#[test]
fn a_drag_event_without_a_heard_press_starts_polling_against_the_old_baseline() {
    let mut s = Watch::Idle { baseline: 4 };
    let effects = run(&mut s, &[Signal::Dragged { from_app: false }, Signal::Dragged { from_app: false }, tick(true, 5, (0.0, 0.0))]);
    assert_eq!(effects, [Effect::StartPolling, Effect::Started { from_app: false }, Effect::Moved((0.0, 0.0))]);
}

#[test]
fn a_press_during_a_drag_ends_it_and_rebases() {
    let mut s = Watch::Dragging { from_app: false, last: (1.0, 1.0) };
    assert_eq!(run(&mut s, &[Signal::Down { change: 9, from_app: true }]), [Effect::Ended]);
    assert_eq!(s, Watch::Held { baseline: 9, from_app: true });
}

#[test]
fn ticks_while_idle_change_nothing() {
    let mut s = Watch::Idle { baseline: 2 };
    assert!(run(&mut s, &[tick(false, 5, (0.0, 0.0)), tick(true, 5, (0.0, 0.0))]).is_empty());
    assert_eq!(s, Watch::Idle { baseline: 2 });
}

const MAIN: [f64; 4] = [0.0, 0.0, 1440.0, 900.0];
const LEFT_OF_MAIN: [f64; 4] = [-1920.0, -300.0, 1920.0, 1080.0];

#[test]
fn edges_report_only_where_no_display_continues() {
    let alone = SystemDragPoint::new((0.0, 400.0), None, MAIN, &[]);
    assert_eq!(alone.edge(3.0), Some(ScreenEdge::Left));
    let beside = SystemDragPoint::new((0.0, 400.0), None, MAIN, &[LEFT_OF_MAIN]);
    assert_eq!(beside.edge(3.0), None, "the pointer crosses onto the display to the left");
    // Below the left display's bottom edge, the main display's left edge is open again.
    let below = SystemDragPoint::new((0.0, 899.0), None, MAIN, &[LEFT_OF_MAIN]);
    assert_eq!(below.edge(3.0), Some(ScreenEdge::Left));
    let right = SystemDragPoint::new((1439.0, 300.0), None, MAIN, &[LEFT_OF_MAIN]);
    assert_eq!(right.edge(3.0), Some(ScreenEdge::Right));
    let middle = SystemDragPoint::new((700.0, 450.0), None, MAIN, &[]);
    assert_eq!(middle.edge(3.0), None);
}

#[test]
fn a_corner_picks_the_nearer_edge() {
    let corner = SystemDragPoint::new((1.0, 0.0), None, MAIN, &[]);
    assert_eq!(corner.edge(3.0), Some(ScreenEdge::Top));
    let tie = SystemDragPoint::new((0.0, 0.0), None, MAIN, &[]);
    assert_eq!(tie.edge(3.0), Some(ScreenEdge::Left));
}

#[test]
fn local_points_are_relative_to_the_display() {
    let p = SystemDragPoint::new((-1900.0, -100.0), None, LEFT_OF_MAIN, &[MAIN]);
    assert_eq!(p.local(), (20.0, 200.0));
    assert_eq!(p.edge(-1.0), None);
    assert_eq!(p.edge(f64::NAN), None);
}
