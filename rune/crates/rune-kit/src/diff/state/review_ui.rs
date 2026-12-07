//! What a review folds and why, as the state shows it: runs folded for a reason, files folded
//! by rule, runs seen before, and the raw view that folds nothing.

use super::{DiffState, Row};
use crate::diff::review::{self, Attributes, FileRule, Reason, Run, RunId};

impl DiffState {
    /// Show every line, folding nothing for a reason and no file by rule (or fold them again).
    /// Folds the reviewer opened or closed by hand stay as they were.
    pub fn set_raw(&mut self, raw: bool) {
        if self.raw == raw {
            return;
        }
        self.raw = raw;
        for (u, r) in self.ui.iter_mut().zip(&self.review) {
            if r.rule.is_some() {
                u.collapsed = !raw;
            }
        }
        self.rebuild();
    }

    /// Whether every line shows ([`DiffState::set_raw`]).
    pub fn raw(&self) -> bool {
        self.raw
    }

    /// Fold the runs with these ids as [`Reason::Seen`]: the ones the reviewer has read, kept by
    /// the app between versions of a change. Ids hash a run's file and lines, not where it is,
    /// so they survive a rebase or force-push.
    pub fn set_seen(&mut self, ids: impl IntoIterator<Item = RunId>) {
        self.seen = ids.into_iter().collect();
        self.rebuild();
    }

    /// The id of every run of changed lines, in order, for the app to keep as seen.
    pub fn run_ids(&self) -> Vec<RunId> {
        self.review.iter().flat_map(|r| r.runs.iter().map(|r| r.id)).collect()
    }

    /// Read the repository's `.gitattributes` (`linguist-generated`, `linguist-vendored`) for
    /// which files fold by rule. Pass the base branch's, so a change can't mark its own files
    /// generated.
    pub fn set_attributes(&mut self, gitattributes: &str) {
        self.attrs = Attributes::parse(gitattributes);
        review::rules(&self.files, &self.attrs, &mut self.review);
        for (u, r) in self.ui.iter_mut().zip(&self.review) {
            u.collapsed = r.rule.is_some() && !self.raw;
        }
        self.rebuild();
    }

    /// The rule `file` folds under, if any.
    pub fn file_rule(&self, file: usize) -> Option<FileRule> {
        self.review.get(file)?.rule
    }

    /// Why run `run` of `file` folds, unless it doesn't or the view is raw.
    pub fn fold_reason(&self, file: usize, run: usize) -> Option<Reason> {
        if self.raw {
            return None;
        }
        let r = self.review.get(file)?.runs.get(run)?;
        // What was proven says more than having seen it: a seen move still says where it went.
        r.proof.or_else(|| self.seen.contains(&r.id).then_some(Reason::Seen))
    }

    /// How many lines of `file` are folded for a reason.
    pub fn folded_lines(&self, file: usize) -> u32 {
        let Some(r) = self.review.get(file) else { return 0 };
        r.runs.iter().enumerate().filter(|(i, _)| self.fold_reason(file, *i).is_some() && !self.fold_open(file, *i)).map(|(_, r)| r.lines()).sum()
    }

    /// Whether run `run` of `file` is folded for a reason and opened.
    pub fn fold_open(&self, file: usize, run: usize) -> bool {
        self.ui.get(file).and_then(|u| u.opened.get(run)).copied().unwrap_or(false)
    }

    /// Open or close the fold of run `run` of `file` (and the runs folded with it in one row).
    pub fn set_fold_open(&mut self, file: usize, run: usize, open: bool) {
        let group = self.fold_group(file, run);
        let Some(u) = self.ui.get_mut(file) else { return };
        let mut changed = false;
        for o in u.opened.get_mut(group).into_iter().flatten() {
            changed |= *o != open;
            *o = open;
        }
        if changed {
            self.rebuild();
        }
    }

    /// The runs that fold in one row with run `run` of `file`: it and the runs right after it in
    /// its hunk, line on line, folded for the same reason (not a move, whose rows each name
    /// their other end).
    pub(crate) fn fold_group(&self, file: usize, run: usize) -> std::ops::Range<usize> {
        let Some(runs) = self.review.get(file).map(|r| &r.runs) else { return run..run };
        let Some(reason) = self.fold_reason(file, run) else { return run..run + 1 };
        let mut end = run + 1;
        if !matches!(reason, Reason::MovedTo { .. } | Reason::MovedFrom { .. }) {
            while end < runs.len() && runs[end].h == runs[end - 1].h && runs[end].start == runs[end - 1].end && self.fold_reason(file, end) == Some(reason) {
                end += 1;
            }
        }
        run..end
    }

    /// The run at the other end of the move run `run` of `file` folds as.
    pub(crate) fn move_counterpart(&self, file: usize, run: usize) -> Option<(usize, usize)> {
        let (other, line, from) = match self.review.get(file)?.runs.get(run)?.proof? {
            Reason::MovedTo { file, line, .. } => (file, line, false),
            Reason::MovedFrom { file, line, .. } => (file, line, true),
            _ => return None,
        };
        let i = self.review.get(other)?.runs.iter().position(|r| match r.proof {
            // The lines it removes start where these were added from, or the lines it adds start
            // where these went.
            Some(Reason::MovedTo { file: f, .. }) if from => f == file && r.old.start as u32 + 1 == line,
            Some(Reason::MovedFrom { file: f, .. }) if !from => f == file && r.new.start as u32 + 1 == line,
            _ => false,
        })?;
        Some((other, i))
    }

    /// How many lines the fold row of run `run` of `file` stands for.
    pub(crate) fn run_lines(&self, file: usize, run: usize) -> u32 {
        let Some(r) = self.review.get(file) else { return 0 };
        r.runs.get(self.fold_group(file, run)).map_or(0, |g| g.iter().map(Run::lines).sum())
    }

    /// The fold rows of hunk `h` of file `f`: each one's first run, the lines it spans, and
    /// whether it's open.
    pub(super) fn folds_in(&self, f: usize, h: u32) -> Vec<(u32, u32, u32, bool)> {
        let Some(r) = self.review.get(f) else { return Vec::new() };
        let mut out = Vec::new();
        let mut i = 0;
        while i < r.runs.len() {
            if r.runs[i].h != h || self.fold_reason(f, i).is_none() {
                i += 1;
                continue;
            }
            let g = self.fold_group(f, i);
            out.push((i as u32, r.runs[i].start, r.runs[g.end - 1].end, self.fold_open(f, i)));
            i = g.end;
        }
        out
    }

    /// Hunk `h`'s rows as `rows` lays them out, with folded runs replaced by (or, when open,
    /// headed by) their fold row.
    pub(super) fn fold_rows(&self, f: u32, h: u32, rows: impl Iterator<Item = (u32, Row)>, out: &mut Vec<Row>) {
        let folds = self.folds_in(f as usize, h);
        if folds.is_empty() {
            out.extend(rows.map(|(_, r)| r));
            return;
        }
        let mut shown = vec![false; folds.len()];
        for (line, row) in rows {
            if let Some(k) = folds.iter().position(|&(_, a, b, _)| (a..b).contains(&line)) {
                let (run, _, _, open) = folds[k];
                if !shown[k] {
                    shown[k] = true;
                    out.push(Row::Fold { f, run });
                }
                if !open {
                    continue;
                }
            }
            out.push(row);
        }
    }
}
