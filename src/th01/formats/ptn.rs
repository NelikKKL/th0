//! Port of th01/formats/ptn.cpp and ptn.hpp
//!
//! Uncompressed 16-color 32×32 sprite format
//! -----------------------------------------
//! Provides functions for both 32×32 and 16×16 sprites, and optionally
//! supports transparency for images loaded from .PTN files, hardcoded to
//! color #15. With functions for raw allocation and VRAM snapping, this can
//! also be used to store the backgrounds of frequently updated VRAM regions.

use super::img_data::*;
use super::pf::*;
use super::ptn_data::*;
use crate::pc98::*;
use crate::planar::*;
use crate::th01::hardware::graph::{graph_accesspage_func, z_palette_set_all_show};
use crate::th01::sprites::main_ptn::*;

// On-disk .PTN slot file header
// -----------------------------
const PTN_MAGIC: &[u8; 4] = b"HPTN";

// Loading and freeing
// -------------------
pub type ptn_error_t = i16;
pub const PE_OK: ptn_error_t = 0;
pub const PE_OUT_OF_MEMORY: ptn_error_t = -3;
pub const PE_IMAGE_COUNT_INVALID: ptn_error_t = -9;

/// Loads all images from the .PTN file with the given name into `slot`
/// (freeing all images in it before), and sets the hardware palette to the one
/// in `fn_`'s header if `flag_palette_show` is set. Also derives the alpha
/// plane from color #15 of every image.
pub fn ptn_load_palette_show(slot: main_ptn_slot_t, fn_: &str) -> ptn_error_t {
    arc_file_load(fn_);
    // struct ptn_header_t { char magic[4]; int8_t unused_one; int8_t image_count; }
    let mut header = [0u8; 6];
    arc_file_get(&mut header);
    let image_count = header[5] as i8 as i16;
    // MODDERS:
    // if image_count <= 0 || image_count > PTN_IMAGES_PER_SLOT { return PE_IMAGE_COUNT_INVALID; }
    unsafe {
        let slot = slot as usize;
        ptn_images[slot] = vec![ptn_t::default(); image_count.max(0) as usize];

        let mut pal_bytes = [0u8; 48];
        arc_file_get(&mut pal_bytes);
        if flag_palette_show {
            let mut pal = Palette4 { colors: [RGB4::default(); COLOR_COUNT] };
            for i in 0..COLOR_COUNT {
                pal[i] = RGB4 {
                    r: pal_bytes[i * 3] as i8,
                    g: pal_bytes[i * 3 + 1] as i8,
                    b: pal_bytes[i * 3 + 2] as i8,
                };
            }
            z_palette_set_all_show(&pal);
        }

        ptn_image_count[slot] = image_count as i8;
        for i in 0..(image_count.max(0) as usize) {
            let ptn = &mut ptn_images[slot][i];
            ptn.unused_zero = arc_file_get_u8() as i8;
            for plane in 0..PLANE_COUNT {
                let mut raw = [0u8; (PTN_H as usize) * 4];
                arc_file_get(&mut raw);
                for y in 0..(PTN_H as usize) {
                    ptn.planes[plane][y] =
                        u32::from_le_bytes([raw[y * 4], raw[y * 4 + 1], raw[y * 4 + 2], raw[y * 4 + 3]]);
                }
            }
            for y in 0..(PTN_H as usize) {
                ptn.alpha[y] = ptn_alpha_from(ptn.planes.B[y], ptn.planes.R[y], ptn.planes.G[y], ptn.planes.E[y]);
            }
        }
    }
    arc_file_free();
    PE_OK
}

/// Frees all images in `slot`, then allocates new memory for the given number
/// of images.
pub fn ptn_new(slot: main_ptn_slot_t, image_count: i16) -> ptn_error_t {
    if image_count <= 0 || image_count > PTN_IMAGES_PER_SLOT {
        return PE_IMAGE_COUNT_INVALID;
    }
    unsafe {
        ptn_image_count[slot as usize] = image_count as i8;
        ptn_images[slot as usize] = vec![ptn_t::default(); image_count as usize];
    }
    PE_OK
}

