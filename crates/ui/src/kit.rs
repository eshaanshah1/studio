//! The Studio's tokens as a rune-kit [`Kit`], so rune-kit's larger views (the diff view, and
//! whatever follows) draw in the Studio's look instead of their own.

use rune_kit::Kit;

use crate::color::Colors;

/// A [`Kit`] for one appearance, its palette replaced by the Studio's tokens. Colours rune-kit
/// needs that the Studio hasn't decided yet keep rune-kit's neutral values.
pub fn kit(c: &Colors) -> Kit {
    let mut k = Kit::neutral(c.dark);
    let p = &mut k.c;
    p.page = c.background;
    p.bg_base = c.surface;
    p.bg_deep = c.background;
    p.layer_01 = c.background;
    p.text_base = c.text;
    p.text_strong = c.text;
    p.text_muted = c.text_muted;
    p.text_weak = c.text_muted;
    p.text_faint = c.text_faint;
    p.icon_base = c.text;
    p.icon_muted = c.text_muted;
    p.icon_faint = c.text_faint;
    p.border_weak = c.border;
    p.border_muted = c.border;
    p.border_base = c.border;
    p.hover = c.hover;
    p.info.icon = c.caret;
    p.info.fg = c.caret;
    p.bg_accent = c.accent;
    p.text_accent = c.caret;
    k
}
