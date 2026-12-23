//! Port of th01/hardware/grph1to0.cpp

use super::graph::graph_accesspage_func;
use super::planar::vram_erase;
use crate::pc98::*;
use crate::planar::*;

/// Recovers the dots set in the given `mask` from (⌊left/8⌋*8, top) to
/// (⌊(left/8) + w⌋*8, top) from VRAM page 1.
pub fn graph_hline_unput_masked_8(left: screen_x_t, top: vram_y_t, mask: &[dots8_t], vram_w: i16) {
    let mut p: vram_offset_t = vram_offset_shift(left, top);
    let mut x: i16 = 0;
    while x < vram_w {
        let m = mask[x as usize];
        if m != 0 {
            graph_accesspage_func(1);
            let px8: Planar<dots8_t> = vram_snap_planar_masked::<u8>(p, m);
            graph_accesspage_func(0);
            vram_erase(p, m);
            vram_or_planar(p, &px8);
        }
        x += 1;
        p = p.wrapping_add(1);
    }
}
