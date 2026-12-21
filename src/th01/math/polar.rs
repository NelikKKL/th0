//! Port of th01/math/polar.hpp
//!
//! ZUN quirk: All of these functions are inaccurate for negative sine and
//! cosine values. Unlike regular division which always rounds toward zero,
//! arithmetic right shifts round away from zero for negative inputs. This
//! results in slightly smaller negative coordinates than their corresponding
//! positive ones, which breaks many perfect symmetries intended by game code.
//! (Rust's `>>` on signed integers is arithmetic too, so this carries over.)
//!
//! TODO(port): `polar_x_fast_unsafe()` / `polar_y_fast_unsafe()` (table
//! access by byte offset) are not ported yet; they are only used by boss code.

use crate::libs::master_lib::sin8::*;
use crate::pc98::*;

/// `polar_x<P, T>()` for `P = pixel_t`.
pub fn polar_x(center: pixel_t, radius: pixel_t, angle: i32) -> pixel_t {
    ((((radius as i32) * (cos8(angle) as i32)) >> 8) + (center as i32)) as pixel_t
}

/// `polar_y<P, T>()` for `P = pixel_t`.
pub fn polar_y(center: pixel_t, radius: pixel_t, angle: i32) -> pixel_t {
    ((((radius as i32) * (sin8(angle) as i32)) >> 8) + (center as i32)) as pixel_t
}

pub fn polar_x_fast(center: pixel_t, radius: pixel_t, angle: u8) -> pixel_t {
    ((((radius as i32) * (cos_table_8(angle as usize) as i32)) >> 8) + (center as i32)) as pixel_t
}

pub fn polar_y_fast(center: pixel_t, radius: pixel_t, angle: u8) -> pixel_t {
    ((((radius as i32) * (sin_table_8(angle as usize) as i32)) >> 8) + (center as i32)) as pixel_t
}
