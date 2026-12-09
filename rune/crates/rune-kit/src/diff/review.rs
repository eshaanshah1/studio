//! What a review can skip, and why: runs of changed lines proven to change only whitespace or
//! comments, blocks that moved unchanged, runs seen before, and whole files folded by rule
//! (lockfiles, generated, vendored, minified).
//!
//! A run is folded only on a claim that holds: whitespace and comments are proven by lexing
//! the whole file with just that run applied and comparing the token streams, so a change that
//! turns code into a comment (or the other way) is never "comments only". Moves and "seen
//! before" are exact text claims. Rules are rules, and say so. The plain diff is always one
//! [`DiffState::set_raw`](super::DiffState::set_raw) away.

use std::collections::HashMap;

use super::model::{FileDiff, LineKind, Side};
use crate::syntax::Highlighter;

mod rules;
mod tokens;

pub(crate) use rules::Attributes;
pub use rules::FileRule;
use tokens::Comments;

/// A run of changed lines' identity across versions of a change: a hash of its file's path
/// and its removed and added lines, not its position, so it survives a rebase or force-push
/// that moves it. Stable across builds, so an app can keep the ones a reviewer has seen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RunId(pub u64);

/// Why a run of changed lines is folded.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Reason {
    /// Proven: the file reads as the same tokens with only this run's whitespace changed.
    Whitespace,
    /// Proven: the same tokens once comments are set aside, and no comment that changed is a
    /// tool directive (`eslint-disable`, `//go:build`, `# type: ignore`).
    Comments,
    /// These removed lines appear, unchanged, as added lines of file `file` from new line
    /// `line` (re-indented when `reindented`).
    MovedTo { file: usize, line: u32, reindented: bool },
    /// These added lines were removed, unchanged, from file `file` at old line `line`.
    MovedFrom { file: usize, line: u32, reindented: bool },
    /// The reviewer has seen this run before (see [`DiffState::set_seen`](super::DiffState::set_seen)).
    Seen,
}

/// A maximal run of changed lines in a hunk.
#[derive(Clone, Debug)]
pub(crate) struct Run {
    pub(crate) h: u32,
    /// Its lines in the hunk: `start..end`.
    pub(crate) start: u32,
    pub(crate) end: u32,
    /// Where it sits on each side, 0-based: the old lines it removes and the new lines it adds.
    pub(crate) old: std::ops::Range<usize>,
    pub(crate) new: std::ops::Range<usize>,
    pub(crate) id: RunId,
    /// What was proven of it (not [`Reason::Seen`], which depends on the reviewer).
    pub(crate) proof: Option<Reason>,
}

impl Run {
    pub(crate) fn lines(&self) -> u32 {
        self.end - self.start
    }
}

/// What a review knows of one file.
#[derive(Clone, Debug, Default)]
pub(crate) struct FileReview {
    pub(crate) runs: Vec<Run>,
    pub(crate) rule: Option<FileRule>,
}

/// Files over this many bytes (either side) get no whitespace or comment proofs: the
/// highlighter stops colouring there.
const PROOF_MAX_BYTES: usize = 128 * 1024;
/// Bytes lexed for proofs per file, so a file with hundreds of runs stays quick.
const PROOF_BUDGET: usize = 16 * 1024 * 1024;
/// A moved block is at least this many lines, two of them not blank, and this many
/// non-whitespace characters.
const MOVE_MIN_LINES: usize = 3;
const MOVE_MIN_CHARS: usize = 20;
/// Line pairs compared when looking for a moved block between two runs.
const MOVE_MAX_CELLS: usize = 1 << 20;