/// Like `ptn_load_palette_show()`, but retains the current hardware palette.
pub fn ptn_load(slot: main_ptn_slot_t, fn_: &str) {
    unsafe {
        flag_palette_show = false;
        let _ret = ptn_load_palette_show(slot, fn_);
        flag_palette_show = true;
    }
}

/// Frees all images in `slot`.
pub fn ptn_free(slot: main_ptn_slot_t) {
    unsafe {
        if !ptn_images[slot as usize].is_empty() {
            ptn_images[slot as usize] = Vec::new();
            ptn_image_count[slot as usize] = 0;
        }
    }
}

/// If true, the affected 32×32 or 16×16 area is restored from VRAM page 1
/// before a byte-aligned alpha put operation.
/// (Because calling egc_copy_rect_1_to_0_16() yourself is way too much to ask?)
///
/// ZUN bug: egc_copy_rect_1_to_0_16() is word-aligned rather than byte-aligned.
/// Blitting to a non-word-aligned X position will cause an additional 8 pixels
/// to the left and/or right side of the sprite to be unblitted as well.
/// Really, this hack should never be used.
pub use super::ptn_main::ptn_sloppy_unput_before_alpha_put;

// 32×32 access
// ------------

/// Displays the given `ptn_id` at (⌊left/8⌋*8, top), disregarding its alpha
/// plane.
pub fn ptn_put_noalpha_8(left: screen_x_t, top: vram_y_t, ptn_id: i16) {
    let mut vram_offset: vram_offset_t = vram_offset_shift(left, top);
    let ptn = ptn_with_id(ptn_id);
    for y in 0..(PTN_H as usize) {
        // vram_put_ptn_planar()
        vram_put(PL_B, vram_offset, ptn.planes.B[y]);
        vram_put(PL_R, vram_offset, ptn.planes.R[y]);
        vram_put(PL_G, vram_offset, ptn.planes.G[y]);
        vram_put(PL_E, vram_offset, ptn.planes.E[y]);
        vram_offset = vram_offset.wrapping_add(ROW_SIZE as i16);
    }
}

// 16×16 access
// ------------
// These functions subdivide a 32×32 PTN image into four 16×16 areas, numbered
// like this:
// | 0 | 1 |
// | 2 | 3 |

pub const PTN_QUARTER_W: i16 = 16;
pub const PTN_QUARTER_H: i16 = 16;

pub fn ptn_quarter_y(quarter: i16) -> i16 {
    if quarter & 2 != 0 { PTN_QUARTER_H } else { 0 }
}

pub fn ptn_quarter_x(quarter: i16) -> i16 {
    if quarter & 1 != 0 { PTN_QUARTER_W } else { 0 }
}

#[derive(Clone, Copy, Default)]
pub struct PTNQuarter {
    pub x: pixel_t,
    pub y: pixel_t,
}

impl PTNQuarter {
    pub fn init(&mut self, quarter: i16) {
        self.y = ptn_quarter_y(quarter);
        self.x = ptn_quarter_x(quarter);
    }
}

/// Displays the given `quarter` of the given `ptn_id` at (⌊left/8⌋*8, top),
/// disregarding its alpha plane.
pub fn ptn_put_quarter_noalpha_8(left: screen_x_t, top: vram_y_t, ptn_id: i16, quarter: i16) {
    let mut vram_offset: vram_offset_t = vram_offset_muldiv(left, top);
    let mut q = PTNQuarter::default();
    let ptn = ptn_with_id(ptn_id);

    q.init(quarter);
    let mut y = q.y;
    while y < q.y + PTN_QUARTER_H {
        let yy = y as usize;
        vram_put(PL_B, vram_offset, (ptn.planes.B[yy] >> q.x) as dots16_t);
        vram_put(PL_R, vram_offset, (ptn.planes.R[yy] >> q.x) as dots16_t);
        vram_put(PL_G, vram_offset, (ptn.planes.G[yy] >> q.x) as dots16_t);
        vram_put(PL_E, vram_offset, (ptn.planes.E[yy] >> q.x) as dots16_t);
        vram_offset = vram_offset.wrapping_add(ROW_SIZE as i16);
        y += 1;
    }
}

