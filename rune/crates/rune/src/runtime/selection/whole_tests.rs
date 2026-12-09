use crate::el::{El, col, text};
use crate::runtime::{Env, Runtime};

struct Words {
    copies: bool,
}

fn view(s: &Words, _: &mut crate::Cx<Words>) -> El {
    col().size(400.0, 80.0).child(text("pnpm check --full again").key("t").size(400.0, 32.0).selectable(true).whole(0..17).whole_copies(s.copies))
}

fn double_click(copies: bool, dx: f32) -> Runtime<Words> {
    let mut rt = Runtime::new(Words { copies }, view, (400.0, 80.0), Env::new(true, 1.0));
    rt.frame.set_test_clock(crate::ManualClock::new(60.0));
    rt.double_click_interval = 0.3;
    rt.frame(0.0);
    let r = rt.presented("t").expect("the words").0;
    let (x, y) = (r[0] + dx, r[1] + 10.0);
    rt.pointer_move(x, y);
    for _ in 0..2 {
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
    }
    rt.frame(0.0);
    rt
}

#[test]
fn a_double_click_takes_a_whole_range_as_one_word_and_copies_it() {
    let mut rt = double_click(true, 12.0);
    assert_eq!(rt.selected_text().as_deref(), Some("pnpm check --full"));
    assert_eq!(rt.copy_request.take().expect("copied").content().text(), "pnpm check --full");
}

#[test]
fn a_whole_range_that_does_not_copy_is_only_selected() {
    let rt = double_click(false, 12.0);
    assert_eq!(rt.selected_text().as_deref(), Some("pnpm check --full"));
    assert!(rt.copy_request.is_none(), "selected, not copied");
}

#[test]
fn a_double_click_outside_a_whole_range_takes_its_word() {
    let mut rt = double_click(true, 0.0);
    let r = rt.presented("t").unwrap().0;
    // The last word, past the whole range.
    rt.frame.test_clock_mut().unwrap().seek(1.0);
    let (x, y) = (r[0] + r[2] - 8.0, r[1] + 10.0);
    let _ = rt.copy_request.take();
    for _ in 0..2 {
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
    }
    rt.frame(0.0);
    let picked = rt.selected_text().unwrap_or_default();
    assert!(!picked.contains("pnpm"), "only its own word: {picked:?}");
    assert!(rt.copy_request.is_none(), "a plain word is not copied");
}
