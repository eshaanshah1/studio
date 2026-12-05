//! Values being tried in place of the library's, so the Studio can tune tokens across a running
//! app. Apps read tokens through the lookup functions (`space::s2()`, `radius::sm()`,
//! `text::body()`), which give the library's value unless one is being tried.
//!
//! Keys are `space.S2`, `radius.SM` and `text.body`: the module and the constant or role.

use std::cell::RefCell;
use std::collections::BTreeMap;

use rune::TextStyle;

std::thread_local! {
    static TRIED: RefCell<BTreeMap<String, f32>> = const { RefCell::new(BTreeMap::new()) };
}

/// Replaces every value being tried (the Studio calls this at the top of each view).
pub fn set(tried: &BTreeMap<String, f32>) {
    TRIED.with(|t| t.borrow_mut().clone_from(tried));
}

/// A number token: the value being tried under `key`, else `default`.
pub fn num(key: &str, default: f32) -> f32 {
    TRIED.with(|t| t.borrow().get(key).copied()).unwrap_or(default)
}

/// A text style with any size being tried under `key`; the line height keeps its proportion,
/// on whole points.
pub fn style(key: &str, base: TextStyle) -> TextStyle {
    match TRIED.with(|t| t.borrow().get(key).copied()) {
        Some(size) => TextStyle { size, line_height: (size * base.line_height / base.size).round(), ..base },
        None => base,
    }
}

/// Lookup functions for number constants: `lookups!("space", s2 = S2, ..)`.
macro_rules! lookups {
    ($module:literal, $($f:ident = $c:ident),* $(,)?) => {
        $(
            #[doc = concat!("[`", stringify!($c), "`], or the value the Studio is trying.")]
            pub fn $f() -> f32 {
                crate::live::num(concat!($module, ".", stringify!($c)), $c)
            }
        )*
        /// Every step, smallest first: its name and the library's value.
        pub const STEPS: &[(&str, f32)] = &[$((stringify!($c), $c)),*];
    };
}
pub(crate) use lookups;
