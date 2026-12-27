//! Port of th01/hardware/grp2xscs.hpp + grp2xscs.cpp

use crate::pc98::*;
use crate::planar::*;
use crate::th01::hardware::graph::{
    graph_accesspage_func, graph_putsa_fx, grcg_off_func, grcg_setcolor_rmw,
};
use crate::th01::hardware::grppsafx::FX_CLEAR_BG;

/// Doubles every dot of [src16] horizontally.
fn scale_2x(src16: dots16_t) -> dots32_t {
    let mut dst: dots32_t = 0;
    for i in 0..16 {
        if (src16 & (1 << i)) != 0 {
            dst |= 0b11 << (i * 2);
        }
    }
    (dst & 0x00FF_00FF).rotate_left(8) | (dst & 0xFF00_FF00).rotate_right(8)
}

/// Blits the (⌊w_1/16⌋*16)×h_1 rectangle at (⌊left_1/8⌋*8, top_1) on VRAM page
/// 1 to (⌊left_0/8⌋*8, top_0) on page 0, scaled by 2×. Black dots are
/// transparent.
pub fn graph_2xscale_byterect_1_to_0_slow(
    left_0: screen_x_t,
    top_0: vram_y_t,
    left_1: screen_x_t,
    top_1: vram_y_t,
    w_1: pixel_t,
    h_1: pixel_t,
) {
    let mut row_p1: vram_offset_t = vram_offset_muldiv(left_1, top_1);
    let mut row_p0: vram_offset_t = vram_offset_muldiv(left_0, top_0);

    for _row in 0..h_1 {
        let mut p0 = row_p0;
        let mut p1 = row_p1;
        for _col16 in 0..(w_1 / 16) {
            graph_accesspage_func(1);
            let px16 = [PL_B, PL_R, PL_G, PL_E].map(|plane| vram_chunk::<dots16_t>(plane, p1));
            let nonzero = px16[0] | px16[1] | px16[2] | px16[3];

            for scale_p in [0, ROW_SIZE as i16] {
                graph_accesspage_func(0);
                grcg_setcolor_rmw(0);
                grcg_put(p0.wrapping_add(scale_p), scale_2x(nonzero));
                grcg_off_func();

                for (i, plane) in [PL_B, PL_R, PL_G, PL_E].into_iter().enumerate() {
                    vram_or_emptyopt(plane, p0.wrapping_add(scale_p), scale_2x(px16[i]));
                }
            }
            p1 += 2;
            p0 += 4;
        }
        row_p0 = row_p0.wrapping_add((ROW_SIZE * 2) as i16);
        row_p1 = row_p1.wrapping_add(ROW_SIZE as i16);
    }
}

const GLYPH_H: pixel_t = 16;

/// Renders [str_] into the given text [row] of the accessed page.
pub fn graph_glyphrow_put(row: i16, col_and_fx: i16, str_: &[u8]) {
    graph_putsa_fx(0, GLYPH_H * row, FX_CLEAR_BG | col_and_fx, str_);
}

pub fn graph_glyphrow_2xscale_1_to_0(left_0: screen_x_t, top_0: vram_y_t, row: i16, w_1x: pixel_t) {
    graph_2xscale_byterect_1_to_0_slow(left_0, top_0, 0, GLYPH_H * row, w_1x, GLYPH_H);
}