/// Reviews `files`: their runs, what's proven of each, and the rule for each file.
pub(crate) fn analyse(files: &[FileDiff], hl: &Highlighter, attrs: &Attributes) -> Vec<FileReview> {
    let mut out: Vec<FileReview> = files
        .iter()
        .map(|f| {
            let head = f.text(Side::New).filter(|t| !t.is_empty()).or_else(|| f.text(Side::Old));
            FileReview { runs: runs(f), rule: rules::rule(f.path(), head, attrs) }
        })
        .collect();
    for (f, review) in files.iter().zip(&mut out) {
        prove(f, hl, &mut review.runs);
    }
    moves(files, &mut out);
    out
}

/// Each file's rule again, under new attributes.
pub(crate) fn rules(files: &[FileDiff], attrs: &Attributes, reviews: &mut [FileReview]) {
    for (f, r) in files.iter().zip(reviews) {
        let head = f.text(Side::New).filter(|t| !t.is_empty()).or_else(|| f.text(Side::Old));
        r.rule = rules::rule(f.path(), head, attrs);
    }
}

fn runs(file: &FileDiff) -> Vec<Run> {
    let path = file.path();
    let mut out = Vec::new();
    for (h, hunk) in file.hunks.iter().enumerate() {
        let (mut old, mut new) = (hunk.first(Side::Old) as usize, hunk.first(Side::New) as usize);
        let mut i = 0;
        while i < hunk.lines.len() {
            if hunk.lines[i].kind == LineKind::Context {
                old += 1;
                new += 1;
                i += 1;
                continue;
            }
            let (start, o0, n0) = (i, old, new);
            while i < hunk.lines.len() && hunk.lines[i].kind != LineKind::Context {
                if hunk.lines[i].kind == LineKind::Removed {
                    old += 1;
                } else {
                    new += 1;
                }
                i += 1;
            }
            out.push(Run {
                h: h as u32,
                start: start as u32,
                end: i as u32,
                old: o0.saturating_sub(1)..old.saturating_sub(1),
                new: n0.saturating_sub(1)..new.saturating_sub(1),
                id: run_id(path, &hunk.lines[start..i]),
                proof: None,
            });
        }
    }
    out
}

