use super::phase::{Effect, Event, Seen, State, step, to_park};
use super::*;
use crate::render::{Gpu, Offscreen, Renderer};
use crate::{Color, Cx, Env, Runtime, el};

fn run(state: &mut State, event: Event) -> Vec<Effect> { step(state, event).into_iter().collect() }

#[test]
fn a_page_loads_then_shows_and_parks_behind_its_snapshot() {
    let mut s = State::Parked;
    assert_eq!(run(&mut s, Event::Drawn), [Effect::MakeView]);
    assert_eq!((s, s.shows()), (State::Loading, false));
    // Drawn again while it loads: nothing more.
    assert!(run(&mut s, Event::Drawn).is_empty());
    assert_eq!(run(&mut s, Event::Loaded), [Effect::ClearSnapshot]);
    assert_eq!((s, s.shows(), s.phase()), (State::Live, true, WebPhase::Live));
    assert_eq!(run(&mut s, Event::Evict), [Effect::Snapshot]);
    // The hole stays cut until the snapshot can stand in for it.
    assert_eq!((s, s.shows()), (State::Parking, true));
    assert_eq!(run(&mut s, Event::Snapshotted(true)), [Effect::ShowSnapshot, Effect::DropView]);
    assert_eq!((s, s.has_view(), s.phase()), (State::Parked, false, WebPhase::Parked));
    // Back in view: it loads again behind the snapshot.
    assert_eq!(run(&mut s, Event::Drawn), [Effect::MakeView]);
}

#[test]
fn a_parking_page_seen_again_stays_live() {
    let mut s = State::Live;
    run(&mut s, Event::Evict);
    assert!(run(&mut s, Event::Drawn).is_empty());
    assert_eq!(s, State::Live);
    // Its late snapshot changes nothing.
    assert!(run(&mut s, Event::Snapshotted(true)).is_empty());
    assert_eq!(s, State::Live);
}

#[test]
fn a_failed_snapshot_parks_with_nothing_shown_and_a_crash_reloads() {
    let mut s = State::Parking;
    assert_eq!(run(&mut s, Event::Snapshotted(false)), [Effect::DropView]);
    let mut s = State::Live;
    assert_eq!(run(&mut s, Event::Crashed), [Effect::Reload]);
    assert_eq!(s, State::Loading);
    // A loading page evicted just goes.
    assert_eq!(run(&mut s, Event::Evict), [Effect::DropView]);
    assert_eq!(s, State::Parked);
    // A parked page has no process to lose.
    assert!(run(&mut s, Event::Crashed).is_empty());
}

#[test]
fn parks_pages_out_of_view_least_recently_seen_first() {
    let seen = |id, live, visible, last| Seen { id, live, visible, last };
    let pages = [seen(1, true, false, 5), seen(2, true, true, 9), seen(3, true, false, 2), seen(4, true, false, 7), seen(5, true, true, 9), seen(6, false, false, 1)];
    assert_eq!(to_park(&pages, 4), [3]);
    assert_eq!(to_park(&pages, 2), [3, 1, 4]);
    // Pages in view stay past the cap.
    assert_eq!(to_park(&pages, 0), [3, 1, 4]);
    assert!(to_park(&pages, 5).is_empty());
}

struct Scene { page: WebView, layered: bool, over: bool }

fn view(s: &Scene, _: &mut Cx<Scene>) -> El {
    let page = el().absolute(10.0, 10.0).size(40.0, 30.0).radius(4.0).web(&s.page);
    let page = if s.layered { el().absolute(0.0, 0.0).size(60.0, 50.0).opacity(0.5).child(page) } else { page };
    let mut root = el().w_full().h_full().fill(Color::WHITE).child(page);
    if s.over { root = root.child(el().absolute(30.0, 20.0).size(10.0, 10.0).fill(Color::BLACK)); }
    root
}

fn frame(layered: bool, over: bool) -> (Runtime<Scene>, WebView) {
    let page = WebView::url("https://example.com/");
    let mut rt = Runtime::new(Scene { page: page.clone(), layered, over }, view, (64.0, 48.0), Env::new(true, 2.0));
    rt.frame(0.0);
    (rt, page)
}

