//! Port of th01/hardware/planar.h: TH01-specific extensions to planar.h

use super::graph::{graph_accesspage_func, grcg_off_func, grcg_setcolor_rmw};
use crate::planar::*;

/// `vram_erase()`. Not `grcg_*`, because they fully abstract away the GRCG's
/// existence.
pub fn vram_erase<T: Dots>(offset: vram_offset_t, dots: T) {
    grcg_setcolor_rmw(0);
    grcg_put(offset, dots);
    grcg_off_func();
}

pub fn vram_erase_on_0<T: Dots>(offset: vram_offset_t, dots: T) {
    grcg_setcolor_rmw(0);
    graph_accesspage_func(0);
    grcg_put(offset, dots);
    grcg_off_func();
}
