//! Port of th01/formats/ptn_0to1.cpp

use super::ptn_data::*;
use crate::pc98::*;
use crate::planar::*;
use crate::th01::hardware::graph::graph_accesspage_func;

/// Copies the 32×32 pixels starting at (⌊left/8⌋*8, top) from VRAM page 0 to
/// VRAM page 1.
pub fn ptn_copy_8_0_to_1(left: screen_x_t, top: vram_y_t) {
    let mut vram_offset: vram_offset_t = vram_offset_shift(left, top);
    for _y in 0..PTN_H {
        graph_accesspage_func(0);
        let row: Planar<u32> = vram_snap_planar(vram_offset);
        graph_accesspage_func(1);
        vram_put_planar(vram_offset, &row);
        vram_offset = vram_offset.wrapping_add(ROW_SIZE as i16);
    }
    graph_accesspage_func(0);
}