#[test]
fn a_frame_names_where_its_page_draws_and_what_covers_it() {
    let (rt, page) = frame(false, true);
    let draws = scan(&rt.instances);
    assert_eq!(draws.len(), 1);
    let d = &draws[0];
    assert_eq!(d.id, page.shared.id);
    assert_eq!(d.rect, [20.0, 20.0, 80.0, 60.0]);
    assert!(!d.layered);
    assert_eq!(d.visible(), Some([20.0, 20.0, 100.0, 80.0]));
    // The square, with the pixel its edge antialiases into.
    assert_eq!(d.over, [[59.0, 39.0, 81.0, 61.0]]);
    assert_eq!(find(d.id).map(|s| s.id), Some(page.shared.id));

    let gate = Gate::new(&draws, 2.0, |_| true);
    assert!(gate.takes([15.0, 15.0]));
    // Under the square Rune paints over it, and outside the page.
    assert!(!gate.takes([35.0, 25.0]));
    assert!(!gate.takes([5.0, 5.0]));
    // A page whose hole isn't cut never takes the pointer.
    assert!(!Gate::new(&draws, 2.0, |_| false).takes([15.0, 15.0]));
}

#[test]
fn a_page_in_an_isolated_layer_is_marked_and_kept_out_of_the_gate() {
    let (rt, _page) = frame(true, false);
    let draws = scan(&rt.instances);
    assert_eq!(draws.len(), 1);
    assert!(draws[0].layered);
    assert!(!Gate::new(&draws, 2.0, |_| true).takes([15.0, 15.0]));
}

#[test]
fn the_height_a_page_reports_reaches_the_app_once() {
    let page = WebView::url("https://example.com/");
    let calls = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let seen = calls.clone();
    page.set_waker(std::sync::Arc::new(move || { seen.fetch_add(1, std::sync::atomic::Ordering::Relaxed); }));
    assert_eq!(page.height(), None);
    page.shared.heard_height(320.0);
    page.shared.heard_height(320.0);
    page.shared.heard_height(f32::NAN);
    assert_eq!(page.height(), Some(320.0));
    assert_eq!(calls.load(std::sync::atomic::Ordering::Relaxed), 1);
    // Ids stay exact through an effect slot's float payload.
    let id = page.shared.id;
    assert_eq!(id as f32 as u32, id);
    let other = page.clone();
    assert_eq!(page, other);
    drop((page, other));
    assert!(find(id).is_none());
}

/// Renders `rt` with the holes of `live` cut, reading back the window's pixels.
fn render(rt: &mut Runtime<Scene>, live: &[u32]) -> Option<Vec<u8>> {
    let gpu = Gpu::test_headless_or_noop()?;
    let mut renderer = Renderer::new(&gpu.device, crate::render::OFFSCREEN_FORMAT);
    renderer.set_web_holes(&gpu.device, crate::render::OFFSCREEN_FORMAT, live);
    let target = Offscreen::new(&gpu.device, 128, 96);
    renderer.render_runtime_to_offscreen(&gpu.device, &gpu.queue, &target, rt);
    Some(target.read(&gpu.device))
}

fn alpha(px: &[u8], x: usize, y: usize) -> u8 { px[(y * 128 + x) * 4 + 3] }

#[test]
fn a_live_page_s_hole_erases_what_is_under_it_and_keeps_what_paints_over_it() {
    let (mut rt, page) = frame(false, true);
    let Some(px) = render(&mut rt, &[page.shared.id]) else { return };
    // Inside the page: see-through.
    assert_eq!(alpha(&px, 30, 30), 0);
    // Rune's square over it, the window around it and the rounded corner stay.
    assert_eq!(alpha(&px, 70, 50), 255);
    assert_eq!(alpha(&px, 5, 5), 255);
    assert_eq!(alpha(&px, 20, 20), 255);
    // Not live: no hole.
    let Some(px) = render(&mut rt, &[]) else { return };
    assert_eq!(alpha(&px, 30, 30), 255);
}

