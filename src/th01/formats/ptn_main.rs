//! Port of th01/formats/ptn_main.cpp

use super::ptn::*;
use super::ptn_data::*;
use crate::pc98::*;
use crate::planar::*;
use crate::th01::hardware::graph::graph_accesspage_func;
use crate::th01::hardware::planar::vram_erase;

pub static mut ptn_sloppy_unput_before_alpha_put: bool = false;

fn ptn_with_id_shift(id: i16) -> &'static mut ptn_t {
    // MODDERS: This function shouldn't exist in the original. Just use the
    // regular ptn_with_id().
    ptn_with_id(id)
}

/// `ptn_or_masked()` for all 4 planes
fn ptn_or_masked(vram_offset: vram_offset_t, ptn: &ptn_t, y: usize, mask: dots32_t) {
    vram_or::<u32>(PL_B, vram_offset, ptn.planes.B[y] & mask);
    vram_or::<u32>(PL_R, vram_offset, ptn.planes.R[y] & mask);
    vram_or::<u32>(PL_G, vram_offset, ptn.planes.G[y] & mask);
    vram_or::<u32>(PL_E, vram_offset, ptn.planes.E[y] & mask);
}

/// `ptn_or_quarter_masked()` for all 4 planes
fn ptn_or_quarter_masked(vram_offset: vram_offset_t, ptn: &ptn_t, y: usize, q: &PTNQuarter, mask: dots16_t) {
    vram_or::<u16>(PL_B, vram_offset, ((ptn.planes.B[y] >> q.x) as u16) & mask);
    vram_or::<u16>(PL_R, vram_offset, ((ptn.planes.R[y] >> q.x) as u16) & mask);
    vram_or::<u16>(PL_G, vram_offset, ((ptn.planes.G[y] >> q.x) as u16) & mask);
    vram_or::<u16>(PL_E, vram_offset, ((ptn.planes.E[y] >> q.x) as u16) & mask);
}

/// Restores the 32×32 pixels starting at (⌊left/8⌋*8, top) on VRAM page 0 with
/// the same (background) pixels from VRAM page 1, applying the alpha mask from
/// the given `ptn_id`.
pub fn ptn_unput_8(left: screen_x_t, top: vram_y_t, ptn_id: i16) {
    let mut vram_offset: uvram_offset_t = vram_offset_shift(left, top) as uvram_offset_t;
    let ptn = ptn_with_id_shift(ptn_id);

    let mut y: usize = 0;
    while y < PTN_H as usize {
        let mask: dots32_t = ptn.alpha[y];
        graph_accesspage_func(0);
        if mask != 0 {
            vram_erase(vram_offset as vram_offset_t, mask);

            graph_accesspage_func(1);
            let page1: Planar<dots32_t> = vram_snap_planar_masked(vram_offset as vram_offset_t, mask);

            graph_accesspage_func(0);
            vram_or_planar(vram_offset as vram_offset_t, &page1);
        }
        vram_offset = vram_offset.wrapping_add(ROW_SIZE as u16);
        if vram_offset > PLANE_SIZE as u16 {
            break;
        }
        y += 1;
    }
}

/// Displays the given `ptn_id` at (⌊left/8⌋*8, top).
pub fn ptn_put_8(left: screen_x_t, top: vram_y_t, ptn_id: i16) {
    let mut vram_offset: uvram_offset_t = vram_offset_shift(left, top) as uvram_offset_t;
    let ptn = ptn_with_id_shift(ptn_id);

    unsafe {
        if ptn_sloppy_unput_before_alpha_put {
            ptn_sloppy_unput_16(left, top);
        }
    }
    let mut y: usize = 0;
    while y < PTN_H as usize {
        let mask: dots32_t = ptn.alpha[y];
        if mask != 0 {
            vram_erase(vram_offset as vram_offset_t, mask);
            ptn_or_masked(vram_offset as vram_offset_t, ptn, y, mask);
        }
        vram_offset = vram_offset.wrapping_add(ROW_SIZE as u16);
        if vram_offset > PLANE_SIZE as u16 {
            break;
        }
        y += 1;
    }
}

/// Restores the 16×16 pixels starting at (⌊left/8⌋*8, top) on VRAM page 0 with
/// the same (background) pixels from VRAM page 1, applying the alpha mask from
/// the given `quarter` of `ptn_id`.
pub fn ptn_unput_quarter_8(left: screen_x_t, top: vram_y_t, ptn_id: i16, quarter: i16) {
    let mut q = PTNQuarter::default();
    let mut vram_offset: vram_offset_t = vram_offset_shift(left, top);
    let ptn = ptn_with_id_shift(ptn_id);

    q.init(quarter);
    let mut y = q.y;
    while y < q.y + PTN_QUARTER_H {
        let mask_full: dots32_t = ptn.alpha[y as usize];

        graph_accesspage_func(0);

        let mask: dots16_t = (mask_full >> q.x) as dots16_t;
        if mask != 0 {
            vram_erase(vram_offset, mask);
            graph_accesspage_func(1);
            let page1: Planar<dots16_t> = vram_snap_planar_masked(vram_offset, mask);
            graph_accesspage_func(0);
            vram_or_planar(vram_offset, &page1);
        }
        vram_offset = vram_offset.wrapping_add(ROW_SIZE as i16);
        // No vram_offset bounds check here?!
        y += 1;
    }
}