// Rectangular access
// ------------------

/// Calls `func` for every .PTN along a (⌊w/32⌋*32 × 32) row of successive
/// sprites starting at (⌊left/8⌋*8, top), and `image_first` in `slot`.
pub fn ptn_row(
    func: fn(screen_x_t, vram_y_t, i16),
    left: screen_x_t,
    top: vram_y_t,
    w: pixel_t,
    slot: main_ptn_slot_t,
    image_first: &mut i16,
) {
    let mut tmp_ptn_x: i16 = 0;
    while tmp_ptn_x < (w / PTN_W) {
        func(left + (tmp_ptn_x * PTN_W), top, PTN_ID(slot, *image_first));
        *image_first += 1;
        tmp_ptn_x += 1;
    }
}

/// Overwrites the 4 color planes of the successive .PTN sprites starting at
/// `image_first` in `slot` with the current content of the
/// (⌊w/32⌋*32 × ⌊h/32⌋*32) rectangle starting at (⌊left/8⌋*8, top) on VRAM
/// page 1.
pub fn ptn_snap_rect_from_1_8(
    left: screen_x_t,
    top: vram_y_t,
    w: pixel_t,
    h: pixel_t,
    slot: main_ptn_slot_t,
    image_first: &mut i16,
) {
    graph_accesspage_func(1);
    let mut tmp_ptn_y: i16 = 0;
    while tmp_ptn_y < (h / PTN_H) {
        ptn_row(
            super::ptn_snap::ptn_snap_8,
            left,
            top + (tmp_ptn_y * PTN_H),
            w,
            slot,
            image_first,
        );
        tmp_ptn_y += 1;
    }
    graph_accesspage_func(0);
}

/// Blits a single (⌊w/32⌋*32 × 32) row of successive .PTN sprites, starting at
/// `image_first` in `slot`, to (⌊left/8⌋*8, top).
pub fn ptn_put_row_noalpha_8(
    left: screen_x_t,
    top: vram_y_t,
    w: pixel_t,
    slot: main_ptn_slot_t,
    image_first: &mut i16,
) {
    ptn_row(ptn_put_noalpha_8, left, top, w, slot, image_first);
}

/// Blits a (⌊w/32⌋*32 × ⌊h/32⌋*32) rectangle of successive .PTN sprites,
/// starting at `image_first` in `slot`, to (⌊left/8⌋*8, top).
pub fn ptn_put_rect_noalpha_8(
    left: screen_x_t,
    top: vram_y_t,
    w: pixel_t,
    h: pixel_t,
    slot: main_ptn_slot_t,
    image_first: &mut i16,
) {
    let mut tmp_ptn_y: i16 = 0;
    while tmp_ptn_y < (h / PTN_H) {
        ptn_put_row_noalpha_8(left, top + (tmp_ptn_y * PTN_H), w, slot, image_first);
        tmp_ptn_y += 1;
    }
}

// Declared in ptn.hpp, implemented elsewhere:
pub use super::ptn_0to1::ptn_copy_8_0_to_1;
pub use super::ptn_main::{
    ptn_put_8, ptn_put_quarter, ptn_put_quarter_8, ptn_unput_8, ptn_unput_quarter_8,
};
pub use super::ptn_snap::{ptn_snap_8, ptn_snap_quarter_8};

/// Restores the 32×32 pixels starting at (⌊left/16⌋*16, top) on VRAM page 0
/// with the same (background) pixels from VRAM page 1.
pub fn ptn_sloppy_unput_16(left: screen_x_t, top: vram_y_t) {
    crate::th01::hardware::egcrect::egc_copy_rect_1_to_0_16(left, top, PTN_W, PTN_H);
}

/// Restores the 16×16 pixels starting at (⌊left/16⌋*16, top) on VRAM page 0
/// with the same (background) pixels from VRAM page 1.
pub fn ptn_sloppy_unput_quarter_16(left: screen_x_t, top: vram_y_t) {
    crate::th01::hardware::egcrect::egc_copy_rect_1_to_0_16(left, top, PTN_QUARTER_W, PTN_QUARTER_H);
}
