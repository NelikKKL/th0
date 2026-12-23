//! Port of th01/hardware/grpinv32.cpp and grpinv32.hpp
//!
//! TODO(port): the `entrance_ring_*` macros are ported with the boss code
//! that uses them (Kikuri, Sariel).

use crate::pc98::*;
use crate::planar::*;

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
