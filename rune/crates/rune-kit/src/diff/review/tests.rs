use super::*;
use crate::diff::DiffState;
use crate::diff::model::FileDiff;

fn proof(path: &str, old: &str, new: &str) -> Vec<Option<Reason>> {
    let f = FileDiff::from_texts(path, old, new);
    let r = analyse(std::slice::from_ref(&f), &Highlighter::builtin(), &Attributes::default());
    r[0].runs.iter().map(|r| r.proof).collect()
}

#[test]
fn reindenting_rust_is_whitespace_only() {
    let old = "fn a() {\n  let x = 1;\n  call(x, 2);\n}\n";
    let new = "fn a() {\n    let x = 1;\n    call( x,2 );\n}\n";
    assert_eq!(proof("a.rs", old, new), [Some(Reason::Whitespace)]);
}

#[test]
fn rewrapping_rust_is_whitespace_only() {
    let old = "fn a() {\n    call(one, two, three);\n}\n";
    let new = "fn a() {\n    call(\n        one,\n        two,\n        three,\n    );\n}\n";
    // The trailing comma is a token: not whitespace.
    assert_eq!(proof("a.rs", old, new), [None]);
    let new = "fn a() {\n    call(\n        one,\n        two,\n        three\n    );\n}\n";
    assert_eq!(proof("a.rs", old, new), [Some(Reason::Whitespace)]);
}

#[test]
fn whitespace_inside_a_string_is_a_change() {
    let old = "fn a() {\n    say(\"a b\");\n}\n";
    let new = "fn a() {\n    say(\"a  b\");\n}\n";
    assert_eq!(proof("a.rs", old, new), [None]);
}

#[test]
fn joining_words_or_operators_is_a_change() {
    assert_eq!(proof("a.rs", "fn a() {\n    let x = a - -b;\n}\n", "fn a() {\n    let x = a --b;\n}\n"), [None]);
    assert_eq!(proof("a.rs", "fn a() {\n    let mut x = 1;\n}\n", "fn a() {\n    letmut x = 1;\n}\n"), [None]);
}

#[test]
fn editing_a_comment_is_comments_only() {
    let old = "fn a() {\n    // old words\n    run();\n}\n";
    let new = "fn a() {\n    // new words, more of them\n    run();\n}\n";
    assert_eq!(proof("a.rs", old, new), [Some(Reason::Comments)]);
    // Deleting a comment line.
    assert_eq!(proof("a.rs", old, "fn a() {\n    run();\n}\n"), [Some(Reason::Comments)]);
}

#[test]
fn commenting_out_code_is_a_change() {
    let old = "fn a() {\n    run(); // note\n}\n";
    let new = "fn a() {\n    // run(); note\n}\n";
    assert_eq!(proof("a.rs", old, new), [None]);
}

#[test]
fn closing_a_block_comment_early_is_a_change() {
    // The edit is inside a comment, but it turns the next line into code.
    let old = "fn a() {}\n/* one\n   two\n   b(); */\nfn c() {}\n";
    let new = "fn a() {}\n/* one */\n   two\n   b(); */\nfn c() {}\n";
    assert_eq!(proof("a.rs", old, new), [None]);
}

#[test]
fn directive_comments_are_not_comments_only() {
    let old = "function a() {\n  // eslint-disable-next-line\n  run();\n}\n";
    let new = "function a() {\n  run();\n}\n";
    assert_eq!(proof("a.js", old, new), [None]);
}

#[test]
fn line_breaks_count_where_they_end_statements() {
    let old = "function a() {\n  return\n  x;\n}\n";
    let new = "function a() {\n  return x;\n}\n";
    assert_eq!(proof("a.js", old, new), [None]);
    // Spaces within a line still don't.
    assert_eq!(proof("a.js", "function a() {\n  return x+1;\n}\n", "function a() {\n  return x + 1;\n}\n"), [Some(Reason::Whitespace)]);
}

#[test]
fn python_indentation_counts() {
    let old = "def a():\n    if x:\n        run()\n    done()\n";
    let new = "def a():\n    if x:\n        run()\n        done()\n";
    assert_eq!(proof("a.py", old, new), [None]);
    assert_eq!(proof("a.py", "def a():\n    run(x,y)\n", "def a():\n    run(x, y)\n"), [Some(Reason::Whitespace)]);
}

#[test]
fn other_languages_get_no_proofs() {
    assert_eq!(proof("notes.md", "a  b\n", "a b\n"), [None]);
    assert_eq!(proof("run.sh", "a=1\n", "a = 1\n"), [None]);
}