/// Proves runs whitespace-only or comment-only, where the language allows it.
fn prove(file: &FileDiff, hl: &Highlighter, runs: &mut [Run]) {
    let lang = file.language();
    let Some(layout) = tokens::layout(lang) else { return };
    let (Some(old), Some(new)) = (file.text(Side::Old), file.text(Side::New)) else { return };
    if old.len() > PROOF_MAX_BYTES || new.len() > PROOF_MAX_BYTES || runs.len() * old.len().max(new.len()) > PROOF_BUDGET {
        return;
    }
    let old_lines: Vec<&str> = old.lines().map(|l| l.strip_suffix('\r').unwrap_or(l)).collect();
    let new_lines: Vec<&str> = new.lines().map(|l| l.strip_suffix('\r').unwrap_or(l)).collect();
    // The hunks must be of these texts, line for line.
    let matches = runs.iter().all(|r| {
        let hunk = &file.hunks[r.h as usize];
        let mut lines = hunk.lines[r.start as usize..r.end as usize].iter();
        let removed = lines.clone().filter(|l| l.kind == LineKind::Removed).map(|l| l.text.as_str());
        let added = lines.by_ref().filter(|l| l.kind == LineKind::Added).map(|l| l.text.as_str());
        old_lines.get(r.old.clone()).is_some_and(|o| o.iter().copied().eq(removed)) && new_lines.get(r.new.clone()).is_some_and(|n| n.iter().copied().eq(added))
    });
    if !matches {
        return;
    }
    let lex = |text: &str| {
        let h = hl.highlight(lang, text);
        (h.len() < crate::syntax::MAX_TOKENS && tokens::has_kinds(&h)).then_some(h)
    };
    let base = old_lines.join("\n");
    let new_text = new_lines.join("\n");
    let (Some(base_hl), Some(new_hl)) = (lex(&base), lex(&new_text)) else { return };
    let keep = tokens::units(&base, &base_hl, layout, Comments::Keep);
    let drop = tokens::units(&base, &base_hl, layout, Comments::Drop);
    let cgo = matches!(lang, Some("go")) && (old.contains("import \"C\"") || new.contains("import \"C\""));
    let offsets = |lines: &[&str]| {
        let mut at = Vec::with_capacity(lines.len() + 1);
        let mut n = 0;
        for l in lines {
            at.push(n);
            n += l.len() + 1;
        }
        at.push(n);
        at
    };
    let (old_at, new_at) = (offsets(&old_lines), offsets(&new_lines));
    let hybrid = |applied: &[&Run]| {
        let mut lines: Vec<&str> = Vec::with_capacity(old_lines.len());
        let mut at = 0;
        for r in applied {
            lines.extend_from_slice(&old_lines[at..r.old.start]);
            lines.extend_from_slice(&new_lines[r.new.clone()]);
            at = r.old.end;
        }
        lines.extend_from_slice(&old_lines[at..]);
        lines.join("\n")
    };
    for r in runs.iter_mut() {
        let text = hybrid(&[r]);
        let Some(h) = lex(&text) else { continue };
        if tokens::units(&text, &h, layout, Comments::Keep) == keep {
            r.proof = Some(Reason::Whitespace);
        } else if !cgo && tokens::units(&text, &h, layout, Comments::Drop) == drop {
            let byte = |at: &[usize], range: &std::ops::Range<usize>| at[range.start]..at[range.end].saturating_sub(1).max(at[range.start]);
            let directive = tokens::comments_in(&base, &base_hl, byte(&old_at, &r.old)).chain(tokens::comments_in(&new_text, &new_hl, byte(&new_at, &r.new))).any(tokens::is_directive);
            if !directive {
                r.proof = Some(Reason::Comments);
            }
        }
    }
    // Each run was proven alone; check them together too, or prove nothing in this file.
    let proven: Vec<&Run> = runs.iter().filter(|r| r.proof.is_some()).collect();
    if proven.len() > 1 {
        let ws: Vec<&Run> = proven.iter().copied().filter(|r| r.proof == Some(Reason::Whitespace)).collect();
        let all = hybrid(&proven);
        let ws_text = hybrid(&ws);
        let ok = lex(&all).is_some_and(|h| tokens::units(&all, &h, layout, Comments::Drop) == drop)
            && lex(&ws_text).is_some_and(|h| tokens::units(&ws_text, &h, layout, Comments::Keep) == keep);
        if !ok {
            runs.iter_mut().for_each(|r| r.proof = None);
        }
    }
}

