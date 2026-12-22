//! Port of th01/formats/ptn_snap.cpp

use super::ptn::*;
use super::ptn_data::*;
use crate::pc98::*;
use crate::planar::*;

/// Overwrites the 4 color planes of `ptn_id` with the current VRAM content of
/// the 32×32 pixels starting at (⌊left/8⌋*8, top).
pub fn ptn_snap_8(left: screen_x_t, top: vram_y_t, ptn_id: i16) {
    let mut vram_offset: vram_offset_t = vram_offset_muldiv(left, top);
    let ptn = ptn_with_id(ptn_id);
    for y in 0..(PTN_H as usize) {
        // vram_snap_ptn_planar()
        ptn.planes.B[y] = vram_chunk::<u32>(PL_B, vram_offset);
        ptn.planes.R[y] = vram_chunk::<u32>(PL_R, vram_offset);
        ptn.planes.G[y] = vram_chunk::<u32>(PL_G, vram_offset);
        ptn.planes.E[y] = vram_chunk::<u32>(PL_E, vram_offset);
        vram_offset = vram_offset.wrapping_add(ROW_SIZE as i16);
    }
}

fn dot_mask(x: pixel_t, w: pixel_t) -> u32 {
    // `(1u << w) - 1u` is computed with a 16-bit unsigned int in the original
    let m: u16 = (1u16.checked_shl(w as u32).unwrap_or(0)).wrapping_sub(1);
    (m as u32) << (w - x)
}

/// Overwrites the 4 color planes of the given `quarter` of `ptn_id` with the
/// current VRAM content of the 16×16 pixels starting at (⌊left/8⌋*8, top).
pub fn ptn_snap_quarter_8(left: screen_x_t, top: vram_y_t, ptn_id: i16, quarter: i16) {
    let mut vram_offset: vram_offset_t = vram_offset_muldiv(left, top);
    let ptn = ptn_with_id(ptn_id);

    let q_y = ptn_quarter_y(quarter);
    let q_mask: u32 = if quarter & 1 != 0 {
        dot_mask(PTN_QUARTER_W, PTN_QUARTER_W)
    } else {
        dot_mask(0, PTN_QUARTER_W)
    };
    let q_x = ptn_quarter_x(quarter) as u32;

    let mut y = q_y;
    while y < q_y + PTN_QUARTER_H {
        let yy = y as usize;
        for plane in 0..PLANE_COUNT {
            ptn.planes[plane][yy] &= q_mask;
            ptn.planes[plane][yy] |= (vram_chunk::<u32>(plane, vram_offset) << q_x) & !q_mask;
        }
        vram_offset = vram_offset.wrapping_add(ROW_SIZE as i16);
        y += 1;
    }
}
