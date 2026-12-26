//! Port of th01/main/bullet/pellet_c.cpp: pellet delay clouds.

use crate::pc98::*;
use crate::planar::*;
use crate::th01::hardware::graph::{graph_accesspage_func, grcg_off_func, grcg_setcolor_rmw};
use crate::th01::sprites::pellet_c::{sPELLET_CLOUD, PELLET_CLOUD_H};

/// Displays a pellet delay cloud [cel] in the given [col] at
/// (⌊left/8⌋*8, top).
pub fn pellet_cloud_put_8(left: screen_x_t, top: vram_y_t, col: vc2, cel: i16) {
    let mut vram_offset: vram_offset_t = vram_offset_shift(left, top);

    grcg_setcolor_rmw(col);
    for y in 0..PELLET_CLOUD_H as usize {
        let dots = sPELLET_CLOUD[cel as usize][y];
        if dots != 0 {
            grcg_put(vram_offset, dots);
        }
        vram_offset = vram_offset.wrapping_add(ROW_SIZE as i16);
    }
    grcg_off_func();
}

/// Restores the pixels of the given pellet delay cloud [cel] from VRAM page 1.
pub fn pellet_cloud_unput_8(left: screen_x_t, top: vram_y_t, cel: i16) {
    let mut vram_offset: vram_offset_t = vram_offset_shift(left, top);

    pellet_cloud_put_8(left, top, 0, cel);

    for y in 0..PELLET_CLOUD_H as usize {
        let dots = sPELLET_CLOUD[cel as usize][y];
        if dots != 0 {
            graph_accesspage_func(1);
            let page1: Planar<dots16_t> = vram_snap_planar_masked(vram_offset, dots);
            graph_accesspage_func(0);
            vram_or_planar_emptyopt(vram_offset, &page1);
        }
        vram_offset = vram_offset.wrapping_add(ROW_SIZE as i16);
    }
}
