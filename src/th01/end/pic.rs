//! Port of th01/end/pic.hpp + pic.cpp: the cutscene pictures. (The
//! [CUTSCENE_PIC_*] constants are from game/cutscene.hpp.)

use crate::pc98::*;
use crate::planar::*;
use crate::platform::x86real::pc98::egc::egc_off;
use crate::th01::formats::grp::grp_put_palette_show;
use crate::th01::hardware::egcstart::egc_start_copy;
use crate::th01::hardware::graph::graph_accesspage_func;

pub const CUTSCENE_PIC_W: pixel_t = RES_X / 2;
pub const CUTSCENE_PIC_H: pixel_t = RES_Y / 2;
pub const CUTSCENE_PIC_LEFT: screen_x_t = (RES_X / 2) - (CUTSCENE_PIC_W / 2);
pub const CUTSCENE_PIC_TOP: screen_y_t = (RES_Y / 2) - (CUTSCENE_PIC_H / 2);
pub const CUTSCENE_PIC_VRAM_W: i16 = CUTSCENE_PIC_W / BYTE_DOTS;

/// Loads the ending pictures from the .GRP file [fn_] onto graphics page #1,
/// and sets the hardware color palette to the one in its header.
pub fn end_pics_load_palette_show(fn_: &str) {
    graph_accesspage_func(1);
    grp_put_palette_show(fn_);
}

/// Blits the given [quarter] of the set of ending pictures currently loaded
/// onto graphics page #1 to the center of page #0.
/// The quarters are numbered like this:
/// | 0 | 1 |
/// | 2 | 3 |
pub fn end_pic_show(quarter: i16) {
    egc_start_copy();

    let src_left: pixel_t = (quarter % 2) * CUTSCENE_PIC_W;
    let src_top: pixel_t = (quarter / 2) * CUTSCENE_PIC_H;
    let mut vram_offset_src: vram_offset_t = vram_offset_shift(src_left, src_top);
    let mut vram_offset_dst: vram_offset_t =
        vram_offset_shift(CUTSCENE_PIC_LEFT, CUTSCENE_PIC_TOP);

    for _y in 0..CUTSCENE_PIC_H {
        for _vram_x in 0..(CUTSCENE_PIC_VRAM_W / EGC_REGISTER_SIZE) {
            graph_accesspage_func(1);
            let d = egc_chunk_get(vram_offset_src);
            graph_accesspage_func(0);
            egc_chunk_put(vram_offset_dst, d);

            vram_offset_src = vram_offset_src.wrapping_add(EGC_REGISTER_SIZE);
            vram_offset_dst = vram_offset_dst.wrapping_add(EGC_REGISTER_SIZE);
        }
        vram_offset_src = vram_offset_src.wrapping_add(ROW_SIZE as i16 - CUTSCENE_PIC_VRAM_W);
        vram_offset_dst = vram_offset_dst.wrapping_add(ROW_SIZE as i16 - CUTSCENE_PIC_VRAM_W);
    }
    egc_off();
}
