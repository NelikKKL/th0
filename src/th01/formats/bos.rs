//! Port of th01/formats/bos.hpp
//!
//! Uncompressed, 5-plane, 16-color + alpha, arbitrary-size sprite format.
//!
//! All functions that operate on this format are implemented redundantly for
//! both CBossEntity, CBossAnim, and CPlayerAnim with their own respective
//! entity arrays; those are ported with th01/main/.

use super::pf::*;
use super::sprfmt_h::*;
use crate::pc98::*;
use crate::planar::*;
use crate::th01::hardware::graph::graph_accesspage_func;

pub const BOS_MAGIC: &[u8; 4] = b"BOSS";

/// On-disk size of the per-file header, not the same as for .GRC:
/// magic[4], vram_w, zero, h, unknown, spriteformat_header_inner_t
pub const BOS_HEADER_SIZE: usize = 4 + 4 + SPRITEFORMAT_HEADER_INNER_SIZE;

/// In-game bitplane slot structure
#[derive(Clone, Default)]
pub struct bos_image_t {
    pub planes: Planar<Vec<dots8_t>>,
    pub alpha: Vec<dots8_t>,
}

// Shared loading subfunctions
// ---------------------------

/// What `bos_header_load()` fills in.
#[derive(Clone, Copy, Debug)]
pub struct bos_header_info_t {
    pub vram_w: u8,
    pub h: u8,
    pub bos_image_count: u8,
    /// `vram_w * h`
    pub plane_size: u16,
}

/// Loads `fn_` as the current packfile file and reads the .BOS header from it.
/// With `needlessly_load_the_palette`, the palette is read, otherwise it is
/// skipped. (`bos_header_load` macro.)
pub fn bos_header_load(fn_: &str, needlessly_load_the_palette: bool) -> bos_header_info_t {
    arc_file_load(fn_);

    let mut outer = [0u8; BOS_HEADER_SIZE];
    arc_file_get(&mut outer);
    let vram_w = outer[4];
    let h = outer[6];
    let inner = spriteformat_header_inner_t::from_bytes(&outer[8..16]);
    let info = bos_header_info_t {
        vram_w,
        h,
        bos_image_count: inner.image_count,
        plane_size: (vram_w as u16).wrapping_mul(h as u16),
    };
    if needlessly_load_the_palette {
        let mut pal = [0u8; SPRITEFORMAT_PALETTE_SIZE];
        arc_file_get(&mut pal);
    } else {
        arc_file_seek((BOS_HEADER_SIZE + SPRITEFORMAT_PALETTE_SIZE) as i8);
    }
    info
}

// Shared blitting subfunctions
// ----------------------------

/// Part of ZUN's attempt at clipping at the left or right edges of VRAM, by
/// comparing `vram_offset` against the value returned from this function.
pub fn vram_intended_y_for(vram_offset: vram_offset_t, first_x: screen_x_t) -> vram_y_t {
    if first_x < 0 {
        (vram_offset / (ROW_SIZE as i16)) + 1
    } else {
        (vram_offset / (ROW_SIZE as i16)) + 0
    }
}

pub fn vram_offset_at_intended_y_16(vram_offset: vram_offset_t, intended_y: vram_y_t) -> bool {
    (((vram_offset.wrapping_add(0)) / (ROW_SIZE as i16)) == intended_y)
        && (((vram_offset.wrapping_add(1)) / (ROW_SIZE as i16)) == intended_y)
}

/// `vram_unput_masked_emptyopt()`: ORs the dots of `plane` from page 1 that
/// are inside `mask` into the same position on page 0.
///
/// ZUN quirk: if the dots on page 1 are all 0, the accessed page stays at 1.
pub fn vram_unput_masked_emptyopt<T: Dots>(plane: usize, offset: vram_offset_t, mask: T) {
    graph_accesspage_func(1);
    let tmp_dots: T = vram_chunk::<T>(plane, offset);
    if !tmp_dots.is_zero() {
        graph_accesspage_func(0);
        vram_or::<T>(plane, offset, mask & tmp_dots);
    }
}

pub fn vram_unput_masked_emptyopt_planar<T: Dots>(offset: vram_offset_t, mask: T) {
    vram_unput_masked_emptyopt::<T>(PL_B, offset, mask);
    vram_unput_masked_emptyopt::<T>(PL_R, offset, mask);
    vram_unput_masked_emptyopt::<T>(PL_G, offset, mask);
    vram_unput_masked_emptyopt::<T>(PL_E, offset, mask);
}
