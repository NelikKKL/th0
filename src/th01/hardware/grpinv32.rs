//! Port of th01/hardware/grpinv32.cpp and grpinv32.hpp

use crate::pc98::*;
use crate::planar::*;
use crate::th01::math::polar::{polar_x, polar_y};

pub const ENTRANCE_RING_STACK: i16 = 4;
pub const ENTRANCE_RING_SQUARES: i16 = 32;

/// Inverts the 32×32 square at (⌊left/8⌋*8, top) on the given VRAM `plane`.
/// Returns true if the square is not fully within the boundaries of VRAM and
/// was not inverted, false otherwise.
pub fn graph_invert_32x32_8(left: screen_x_t, top: vram_y_t, plane: usize) -> bool {
    let mut vram_offset: vram_offset_t = vram_offset_shift(left, top);

    if (left < 0) || (top < 0) || (left >= (RES_X - 32)) || (top >= (RES_Y - 32)) {
        return true;
    }

    for _y in 0..32 {
        let d: u32 = vram_chunk::<u32>(plane, vram_offset);
        vram_put::<u32>(plane, vram_offset, d ^ 0xFFFF_FFFF);
        vram_offset = vram_offset.wrapping_add(ROW_SIZE as i16);
    }
    false
}

// Expanding 4-stack, 32-square boss entrance rings
// ------------------------------------------------
// Final part of Kikuri's and Sariel's entrance animation.

/// Inverts all squares of all rings, and returns how many of them were
/// completely offscreen.
fn entrance_rings_invert(radius_base: pixel_t) -> i16 {
    let mut offscreen = 0;
    for i in ENTRANCE_RING_SQUARES..((1 + ENTRANCE_RING_STACK) * ENTRANCE_RING_SQUARES) {
        let radius = radius_base * (i / ENTRANCE_RING_SQUARES);
        let angle = (i as i32) * (0x100 / ENTRANCE_RING_SQUARES as i32);
        // (Yes, Y for the left coordinate, and X for the top one.)
        if graph_invert_32x32_8(
            polar_y((RES_X / 2) - (32 / 2), radius, angle),
            polar_x(((RES_Y / 2) - 4) - (32 / 2), radius, angle),
            PL_R,
        ) {
            offscreen += 1;
        }
    }
    offscreen
}

/// `entrance_rings_update_and_render()`. Returns true once all squares have
/// left the screen.
pub fn entrance_rings_update_and_render(
    radius_base: &mut pixel_t,
    frame: i16,
    radius_base_initial: pixel_t,
    frame_first: i16,
) -> bool {
    if frame == frame_first {
        *radius_base = radius_base_initial;
    } else if frame == (frame_first + 1) {
        entrance_rings_invert(*radius_base);
    } else if frame > (frame_first + 1) && (frame % 4) == 0 {
        // "Un-invert" the previous frame
        entrance_rings_invert(*radius_base);
        *radius_base += 16;
        return entrance_rings_invert(*radius_base)
            >= (ENTRANCE_RING_STACK * ENTRANCE_RING_SQUARES);
    }
    false
}