/// Finds blocks of removed lines that were added back unchanged (or only re-indented) in any
/// file, and splits the runs around them so each moved block folds on its own.
fn moves(files: &[FileDiff], reviews: &mut [FileReview]) {
    let lines_of = |f: usize, r: &Run| -> Vec<&str> { files[f].hunks[r.h as usize].lines[r.start as usize..r.end as usize].iter().map(|l| l.text.as_str()).collect() };
    let only = |f: usize, r: &Run, kind: LineKind| files[f].hunks[r.h as usize].lines[r.start as usize..r.end as usize].iter().all(|l| l.kind == kind);
    let candidates = |kind: LineKind| -> Vec<(usize, usize)> {
        reviews.iter().enumerate().flat_map(|(f, rev)| rev.runs.iter().enumerate().filter(move |(_, r)| r.proof.is_none()).map(move |(i, _)| (f, i))).filter(|&(f, i)| only(f, &reviews[f].runs[i], kind)).collect()
    };
    let (removed, added) = (candidates(LineKind::Removed), candidates(LineKind::Added));
    if removed.is_empty() || added.is_empty() {
        return;
    }
    // (file, run, slice of the run's lines, reason)
    let mut splits: Vec<(usize, usize, std::ops::Range<usize>, Reason)> = Vec::new();
    let mut used: HashMap<(usize, usize), Vec<std::ops::Range<usize>>> = HashMap::new();
    // Each trimmed line once, as a number: the search compares numbers, and an added run that
    // shares no line with a removed one is passed over without a look.
    let mut ids: HashMap<&str, u32> = HashMap::new();
    let mut intern = |f: usize, r: &Run| -> Vec<u32> {
        files[f].hunks[r.h as usize].lines[r.start as usize..r.end as usize]
            .iter()
            .map(|l| {
                let n = ids.len() as u32;
                *ids.entry(l.text.trim()).or_insert(n)
            })
            .collect()
    };
    let added_ids: Vec<Vec<u32>> = added.iter().map(|&(af, ai)| intern(af, &reviews[af].runs[ai])).collect();
    let removed_ids: Vec<Vec<u32>> = removed.iter().map(|&(rf, ri)| intern(rf, &reviews[rf].runs[ri])).collect();
    let mut holding: HashMap<u32, Vec<u32>> = HashMap::new();
    for (k, a) in added_ids.iter().enumerate() {
        for &id in a {
            let at = holding.entry(id).or_default();
            if at.last() != Some(&(k as u32)) {
                at.push(k as u32);
            }
        }
    }
    let (mut shares, mut prev, mut cur, mut free) = (vec![false; added.len()], Vec::new(), Vec::new(), Vec::new());
    for (&(rf, ri), r_ids) in removed.iter().zip(&removed_ids) {
        let r_lines = lines_of(rf, &reviews[rf].runs[ri]);
        shares.iter_mut().for_each(|x| *x = false);
        for id in r_ids {
            for &k in holding.get(id).into_iter().flatten() {
                shares[k as usize] = true;
            }
        }
        // The longest block of lines both runs share, in any added run.
        let mut best: Option<(usize, usize, usize, usize, std::ops::Range<usize>)> = None;
        for (k, &(af, ai)) in added.iter().enumerate() {
            let a_ids = &added_ids[k];
            if !shares[k] || r_ids.len() * a_ids.len() > MOVE_MAX_CELLS || best.as_ref().is_some_and(|b| b.4.len() >= r_ids.len().min(a_ids.len())) {
                continue;
            }
            free.clear();
            free.resize(a_ids.len(), true);
            for u in used.get(&(af, ai)).into_iter().flatten() {
                free[u.clone()].iter_mut().for_each(|x| *x = false);
            }
            prev.clear();
            prev.resize(a_ids.len() + 1, 0usize);
            cur.clear();
            cur.resize(a_ids.len() + 1, 0usize);
            for i in 0..r_ids.len() {
                for j in 0..a_ids.len() {
                    cur[j + 1] = if free[j] && r_ids[i] == a_ids[j] { prev[j] + 1 } else { 0 };
                    let len = cur[j + 1];
                    if len > 0 && best.as_ref().is_none_or(|b| len > b.4.len()) {
                        best = Some((af, ai, i + 1 - len, j + 1 - len, 0..len));
                    }
                }
                std::mem::swap(&mut prev, &mut cur);
            }
        }
        let Some((af, ai, r0, a0, span)) = best else { continue };
        let a_lines = lines_of(af, &reviews[af].runs[ai]);
        let (block, slice) = (&r_lines[r0..r0 + span.end], &a_lines[a0..a0 + span.end]);
        // Blank lines at the ends aren't part of the block.
        let Some(core) = trim_blank(block) else { continue };
        let (block, slice) = (&block[core.clone()], &slice[core.clone()]);
        if !worth_moving(block) {
            continue;
        }
        let exact = slice == block;
        let lang_ok = !tokens::reads_indentation(files[rf].language()) && !tokens::reads_indentation(files[af].language());
        if !exact && !(lang_ok && dedent(slice) == dedent(block)) {
            continue;
        }
        let (r_range, a_range) = (r0 + core.start..r0 + core.end, a0 + core.start..a0 + core.end);
        used.entry((af, ai)).or_default().push(a_range.clone());
        let to_line = reviews[af].runs[ai].new.start + a_range.start + 1;
        let from_line = reviews[rf].runs[ri].old.start + r_range.start + 1;
        splits.push((rf, ri, r_range, Reason::MovedTo { file: af, line: to_line as u32, reindented: !exact }));
        splits.push((af, ai, a_range, Reason::MovedFrom { file: rf, line: from_line as u32, reindented: !exact }));
    }
    for (f, rev) in reviews.iter_mut().enumerate() {
        let mine: Vec<_> = splits.iter().filter(|s| s.0 == f).collect();
        if mine.is_empty() {
            continue;
        }
        let path = files[f].path();
        let mut runs = Vec::with_capacity(rev.runs.len() + mine.len() * 2);
        for (i, run) in rev.runs.iter().enumerate() {
            let mut cuts: Vec<(std::ops::Range<usize>, Reason)> = mine.iter().filter(|s| s.1 == i).map(|s| (s.2.clone(), s.3)).collect();
            if cuts.is_empty() {
                runs.push(run.clone());
                continue;
            }
            cuts.sort_by_key(|c| c.0.start);
            let removed = only(f, run, LineKind::Removed);
            let mut at = 0;
            let n = run.lines() as usize;
            let mut piece = |a: usize, b: usize, proof: Option<Reason>| {
                if a >= b {
                    return;
                }
                let (start, end) = (run.start + a as u32, run.start + b as u32);
                let lines = &files[f].hunks[run.h as usize].lines[start as usize..end as usize];
                let (old, new) = if removed {
                    (run.old.start + a..run.old.start + b, run.new.start..run.new.start)
                } else {
                    (run.old.start..run.old.start, run.new.start + a..run.new.start + b)
                };
                runs.push(Run { h: run.h, start, end, old, new, id: run_id(path, lines), proof });
            };
            for (range, reason) in cuts {
                piece(at, range.start, None);
                piece(range.start, range.end, Some(reason));
                at = range.end;
            }
            piece(at, n, None);
        }
        rev.runs = runs;
    }
}