#[test]
fn no_hole_reaches_the_window_from_an_isolated_layer() {
    let (mut rt, page) = frame(true, false);
    let Some(px) = render(&mut rt, &[page.shared.id]) else { return };
    assert_eq!(alpha(&px, 30, 30), 255);
}

#[test]
fn a_browser_frame_sits_at_the_page_cut_around_what_paints_over_it() {
    let (rt, _page) = frame(false, true);
    let draws = scan(&rt.instances);
    // At 2 device pixels per CSS pixel, a document band 100 points down.
    let at = place::place(&draws[0], 2.0, 100.0).expect("in view");
    assert_eq!(at.rect, [10.0, 110.0, 40.0, 30.0]);
    assert_eq!(at.clip, [10.0, 110.0, 40.0, 30.0]);
    // The square Rune draws over it is cut out: above, below, left and right of it remain.
    assert_eq!(at.pieces, [[0.0, 0.0, 40.0, 9.5], [0.0, 20.5, 40.0, 9.5], [0.0, 9.5, 19.5, 11.0], [30.5, 9.5, 9.5, 11.0]]);
    assert_eq!(place::clip_path(&at.pieces[..1]), "path('M0 0h40v9.5h-40Z')");
    assert_eq!(place::clip_path(&[]), "");
    // Nothing over it: no cut.
    let (rt, _page) = frame(false, false);
    assert!(place::place(&scan(&rt.instances)[0], 2.0, 0.0).expect("in view").pieces.is_empty());
}

#[test]
fn a_scrolled_page_s_frame_is_cut_to_its_clip_and_hides_once_scrolled_away() {
    let draw = |y: f32| WebDraw { id: 1, rect: [0.0, y, 80.0, 60.0], clip: [0.0, 0.0, 100.0, 100.0], opacity: 1.0, layered: false, over: Vec::new() };
    let at = place::place(&draw(-20.0), 2.0, 0.0).expect("partly in view");
    assert_eq!((at.rect, at.clip), ([0.0, -10.0, 40.0, 30.0], [0.0, 0.0, 40.0, 20.0]));
    assert!(place::place(&draw(-60.0), 2.0, 0.0).is_none());
    let faded = WebDraw { opacity: 0.0, ..draw(0.0) };
    assert!(place::place(&faded, 2.0, 0.0).is_none());
}

#[test]
fn cutting_overlapping_covers_leaves_disjoint_pieces_of_the_rest() {
    let base = [0.0, 0.0, 10.0, 10.0];
    let cuts = [[2.0, 2.0, 6.0, 6.0], [4.0, 4.0, 8.0, 8.0], [-1.0, 9.0, 11.0, 12.0]];
    let pieces = place::subtract(base, &cuts);
    let area = |r: &[f32; 4]| (r[2] - r[0]) * (r[3] - r[1]);
    // 100, less 16 and 16 overlapping by 4, less the bottom row of 10.
    assert_eq!(pieces.iter().map(area).sum::<f32>(), 100.0 - 28.0 - 10.0);
    for (i, a) in pieces.iter().enumerate() {
        for b in &pieces[i + 1..] {
            assert!(a[2] <= b[0] || b[2] <= a[0] || a[3] <= b[1] || b[3] <= a[1], "{a:?} overlaps {b:?}");
        }
    }
    // Covered whole: nothing left.
    assert!(place::subtract(base, &[[-1.0, -1.0, 11.0, 11.0]]).is_empty());
}

#[test]
fn a_posted_message_waits_for_the_page_and_runs_as_its_own_post() {
    let page = WebView::url("https://example.com/");
    page.post_message(r#"{"jsonrpc":"2.0","method":"x"}"#);
    assert_eq!(page.shared.pending.borrow().messages, [r#"{"jsonrpc":"2.0","method":"x"}"#]);
    let script = message_script("it's \"quoted\"\n</script>");
    assert_eq!(script, r#"(function(t){var m;try{m=JSON.parse(t);}catch(e){m=t;}window.postMessage(m,'*');})("it's \"quoted\"\n</script>");"#);
}
