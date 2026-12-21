//! Port of th01/hardware/egcrows.cpp

use super::egc_impl::egc_setup_copy;
use super::graph::graph_accesspage_func;
use crate::pc98::*;
use crate::planar::*;
use crate::platform::x86real::pc98::egc::{egc_off, egc_on};

/// Blits `h` rows starting at `top` from VRAM page 1 to the same position on
/// VRAM page 0. Mainly used after a previous GDC scroll of `h` rows, to
/// smoothly scroll between two full background images.
pub fn egc_copy_rows_1_to_0(top: vram_y_t, h: pixel_t) {
    let mut vram_offset: vram_offset_t = vram_offset_muldiv(0, top);
    egc_on();
    egc_setup_copy();

    let mut y: pixel_t = 0;
    while y < h {
        let mut x: i16 = 0;
        while x < (ROW_SIZE as i16) / EGC_REGISTER_SIZE {
            graph_accesspage_func(1);
            let tmp: egc_temp_t = egc_chunk_get(vram_offset);
            graph_accesspage_func(0);
            egc_chunk_put(vram_offset, tmp);
            x += 1;
            vram_offset = vram_offset.wrapping_add(EGC_REGISTER_SIZE);
        }
        y += 1;
    }
    egc_off();
}