#[test]
fn a_block_moved_between_files_is_paired() {
    let block = "fn helper(x: u32) -> u32 {\n    x * 2 + 1\n}\n";
    let a = FileDiff::from_texts("a.rs", &format!("fn one() {{}}\n\n{block}\nfn two() {{}}\n"), "fn one() {}\n\nfn two() {}\n");
    let b = FileDiff::from_texts("b.rs", "fn three() {}\n", &format!("fn three() {{}}\n\nmod m {{\n{}}}\n", block.lines().map(|l| format!("    {l}\n")).collect::<String>()));
    let r = analyse(&[a, b], &Highlighter::builtin(), &Attributes::default());
    let moved = |f: usize| r[f].runs.iter().find_map(|r| r.proof);
    assert!(matches!(moved(0), Some(Reason::MovedTo { file: 1, reindented: true, .. })), "{:?}", moved(0));
    assert!(matches!(moved(1), Some(Reason::MovedFrom { file: 0, line: 3, reindented: true })), "{:?}", moved(1));
}

#[test]
fn run_ids_follow_the_lines_not_their_place() {
    let id = |old: &str, new: &str| {
        let f = FileDiff::from_texts("a.rs", old, new);
        analyse(std::slice::from_ref(&f), &Highlighter::builtin(), &Attributes::default())[0].runs[0].id
    };
    let a = id("x\ny\n", "x\nz\n");
    let b = id("q\nr\ns\nx\ny\n", "q\nr\ns\nx\nz\n");
    assert_eq!(a, b);
    assert_ne!(a, id("x\ny\n", "x\nw\n"));
}

#[test]
fn files_fold_by_rule() {
    let none = Attributes::default();
    assert_eq!(rules::rule("Cargo.lock", None, &none), Some(FileRule::Lockfile));
    assert_eq!(rules::rule("web/package-lock.json", None, &none), Some(FileRule::Lockfile));
    assert_eq!(rules::rule("vendor/github.com/x/y.go", None, &none), Some(FileRule::Vendored));
    assert_eq!(rules::rule("dist/app.min.js", None, &none), Some(FileRule::Minified));
    assert_eq!(rules::rule("src/api.rs", Some("// @generated by protoc\nfn a() {}\n"), &none), Some(FileRule::Generated));
    assert_eq!(rules::rule("src/main.rs", Some("fn main() {}\n"), &none), None);
    let attrs = Attributes::parse("# generated\napi/**/*.pb.go linguist-generated\n*.snap linguist-generated=true\nvendor/** -linguist-vendored\n");
    assert_eq!(rules::rule("api/v1/user.pb.go", None, &attrs), Some(FileRule::Generated));
    assert_eq!(rules::rule("tests/__snapshots__/a.snap", None, &attrs), Some(FileRule::Generated));
    assert_eq!(rules::rule("vendor/lib.go", None, &attrs), None);
    assert_eq!(rules::rule("api/user.go", None, &attrs), None);
}

#[test]
fn the_state_folds_runs_and_raw_shows_them() {
    let old = "fn a() {\n  let x = 1;\n}\n\nfn b() {\n    real();\n}\n";
    let new = "fn a() {\n    let x = 1;\n}\n\nfn b() {\n    changed();\n}\n";
    let mut s = DiffState::new(vec![FileDiff::from_texts("a.rs", old, new)]);
    assert_eq!(s.fold_reason(0, 0), Some(Reason::Whitespace));
    assert_eq!(s.fold_reason(0, 1), None);
    let folds = |s: &DiffState| s.rows.iter().filter(|r| matches!(r, crate::diff::state::Row::Fold { .. })).count();
    let lines = |s: &DiffState| s.rows.iter().filter(|r| matches!(r, crate::diff::state::Row::Line { .. })).count();
    let (folded, all) = (lines(&s), {
        s.set_raw(true);
        lines(&s)
    });
    assert_eq!(folds(&s), 0);
    assert_eq!(all - folded, 2, "the reindented line, old and new, is hidden");
    s.set_raw(false);
    assert_eq!(folds(&s), 1);
    s.set_fold_open(0, 0, true);
    assert_eq!((folds(&s), lines(&s)), (1, all));
    // A run seen before folds whatever it is.
    let ids = s.run_ids();
    s.set_seen([ids[1]]);
    assert_eq!(s.fold_reason(0, 1), Some(Reason::Seen));
}

#[test]
fn lockfiles_start_collapsed_until_raw() {
    let mut s = DiffState::new(vec![FileDiff::from_texts("Cargo.lock", "a\n", "b\n"), FileDiff::from_texts("a.rs", "a\n", "b\n")]);
    assert!(s.collapsed(0) && !s.collapsed(1));
    s.set_raw(true);
    assert!(!s.collapsed(0));
}


