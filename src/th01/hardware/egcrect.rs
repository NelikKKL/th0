//! Port of th01/hardware/egcrect.cpp (and egc.h)

use super::egcstart::egc_start_copy;
use super::graph::graph_accesspage_func;
use crate::pc98::*;
use crate::planar::*;
use crate::platform::x86real::pc98::egc::egc_off;

/// Blits the rectangle from
///     (⌊left/16⌋*16, top)
/// to
///     ((⌈(left + w)/16⌉*16), (top + h))
/// from VRAM page 1 to the same position on VRAM page 0.
/// Does not clamp the X coordinate to the horizontal resolution; if
/// (`left` + `w`) exceeds it or is negative, the blit operation will wrap
/// around into the next or previous line.
pub fn egc_copy_rect_1_to_0_16(x: screen_x_t, y: vram_y_t, w: pixel_t, h: pixel_t) {
    let x_end: screen_x_t = x.wrapping_add(w);
    let x_floor: screen_x_t = x & (0xFFF0u16 as i16);
    let mut vo_row: vram_offset_t = vram_offset_shift(x_floor, y);
    egc_start_copy();
    let mut row: pixel_t = 0;
    while row < h {
        let mut column: screen_x_t = x_floor;
        let mut vo: vram_offset_t = vo_row;
        while column < x_end {
            graph_accesspage_func(1);
            let tmp: egc_temp_t = egc_chunk_get(vo);
            graph_accesspage_func(0);
            egc_chunk_put(vo, tmp);
            vo = vo.wrapping_add(EGC_REGISTER_SIZE);
            column = column.wrapping_add(EGC_REGISTER_DOTS);
        }
        vo_row = vo_row.wrapping_add(ROW_SIZE as i16);
        row += 1;
    }
    egc_off();
}

/// Unnecessary wrapper, as the regular function word-aligns `w` anyway.
pub fn egc_copy_rect_1_to_0_16_word_w(left: screen_x_t, top: vram_y_t, w: pixel_t, h: pixel_t) {
    egc_copy_rect_1_to_0_16(left, top, ((w / 16) * 16) + 16, h);
}
