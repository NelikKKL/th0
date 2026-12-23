//! Port of th01/hardware/pgtrans.cpp and pgtrans.hpp
//!
//! Animated transitions between VRAM pages 0 and 1

use super::graph::*;
use crate::libs::borlandc::dos::delay;
use crate::pc98::*;
use crate::planar::*;
use crate::th01::sprites::ileave_m::*;

/// Combines the pixels from both VRAM pages in the 8×8 square starting at
/// (⌊left/8⌋*8, top), using one of the interlace masks. The resulting square
/// is blitted to VRAM page 0.
pub fn graph_interleave_pages_8x8_8(left: screen_x_t, top: vram_y_t, mask_id: i16) {
    let mut vo: vram_offset_t = vram_offset_divmul(left, top);
    for y in 0..(INTERLEAVE_H as usize) {
        let mask: u8 = sINTERLEAVE_MASKS[mask_id as usize][y];

        for plane in [PL_B, PL_R, PL_G, PL_E] {
            graph_accesspage_func(1);
            let mut dots: u8 = (!mask) & vram_chunk::<u8>(plane, vo);
            graph_accesspage_func(0);
            dots |= mask & vram_chunk::<u8>(plane, vo);
            graph_accesspage_func(0);
            vram_put::<u8>(plane, vo, dots);
        }
        vo = vo.wrapping_add(ROW_SIZE as i16);
    }
}

const FRAME_COUNT: i16 = (RES_X / INTERLEAVE_W) + (RES_Y / INTERLEAVE_H);

/// Transitions VRAM page 0 to the contents of VRAM page 1, using 8×8 squares
/// that diagonally move from the top-left and bottom-right corners of VRAM,
/// which combine the pixels of both pages. Spends `step_ms` milliseconds on
/// each animation frame.
pub fn pagetrans_diagonal_8x8(step_ms: u32) {
    // The original passes z_Palettes as both parameters, which leaves it
    // unchanged.
    let mut cur = unsafe { z_Palettes };
    let target = unsafe { z_Palettes };
    pagetrans_diagonal_8x8_with_palette(step_ms, &mut cur, &target);
}

pub fn pagetrans_diagonal_8x8_with_palette(step_ms: u32, pal_cur: &mut Palette4, pal_target: &Palette4) {
    let mut from_topleft_left: screen_x_t = 0;
    let mut from_topleft_top: vram_y_t = 0;
    let mut from_bottomright_left: screen_x_t = RES_X - INTERLEAVE_W;
    let mut from_bottomright_top: vram_y_t = RES_Y - INTERLEAVE_H;

    for frame in 0..FRAME_COUNT {
        let mut tip_left = from_topleft_left;
        let mut tip_top = from_topleft_top;
        while (from_topleft_left >= 0) && (from_topleft_top <= (RES_Y - 1)) {
            graph_interleave_pages_8x8_8(from_topleft_left, from_topleft_top, 1);
            from_topleft_left -= INTERLEAVE_W;
            from_topleft_top += INTERLEAVE_H;
        }

        from_topleft_left = if tip_left < (RES_X - INTERLEAVE_W) { tip_left + INTERLEAVE_W } else { tip_left };
        from_topleft_top = if tip_left < (RES_X - INTERLEAVE_W) { 0 } else { tip_top + INTERLEAVE_H };

        if (frame % (FRAME_COUNT / COLOR_COUNT as i16)) == 0 {
            // Not identical to the ramping loop in z_palette_fade_from()!
            for col in 0..COLOR_COUNT {
                for comp in 0..COMPONENT_COUNT {
                    if pal_cur[col].v(comp) != pal_target[col].v(comp) {
                        let v = pal_cur[col].v(comp);
                        pal_cur[col].set_v(comp, v + if v > pal_target[col].v(comp) { -1 } else { 1 });
                    }
                }
            }
            z_palette_set_all_show(pal_cur);
        }

        tip_left = from_bottomright_left;
        tip_top = from_bottomright_top;
        while (from_bottomright_left >= 0) && (from_bottomright_top <= (RES_Y - 1)) {
            graph_interleave_pages_8x8_8(from_bottomright_left, from_bottomright_top, 2);
            from_bottomright_left -= INTERLEAVE_W;
            from_bottomright_top += INTERLEAVE_H;
        }

        from_bottomright_left = if tip_top > 0 { RES_X - INTERLEAVE_W } else { tip_left - INTERLEAVE_W };
        from_bottomright_top = if tip_top > 0 { tip_top - INTERLEAVE_H } else { tip_top };

        delay(step_ms);
    }
}