#[test]
fn a_shorter_added_run_is_no_match() {
    let block = "fn helper(x: u32) -> u32 {\n    x * 2 + 1\n}\n";
    let a = FileDiff::from_texts("a.rs", &format!("fn one() {{}}\n{block}"), "fn one() {}\n");
    let b = FileDiff::from_texts("b.rs", "x\n", "y\n");
    let r = analyse(&[a, b], &Highlighter::builtin(), &Attributes::default());
    assert!(r.iter().all(|f| f.runs.iter().all(|r| r.proof.is_none())));
}

#[test]
fn a_move_finds_its_other_end() {
    let block = "fn helper(x: u32) -> u32 {\n    x * 2 + 1\n}\n";
    let a = FileDiff::from_texts("a.rs", &format!("fn one() {{}}\n\n{block}\nfn two() {{}}\n"), "fn one() {}\n\nfn two() {}\n");
    let b = FileDiff::from_texts("b.rs", "fn three() {}\n", &format!("fn three() {{}}\n\n{block}"));
    let mut s = DiffState::new(vec![a, b]);
    s.set_highlighter(Highlighter::builtin());
    let run = |f: usize| (0..8).find(|&r| s.fold_reason(f, r).is_some()).unwrap();
    let (from, to) = (run(0), run(1));
    assert_eq!(s.move_counterpart(0, from), Some((1, to)));
    assert_eq!(s.move_counterpart(1, to), Some((0, from)));
}

#[test]
fn short_gaps_show_in_full_only_when_asked() {
    let (old, new) = ("a\nb\nc\nd\ne\nf\n", "A\nb\nc\nd\ne\nf\n");
    let mut s = DiffState::new(vec![FileDiff::from_texts("a.txt", old, new)]);
    let gaps = |s: &DiffState| s.rows.iter().filter(|r| matches!(r, crate::diff::state::Row::Gap { .. })).count();
    assert_eq!(gaps(&s), 1, "the 2 lines after the hunk fold");
    s.show_short_gaps(2);
    assert_eq!(gaps(&s), 0);
}

#[test]
fn a_seen_move_still_says_where_it_went() {
    let block = "fn helper(x: u32) -> u32 {\n    x * 2 + 1\n}\n";
    let a = FileDiff::from_texts("a.rs", &format!("fn one() {{}}\n\n{block}\nfn two() {{}}\n"), "fn one() {}\n\nfn two() {}\n");
    let b = FileDiff::from_texts("b.rs", "fn three() {}\n", &format!("fn three() {{}}\n\n{block}"));
    let mut s = DiffState::new(vec![a, b]);
    let ids = s.run_ids();
    s.set_seen(ids);
    let reasons: Vec<_> = (0..4).filter_map(|r| s.fold_reason(0, r)).collect();
    assert!(reasons.iter().any(|r| matches!(r, Reason::MovedTo { file: 1, .. })), "{reasons:?}");
}

#[test]
fn back_to_back_folds_of_one_kind_share_a_row() {
    let block = "fn helper(x: u32) -> u32 {\n    x * 2 + 1\n}\n";
    // One run in a.rs: a removed line, then the moved block, then another removed line.
    let a = FileDiff::from_texts("a.rs", &format!("fn one() {{}}\nlet gone = 1;\n{block}let also = 2;\nfn two() {{}}\n"), "fn one() {}\nfn two() {}\n");
    let b = FileDiff::from_texts("b.rs", "fn three() {}\n", &format!("fn three() {{}}\n{block}"));
    let mut s = DiffState::new(vec![a, b]);
    let ids = s.run_ids();
    s.set_seen(ids);
    let folds = |s: &DiffState| s.rows.iter().filter(|r| matches!(r, crate::diff::state::Row::Fold { f: 0, .. })).count();
    // Seen, the move, seen: the move keeps its own row between the two seen pieces.
    assert_eq!(folds(&s), 3);
    // Unmark nothing, but drop the move: pieces either side of nothing merge.
    let c = FileDiff::from_texts("c.rs", "x();\ny();\nz();\n", "q();\n");
    let mut t = DiffState::new(vec![c]);
    let ids = t.run_ids();
    t.set_seen(ids);
    assert_eq!(t.rows.iter().filter(|r| matches!(r, crate::diff::state::Row::Fold { .. })).count(), 1);
    assert_eq!(t.run_lines(0, 0), 4);
}
