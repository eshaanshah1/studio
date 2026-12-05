//! Corner radii: four steps, from small controls to large cards. Round things (switch thumbs,
//! dots) use half their height instead.

/// Controls: buttons, inputs, the switch, and segments and chips inside other controls.
pub const SM: f32 = 6.0;
/// Rows, menus, the track around segments.
pub const MD: f32 = 8.0;
/// Panels, swatches, code blocks.
pub const LG: f32 = 12.0;
/// Cards and the frames around previews.
pub const XL: f32 = 16.0;


crate::live::lookups!("radius", sm = SM, md = MD, lg = LG, xl = XL);

/// What each step is for, for the Studio.
pub fn job(name: &str) -> &'static str {
    match name {
        "SM" => "Buttons, inputs, the switch, segments.",
        "MD" => "Rows, menus, the segmented track.",
        "LG" => "Panels, swatches, code blocks.",
        _ => "Cards and the frames around previews.",
    }
}
