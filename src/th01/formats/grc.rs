//! Port of th01/formats/grc.cpp and grc.hpp
//!
//! Uncompressed monochrome 8w×h sprite format.

use super::pf::*;
use super::sprfmt_h::*;
use crate::pc98::*;
use crate::planar::*;
use crate::th01::hardware::graph::{grcg_off_func, grcg_setcolor_rmw};
use crate::th01::sprites::main_grc::*;

pub const GRC_MAGIC: &[u8; 4] = b"GRCG";

/// Offset of `vram_w` in the on-disk per-file header. Not the same as for
/// .BOS!
const GRC_HEADER_VRAM_W_OFFSET: i8 = 4;

pub const GRC_IMAGES_PER_SLOT: usize = 8;

/// In-memory slot structure. (`dots[i]` is `None` for a null pointer.)
pub struct grc_t {
    pub vram_w: vram_byte_amount_t,
    pub h: pixel_t,
    pub image_count: i16,
    pub dots: [Option<Vec<dots8_t>>; GRC_IMAGES_PER_SLOT],
}

pub type vram_byte_amount_t = i16;

impl grc_t {
    const fn new() -> grc_t {
        grc_t {
            vram_w: 0,
            h: 0,
            image_count: 0,
            dots: [const { None }; GRC_IMAGES_PER_SLOT],
        }
    }
}

pub static mut grc_images: [grc_t; GRC_SLOT_COUNT as usize] = [
    grc_t::new(),
    grc_t::new(),
    grc_t::new(),
    grc_t::new(),
    grc_t::new(),
    grc_t::new(),
    grc_t::new(),
    grc_t::new(),
];

/// Loads all images from the .GRC file with the given `fn_` inside the
/// currently active packfile into the given .GRC `slot`. Always returns 0.
pub fn grc_load(slot: main_grc_slot_t, fn_: &str) -> i16 {
    arc_file_load(fn_);
    arc_file_seek(GRC_HEADER_VRAM_W_OFFSET);
    unsafe {
        let g = &mut grc_images[slot as usize];
        g.vram_w = arc_file_get_i16();
        g.h = arc_file_get_i16();

        let mut inner = [0u8; SPRITEFORMAT_HEADER_INNER_SIZE];
        arc_file_get(&mut inner);
        g.image_count = spriteformat_header_inner_t::from_bytes(&inner).image_count as i16;
        // MODDERS:
        // if g.image_count < 0 || g.image_count > GRC_IMAGES_PER_SLOT { return 1; }

        // `size_t`, so 16 bits
        let image_size = ((g.vram_w as i32 * g.h as i32) as u16) as usize;
        let mut pal = [0u8; SPRITEFORMAT_PALETTE_SIZE];
        arc_file_get(&mut pal); // yeah, should have been a seek

        let mut image = 0;
        while g.image_count > image {
            let mut d = vec![0u8; image_size];
            arc_file_get(&mut d);
            if (image as usize) < GRC_IMAGES_PER_SLOT {
                g.dots[image as usize] = Some(d);
            }
            image += 1;
        }
    }
    arc_file_free();
    0
}

/// Blits the sub`image` from the given `slot` to (⌊left/8⌋*8, top) with the
/// given `col`. Correctly clips the sprite at all 4 edges of VRAM.
pub fn grc_put_8(left: screen_x_t, top: vram_y_t, slot: main_grc_slot_t, image: i16, col: vc2) {
    unsafe {
        let g = &grc_images[slot as usize];
        let mut vram_offset_row: vram_offset_t = vram_offset_shift(left, top);
        let mut grc_p: usize = 0;

        if (g.vram_w.wrapping_mul(-BYTE_DOTS) > left)
            || (left >= RES_X)
            || (g.h.wrapping_mul(-1) > top)
            || (top >= RES_Y)
        {
            return;
        }
        let Some(dots) = g.dots.get(image as usize).and_then(|d| d.as_ref()) else {
            return;
        };

        grcg_setcolor_rmw(col);
        let mut grc_y: pixel_t = 0;
        while g.h > grc_y {
            let mut vram_offset: vram_offset_t = vram_offset_row;
            let vram_y: vram_y_t = vram_offset / (ROW_SIZE as i16);
            if vram_offset_row >= 0 {
                // Clip at the top edge
                let mut grc_x: vram_byte_amount_t = 0;
                while g.vram_w > grc_x {
                    let d = dots.get(grc_p).copied().unwrap_or(0);
                    if d != 0 {
                        // Clip at the left and right edges
                        if ((left >= 0) && ((vram_offset / (ROW_SIZE as i16)) == vram_y))
                            || ((left < 0) && ((vram_offset / (ROW_SIZE as i16)) != vram_y))
                        {
                            grcg_put::<u8>(vram_offset, d);
                        }
                    }
                    grc_p += 1;
                    vram_offset = vram_offset.wrapping_add(1);
                    grc_x += 1;
                }
            } else {
                grc_p += g.vram_w as usize;
            }
            vram_offset_row = vram_offset_row.wrapping_add(ROW_SIZE as i16);
            if vram_offset_row >= PLANE_SIZE as i16 {
                // Clip at the bottom edge
                break;
            }
            grc_y += 1;
        }
        grcg_off_func();
    }
}

/// Frees all images in the given `slot`.
pub fn grc_free(slot: main_grc_slot_t) {
    unsafe {
        let g = &mut grc_images[slot as usize];
        let mut i = 0;
        while g.image_count > i {
            if (i as usize) < GRC_IMAGES_PER_SLOT {
                g.dots[i as usize] = None;
            }
            i += 1;
        }
    }
}

/// For some reason, all code assumes .GRC entities to be 48×32, rather than
/// 32×32. Why?!
pub fn grc_sloppy_unput(left: screen_x_t, top: vram_y_t) {
    crate::th01::hardware::egcrect::egc_copy_rect_1_to_0_16(left, top, 48, 32);
}
