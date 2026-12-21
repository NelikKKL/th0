//! Port of th01/hardware/egcwave.cpp

use super::egcrect::egc_copy_rect_1_to_0_16;
use crate::pc98::*;
use crate::th01::math::wave::wave_x;

/// Applies a wave function with the given `len`, `amp`, and `phase`
/// parameters to the starting X coordinate of each row inside a rectangle
/// and blits the resulting rows from VRAM page 1 to the same position on
/// VRAM page 0. See egcwave.hpp for the exact bounds.
pub fn egc_wave_unput(
    left: screen_x_t,
    top: vram_y_t,
    len: i16,
    amp: pixel_t,
    phase: i16,
    w: pixel_t,
    h: pixel_t,
) {
    let mut t: i16 = phase;
    let mut y: pixel_t = 0;
    while y < h {
        let x: screen_x_t = wave_x(amp, t).wrapping_add(left);
        t = t.wrapping_add(0x100 / len);
        egc_copy_rect_1_to_0_16(x, top.wrapping_add(y), w, 1);
        y += 1;
    }
}
