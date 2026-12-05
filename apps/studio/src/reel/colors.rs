//! Making palettes, Coolors-style: every role gets a value, made in role order from the ones
//! before it, and a locked role keeps the value it had. So locking the background keeps the
//! greys tinted like it, and locking the accent keeps the ink on it readable.

use studio_ui::color::Oklch;

/// The roles a generated palette fills, and the group each is shown under.
pub struct Role {
    pub id: &'static str,
    pub group: &'static str,
}

pub const ROLES: [Role; 11] = [
    Role { id: "background", group: "Surfaces" },
    Role { id: "surface", group: "Surfaces" },
    Role { id: "foreground", group: "Ink" },
    Role { id: "muted-foreground", group: "Ink" },
    Role { id: "faint-foreground", group: "Ink" },
    Role { id: "border", group: "Edges" },
    Role { id: "accent", group: "Accent" },
    Role { id: "accent-foreground", group: "Accent" },
    Role { id: "success", group: "Status" },
    Role { id: "warning", group: "Status" },
    Role { id: "danger", group: "Status" },
];

pub const N: usize = ROLES.len();

/// A value for every role, in [`ROLES`] order.
pub type Palette = [Oklch; N];

pub fn index(id: &str) -> usize {
    ROLES.iter().position(|r| r.id == id).expect("a colour role")
}

/// A new palette for one appearance. `prev` and `locks` are per role; `rand` gives `0..1`.
pub fn generate(dark: bool, prev: Option<&Palette>, locks: &[bool; N], rand: &mut impl FnMut() -> f32) -> Palette {
    let mut out = [Oklch::new(0.0, 0.0, 0.0); N];
    let mut r = |a: f32, b: f32| a + rand() * (b - a);
    let take = |out: &mut Palette, id: &str, v: Oklch| {
        let i = index(id);
        out[i] = match prev {
            Some(p) if locks[i] => p[i],
            _ => v,
        };
        out[i]
    };

    // Background: mostly pure or barely tinted greys, sometimes a clear tint.
    let tint = match r(0.0, 4.0) as u32 {
        0 | 1 => 0.0,
        2 => r(0.004, 0.012),
        _ => r(0.012, 0.03),
    };
    let hue = r(0.0, 360.0);
    let bg = if dark { Oklch::new(r(0.10, 0.24), tint, hue) } else { Oklch::new(r(0.95, 1.0), tint * 0.6, hue) };
    let bg = take(&mut out, "background", bg);
    let grey = |l: f32, k: f32| Oklch::new(l.clamp(0.0, 1.0), bg.c * k, bg.h);

    let surface = if dark {
        grey(bg.l + r(0.015, 0.07), 1.0)
    } else if r(0.0, 1.0) < 0.5 {
        Oklch::new(1.0, 0.0, 0.0)
    } else {
        grey(bg.l - r(0.015, 0.05), 1.0)
    };
    take(&mut out, "surface", surface);

    let fg = if dark { grey(r(0.88, 0.99), 0.5) } else { grey(r(0.12, 0.30), 0.6) };
    let fg = take(&mut out, "foreground", fg);
    let between = |t: f32| grey(bg.l + (fg.l - bg.l) * t, 0.7);
    take(&mut out, "muted-foreground", between(r(0.55, 0.78)));
    take(&mut out, "faint-foreground", between(r(0.30, 0.48)));
    let edge = if dark { 1.0 } else { -1.0 } * r(0.05, 0.18);
    take(&mut out, "border", grey(bg.l + edge, 1.0));

    // Accent: one in four palettes has none, and the ink stands in.
    let accent = if r(0.0, 1.0) < 0.25 {
        fg
    } else {
        let l = if dark { r(0.60, 0.82) } else { r(0.45, 0.66) };
        Oklch::new(l, r(0.10, 0.24), r(0.0, 360.0))
    };
    let accent = take(&mut out, "accent", accent);
    let on = if accent.l > 0.68 { Oklch::new(r(0.12, 0.22), accent.c * 0.25, accent.h) } else { Oklch::new(r(0.97, 1.0), 0.0, 0.0) };
    take(&mut out, "accent-foreground", on);

    for (id, h0, h1) in [("success", 135.0, 165.0), ("warning", 60.0, 90.0), ("danger", 15.0, 35.0)] {
        let l = if dark { r(0.66, 0.80) } else { r(0.50, 0.62) };
        let v = Oklch::new(l, r(0.10, 0.20), r(h0, h1));
        take(&mut out, id, v);
    }
    out
}

/// The palette as CSS custom properties, marking the locked roles.
pub fn css(p: &Palette, locks: &[bool; N]) -> String {
    ROLES
        .iter()
        .enumerate()
        .map(|(i, r)| format!("--{}: {};{}", r.id, p[i].css(), if locks[i] { " /* locked */" } else { "" }))
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rng() -> impl FnMut() -> f32 {
        let mut s = 0x2545_F491_4F6C_DD1Du64;
        move || {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            (s >> 40) as f32 / (1u64 << 24) as f32
        }
    }

    #[test]
    fn locked_roles_keep_their_values() {
        let mut r = rng();
        let a = generate(true, None, &[false; N], &mut r);
        let mut locks = [false; N];
        locks[index("background")] = true;
        locks[index("accent")] = true;
        for _ in 0..20 {
            let b = generate(true, Some(&a), &locks, &mut r);
            assert_eq!(b[index("background")], a[index("background")]);
            assert_eq!(b[index("accent")], a[index("accent")]);
        }
    }

    #[test]
    fn ink_reads_on_the_background() {
        let mut r = rng();
        for dark in [true, false] {
            for _ in 0..50 {
                let p = generate(dark, None, &[false; N], &mut r);
                let (bg, fg) = (p[index("background")], p[index("foreground")]);
                assert!((fg.l - bg.l).abs() > 0.55, "{dark}: {bg:?} {fg:?}");
            }
        }
    }
}
