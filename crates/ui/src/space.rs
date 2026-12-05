//! Spacing: a 4-point scale. Padding, gaps and margins come from here; a value that isn't on
//! the scale is a sign the layout wants a different step, not a new number.

/// 0: set from the Studio on 2026-12-05 (was 2).
pub const S0_5: f32 = 2.0;
/// 4
pub const S1: f32 = 4.0;
/// 6
pub const S1_5: f32 = 6.0;
/// 8
pub const S2: f32 = 8.0;
/// 12
pub const S3: f32 = 12.0;
/// 16
pub const S4: f32 = 16.0;
/// 20
pub const S5: f32 = 20.0;
/// 24
pub const S6: f32 = 24.0;
/// 32
pub const S8: f32 = 32.0;
/// 40
pub const S10: f32 = 40.0;
/// 64
pub const S16: f32 = 64.0;


crate::live::lookups!("space", s0_5 = S0_5, s1 = S1, s1_5 = S1_5, s2 = S2, s3 = S3, s4 = S4, s5 = S5, s6 = S6, s8 = S8, s10 = S10, s16 = S16);
