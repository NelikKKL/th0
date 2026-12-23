//! Port of th01/hardware/grcg8x8m.cpp

use super::graph::{grcg_off_func, grcg_setcolor_rmw};
use crate::pc98::*;
use crate::planar::*;

/// Blits the given monochrome 8×8 `sprite` to the VRAM position indicated by
/// `vram_offset_topleft` and `first_bit`, in the given `col` via the GRCG.
pub fn grcg_put_8x8_mono(
    mut vram_offset_topleft: vram_offset_t,
    first_bit: i8,
    sprite: &[dots8_t; 8],
    col: vc2,
) {
    grcg_setcolor_rmw(col);
    for y in 0..8usize {
        let s = sprite[y] as u32;
        let fb = first_bit as i32;
        let hi = if (0..32).contains(&fb) { s >> fb } else { 0 };
        let lo = if (0..32).contains(&(16 - fb)) { s << (16 - fb) } else { 0 };
        let d: dots16_t = hi.wrapping_add(lo) as u16;
        grcg_put::<u16>(vram_offset_topleft, d);
        vram_offset_topleft = vram_offset_topleft.wrapping_add(ROW_SIZE as i16);
        if vram_offset_topleft >= PLANE_SIZE as i16 {
            break;
        }
    }
    grcg_off_func();
}
