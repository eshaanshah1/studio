//! The reel: palettes, Coolors-style. Space makes a new one, locked colours stay put, ← → walk
//! the history, and playing makes a new one every so often, so you can stop on one that catches
//! your eye. Each appearance keeps its own palette, locks and history, saved across launches.

pub mod colors;
pub mod page;

use colors::{N, Palette};
use studio_ui::color::Oklch;

/// How many palettes each history keeps.
pub const HISTORY: usize = 60;
/// Seconds per palette the speed control cycles through.
pub const SPEEDS: [f64; 4] = [0.5, 1.0, 2.0, 4.0];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Side {
    pub history: Vec<Palette>,
    pub at: usize,
    pub locks: [bool; N],
}

pub struct Reel {
    /// Dark at 0, light at 1.
    pub sides: [Side; 2],
    /// The appearance on show when set; otherwise the Studio's.
    pub dark: Option<bool>,
    /// The appearance the page last drew, for keys and the clock, which don't see the window.
    pub shown: std::cell::Cell<bool>,
    pub playing: bool,
    /// Index into [`SPEEDS`].
    pub speed: usize,
    pub due: Option<f64>,
    rng: u64,
}

impl Default for Reel {
    fn default() -> Self {
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64) | 1;
        let mut r = Reel { sides: Default::default(), dark: None, shown: std::cell::Cell::new(true), playing: false, speed: 1, due: None, rng: seed };
        if let Some(sides) = load() {
            r.sides = sides;
        }
        for dark in [true, false] {
            if r.side(dark).history.is_empty() {
                r.generate(dark);
            }
        }
        r
    }
}

impl Reel {
    pub fn side(&self, dark: bool) -> &Side {
        &self.sides[usize::from(!dark)]
    }

    pub fn palette(&self, dark: bool) -> Palette {
        let s = self.side(dark);
        s.history[s.at]
    }

    pub fn seconds(&self) -> f64 {
        SPEEDS[self.speed % SPEEDS.len()]
    }

    /// A new palette from the one on show, keeping the locked colours.
    pub fn generate(&mut self, dark: bool) {
        let mut seed = self.rng;
        let mut rand = || {
            // xorshift64*
            seed ^= seed >> 12;
            seed ^= seed << 25;
            seed ^= seed >> 27;
            ((seed.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 40) as f32) / (1u64 << 24) as f32
        };
        let s = &mut self.sides[usize::from(!dark)];
        let prev = s.history.get(s.at).copied();
        let p = colors::generate(dark, prev.as_ref(), &s.locks, &mut rand);
        self.rng = seed;
        s.history.truncate(s.at + 1);
        s.history.push(p);
        if s.history.len() > HISTORY {
            s.history.remove(0);
        }
        s.at = s.history.len() - 1;
        save(&self.sides);
    }

    pub fn step(&mut self, dark: bool, by: isize) {
        let s = &mut self.sides[usize::from(!dark)];
        s.at = (s.at as isize + by).clamp(0, s.history.len() as isize - 1) as usize;
        save(&self.sides);
    }

    pub fn show(&mut self, dark: bool, at: usize) {
        self.pause();
        let s = &mut self.sides[usize::from(!dark)];
        s.at = at.min(s.history.len() - 1);
        save(&self.sides);
    }

    pub fn toggle_lock(&mut self, dark: bool, role: usize) {
        let s = &mut self.sides[usize::from(!dark)];
        s.locks[role] = !s.locks[role];
        save(&self.sides);
    }

    pub fn toggle(&mut self) {
        self.playing = !self.playing;
        self.due = None;
    }

    pub fn pause(&mut self) {
        self.playing = false;
        self.due = None;
    }

    /// Makes a new palette every [`Self::seconds`] while playing; true when one came.
    pub fn tick(&mut self, dark: bool, clock: f64, tx: &mut rune::Tx) -> bool {
        if !self.playing {
            return false;
        }
        let every = self.seconds();
        match self.due {
            Some(due) if clock < due => {
                tx.wake_at(due);
                false
            }
            _ => {
                self.generate(dark);
                self.due = Some(clock + every);
                tx.wake_at(clock + every);
                true
            }
        }
    }
}

/// Where the histories and locks live between launches (a hot-reload relaunch included).
fn path() -> Option<std::path::PathBuf> {
    if cfg!(test) {
        return None;
    }
    let home = std::env::var_os("HOME")?;
    Some(std::path::Path::new(&home).join("Library/Application Support/studio/palettes.txt"))
}

/// One line per side: locks as 0/1, the index on show, then each palette's l c h triples.
fn save(sides: &[Side; 2]) {
    let Some(path) = path() else { return };
    let mut out = String::new();
    for s in sides {
        let locks: String = s.locks.iter().map(|&l| if l { '1' } else { '0' }).collect();
        out.push_str(&format!("{locks} {}", s.at));
        for p in &s.history {
            out.push_str(" |");
            for o in p {
                out.push_str(&format!(" {} {} {}", o.l, o.c, o.h));
            }
        }
        out.push('\n');
    }
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(path, out);
}

fn load() -> Option<[Side; 2]> {
    let text = std::fs::read_to_string(path()?).ok()?;
    let mut sides: [Side; 2] = Default::default();
    for (side, line) in sides.iter_mut().zip(text.lines()) {
        let mut parts = line.split(" |");
        let mut head = parts.next()?.split_whitespace();
        let locks = head.next()?;
        if locks.len() != N {
            return None;
        }
        for (l, ch) in side.locks.iter_mut().zip(locks.chars()) {
            *l = ch == '1';
        }
        side.at = head.next()?.parse().ok()?;
        for part in parts {
            let v: Vec<f32> = part.split_whitespace().filter_map(|x| x.parse().ok()).collect();
            if v.len() != N * 3 {
                return None;
            }
            side.history.push(std::array::from_fn(|i| Oklch::new(v[i * 3], v[i * 3 + 1], v[i * 3 + 2])));
        }
        side.at = side.at.min(side.history.len().saturating_sub(1));
    }
    Some(sides)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reel() -> Reel {
        let mut r = Reel { sides: Default::default(), dark: None, shown: std::cell::Cell::new(true), playing: false, speed: 1, due: None, rng: 7 };
        r.generate(true);
        r
    }

    #[test]
    fn history_walks_and_new_palettes_cut_the_future() {
        let mut r = reel();
        r.generate(true);
        r.generate(true);
        assert_eq!(r.side(true).at, 2);
        r.step(true, -2);
        assert_eq!(r.side(true).at, 0);
        r.generate(true);
        assert_eq!((r.side(true).history.len(), r.side(true).at), (2, 1));
    }

    #[test]
    fn palettes_differ_from_one_to_the_next() {
        let mut r = reel();
        r.generate(true);
        assert_ne!(r.side(true).history[0], r.side(true).history[1]);
    }
}
