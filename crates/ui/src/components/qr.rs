//! A code to scan: a QR code's modules, dark on the light page's surface whatever the
//! appearance, with a quiet zone, so a camera reads it. The app hands the modules (the daemon
//! draws them), row by row.

use rune::{Color, El, col, el, row};

use crate::color::Colors;
use crate::{radius, space};

/// `modules[y][x]` is dark; drawn `size` points across.
pub fn qr(modules: &[Vec<bool>], size: f32) -> El {
    let light = Colors::new(false);
    let n = modules.iter().map(Vec::len).max().unwrap_or(1).max(1);
    let cell = size / n as f32;
    let mut grid = col().key("qr").role("img").label("Code to scan");
    for line in modules {
        let mut r = row();
        for &dark in line {
            r = r.child(el().size(cell, cell).fill(if dark { light.text } else { Color::TRANSPARENT }));
        }
        grid = grid.child(r);
    }
    el().padding(space::s3()).radius(radius::md()).fill(light.surface).child(grid)
}

/// Modules from the half-block text a terminal draws a code with (`█`, `▀`, `▄` and spaces, two
/// rows of modules to a line), its blank margin trimmed.
pub fn modules_from_blocks(drawn: &str) -> Vec<Vec<bool>> {
    let mut rows: Vec<Vec<bool>> = Vec::new();
    for line in drawn.lines() {
        let (mut top, mut bottom) = (Vec::new(), Vec::new());
        for ch in line.chars() {
            let (t, b) = match ch {
                '█' => (true, true),
                '▀' => (true, false),
                '▄' => (false, true),
                _ => (false, false),
            };
            top.push(t);
            bottom.push(b);
        }
        rows.push(top);
        rows.push(bottom);
    }
    let any = |r: &Vec<bool>| r.iter().any(|d| *d);
    while rows.last().is_some_and(|r| !any(r)) {
        rows.pop();
    }
    let first = rows.iter().position(any).unwrap_or(0);
    rows.drain(..first);
    let left = rows.iter().filter_map(|r| r.iter().position(|d| *d)).min().unwrap_or(0);
    let right = rows.iter().filter_map(|r| r.iter().rposition(|d| *d)).max().unwrap_or(0);
    rows.into_iter().map(|r| (left..=right).map(|x| r.get(x).copied().unwrap_or(false)).collect()).collect()
}

#[cfg(test)]
mod tests {
    use super::modules_from_blocks;

    #[test]
    fn half_blocks_read_as_two_rows_each() {
        let m = modules_from_blocks("      \n  █▀▄ \n      \n");
        assert_eq!(m, vec![vec![true, true, false], vec![true, false, true]]);
    }
}