/// Displays the given `quarter` of the given `ptn_id` at (⌊left/8⌋*8, top).
pub fn ptn_put_quarter_8(left: screen_x_t, top: vram_y_t, ptn_id: i16, quarter: i16) {
    let mut q = PTNQuarter::default();
    let mut vram_offset: vram_offset_t = vram_offset_shift(left, top);
    let ptn = ptn_with_id_shift(ptn_id);

    q.init(quarter);
    unsafe {
        if ptn_sloppy_unput_before_alpha_put {
            ptn_sloppy_unput_quarter_16(left, top);
        }
    }
    let mut y = q.y;
    while y < q.y + PTN_QUARTER_H {
        let mask_full: dots32_t = ptn.alpha[y as usize];
        let mask: dots16_t = (mask_full >> q.x) as dots16_t;
        if mask != 0 {
            vram_erase(vram_offset, mask);
            ptn_or_quarter_masked(vram_offset, ptn, y as usize, &q, mask);
        }
        vram_offset = vram_offset.wrapping_add(ROW_SIZE as i16);
        // No vram_offset bounds check here?!
        y += 1;
    }
}

/// 3 bytes' worth of dots, shifted by up to 7 dots to the right; the 4th byte
/// is always 0. (`dots16_unaligned_t`)
#[derive(Clone, Copy, Default)]
struct dots16_unaligned_t {
    d8: [u8; 4],
}

impl dots16_unaligned_t {
    fn d32(&self) -> u32 {
        u32::from_le_bytes(self.d8)
    }

    fn set(&mut self, dots: dots16_t, first_bit: i16) {
        let lo = (dots & 0xFF) as i32;
        let hi = (dots & 0xFF00) as i32;
        let fb = first_bit as i32;
        self.d8[0] = (lo >> fb) as u8;
        self.d8[1] = ((lo << (8 - fb)) | (hi >> (8 + fb))) as u8;
        self.d8[2] = (hi >> fb) as u8;
    }

    fn set_masked(&mut self, dots: dots16_t, first_bit: i16, mask: &dots16_unaligned_t) {
        let lo = (dots & 0xFF) as i32;
        let hi = (dots & 0xFF00) as i32;
        let fb = first_bit as i32;
        self.d8[0] = ((lo >> fb) as u8) & mask.d8[0];
        self.d8[1] = (((lo << (8 - fb)) | (hi >> (8 + fb))) as u8) & mask.d8[1];
        self.d8[2] = ((hi >> fb) as u8) & mask.d8[2];
    }
}

/// Displays the given `quarter` of the given `ptn_id` at (left, top).
pub fn ptn_put_quarter(left: screen_x_t, top: vram_y_t, ptn_id: i16, quarter: i16) {
    // Not a landmine in the original, as `left` is never negative there.
    let first_bit: i16 = left.rem_euclid(BYTE_DOTS);
    let mut mask_unaligned = dots16_unaligned_t::default();
    let mut dots_unaligned = dots16_unaligned_t::default();
    let mut vram_offset: uvram_offset_t = vram_offset_shift(left, top) as uvram_offset_t;
    let ptn = ptn_with_id_shift(ptn_id);

    // MODDERS: Yes, should have been || rather than &&...
    if (left < 0) && (left > (RES_X - PTN_QUARTER_W)) {
        return;
    }
    let mut q = PTNQuarter::default();
    q.init(quarter);
    let mut y = q.y;
    while y < q.y + PTN_QUARTER_H {
        let mut sprite: Planar<dots16_t> = Planar::default();
        for plane in 0..PLANE_COUNT {
            sprite[plane] = (ptn.planes[plane][y as usize] >> q.x) as dots16_t;
        }
        let mask: dots16_t = ptn_alpha_from(sprite.B, sprite.R, sprite.G, sprite.E);
        let vo = vram_offset as vram_offset_t;

        if first_bit == 0 {
            if mask != 0 {
                vram_erase(vo, mask);
                vram_or_masked_emptyopt(PL_B, vo, sprite.B, mask);
                vram_or_masked_emptyopt(PL_R, vo, sprite.R, mask);
                vram_or_masked_emptyopt(PL_G, vo, sprite.G, mask);
                vram_or_masked_emptyopt(PL_E, vo, sprite.E, mask);
            }
        } else if mask != 0 {
            mask_unaligned.set(mask, first_bit);
            vram_erase(vo, mask_unaligned.d32());
            for plane in 0..PLANE_COUNT {
                let dots = sprite[plane];
                if dots != 0 {
                    dots_unaligned.set_masked(dots, first_bit, &mask_unaligned);
                    vram_or::<u32>(plane, vo, dots_unaligned.d32());
                }
            }
        }
        vram_offset = vram_offset.wrapping_add(ROW_SIZE as u16);
        if vram_offset > PLANE_SIZE as u16 {
            break;
        }
        y += 1;
    }
}