/// The lines without blank lines at either end, unless nothing is left.
fn trim_blank(lines: &[&str]) -> Option<std::ops::Range<usize>> {
    let a = lines.iter().position(|l| !l.trim().is_empty())?;
    let b = lines.iter().rposition(|l| !l.trim().is_empty())? + 1;
    Some(a..b)
}

fn worth_moving(block: &[&str]) -> bool {
    let solid = block.iter().filter(|l| !l.trim().is_empty()).count();
    let chars: usize = block.iter().map(|l| l.chars().filter(|c| !c.is_whitespace()).count()).sum();
    block.len() >= MOVE_MIN_LINES && solid >= 2 && chars >= MOVE_MIN_CHARS
}

/// The lines with their common indentation taken off.
fn dedent<'a>(lines: &[&'a str]) -> Vec<&'a str> {
    let indent = lines.iter().filter(|l| !l.trim().is_empty()).map(|l| l.len() - l.trim_start().len()).min().unwrap_or(0);
    lines.iter().map(|l| if l.trim().is_empty() { "" } else { &l[indent..] }).collect()
}

fn run_id(path: &str, lines: &[super::model::Line]) -> RunId {
    let mut id = Fnv::new();
    id.write(path.as_bytes());
    id.write(&[0]);
    for l in lines {
        id.write(if l.kind == LineKind::Removed { b"-" } else { b"+" });
        id.write(l.text.as_bytes());
        id.write(b"\n");
    }
    RunId(id.0)
}

/// FNV-1a, 64-bit: a hash that is the same in every build, for ids an app stores.
struct Fnv(u64);

impl Fnv {
    fn new() -> Fnv {
        Fnv(0xcbf2_9ce4_8422_2325)
    }

    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 ^= u64::from(b);
            self.0 = self.0.wrapping_mul(0x0100_0000_01b3);
        }
    }
}

#[cfg(test)]
#[path = "review/tests.rs"]
mod tests;
