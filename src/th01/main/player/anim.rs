//! Port of th01/main/player/anim.hpp + anim.cpp: player animation sprites from
//! .BOS files, with a size other than PTN_W × PTN_H.

use super::player::PLAYER_W;
use crate::pc98::*;
use crate::planar::*;
use crate::th01::formats::bos::*;
use crate::th01::formats::pf::{arc_file_free, arc_file_get};
use crate::th01::hardware::graph::graph_accesspage_func;
use crate::th01::hardware::grph1to0::graph_hline_unput_masked_8;
use crate::th01::hardware::planar::vram_erase_on_0;

pub struct CPlayerAnim {
    pub images: Vec<bos_image_t>,
    pub vram_w: i16,
    pub h: pixel_t,
}

pub static mut player_48x48: CPlayerAnim = CPlayerAnim::new();
pub static mut player_48x32: CPlayerAnim = CPlayerAnim::new();

fn vram_offset_divmul_wtf(x: screen_x_t, y: vram_y_t) -> vram_offset_t {
    ((x + RES_X) / BYTE_DOTS)
        .wrapping_add(y.wrapping_mul(ROW_SIZE as i16))
        .wrapping_sub(ROW_SIZE as i16)
}

impl CPlayerAnim {
    pub const fn new() -> CPlayerAnim {
        CPlayerAnim { images: Vec::new(), vram_w: 0, h: 0 }
    }

    /// Loads all images from the .BOS file [fn_] inside the current packfile.
    pub fn load(&mut self, fn_: &str) {
        let info = bos_header_load(fn_, false);
        self.vram_w = info.vram_w as i16;
        self.h = info.h as pixel_t;
        let plane_size = info.plane_size as usize;

        self.images = (0..info.bos_image_count)
            .map(|_| {
                let mut read = || {
                    let mut plane = vec![0u8; plane_size];
                    arc_file_get(&mut plane);
                    plane
                };
                let mut image = bos_image_t::default();
                image.alpha = read();
                image.planes.B = read();
                image.planes.R = read();
                image.planes.G = read();
                image.planes.E = read();
                for p in 0..plane_size {
                    let alpha = !image.alpha[p];
                    image.alpha[p] = alpha;
                    image.planes.B[p] &= alpha;
                    image.planes.R[p] &= alpha;
                    image.planes.G[p] &= alpha;
                    image.planes.E[p] &= alpha;
                }
                image
            })
            .collect();
        arc_file_free();
    }

    pub fn free(&mut self) {
        self.images = Vec::new();
    }

    fn image(&self, image: i16) -> Option<&bos_image_t> {
        if image < 0 {
            return None;
        }
        self.images.get(image as usize)
    }

    /// Blits one row of [image], starting at byte [bos_p] of its planes.
    fn put_row(
        &self,
        image: &bos_image_t,
        mut vram_offset: vram_offset_t,
        intended_y: vram_y_t,
        bos_p: usize,
    ) {
        for p in bos_p..(bos_p + self.vram_w as usize) {
            // Clips at the left, right and top edges
            if (vram_offset / (ROW_SIZE as i16)) == intended_y && vram_offset >= 0 {
                if image.alpha[p] != 0 {
                    vram_erase_on_0(vram_offset, image.alpha[p]);
                    vram_or_emptyopt(PL_B, vram_offset, image.planes.B[p]);
                    vram_or_emptyopt(PL_R, vram_offset, image.planes.R[p]);
                    vram_or_emptyopt(PL_G, vram_offset, image.planes.G[p]);
                    vram_or_emptyopt(PL_E, vram_offset, image.planes.E[p]);
                }
            }
            vram_offset = vram_offset.wrapping_add(1);
        }
    }

    /// Restores pixels according to the alpha mask of [image] from VRAM page 1.
    pub fn unput_8(&self, left: screen_x_t, top: vram_y_t, image: i16) {
        let Some(image) = self.image(image) else { return };
        let mut vram_offset_row = vram_offset_divmul_wtf(left, top);
        let mut bos_p = 0usize;

        for _y in 0..self.h {
            let mut vram_offset = vram_offset_row;
            let intended_y = vram_intended_y_for(vram_offset_row, left);
            for _x in 0..self.vram_w {
                if (vram_offset / (ROW_SIZE as i16)) == intended_y
                    && vram_offset >= 0
                    && image.alpha[bos_p] != 0
                {
                    vram_erase_on_0(vram_offset, image.alpha[bos_p]);
                    vram_unput_masked_emptyopt_planar::<dots8_t>(vram_offset, image.alpha[bos_p]);
                }
                vram_offset = vram_offset.wrapping_add(1);
                bos_p += 1;
            }
            vram_offset_row = vram_offset_row.wrapping_add(ROW_SIZE as i16);
            if vram_offset_row >= PLANE_SIZE as i16 {
                break;
            }
        }
        graph_accesspage_func(0);
    }

    /// Blits [image] to (⌊left/8⌋*8, top) on VRAM page 0.
    pub fn put_0_8(&self, left: screen_x_t, top: vram_y_t, image: i16) {
        let Some(image) = self.image(image) else { return };
        let mut vram_offset_row = vram_offset_divmul_wtf(left, top);
        let mut bos_p = 0usize;

        for _y in 0..self.h {
            let intended_y = vram_intended_y_for(vram_offset_row, left);
            self.put_row(image, vram_offset_row, intended_y, bos_p);
            bos_p += self.vram_w as usize;
            vram_offset_row = vram_offset_row.wrapping_add(ROW_SIZE as i16);
            if vram_offset_row >= PLANE_SIZE as i16 {
                break;
            }
        }
        graph_accesspage_func(0);
    }

    /// Restores the pixels of [unput_image] that aren't covered by
    /// [put_image], then blits [put_image].
    pub fn unput_and_put_overlapped_8(
        &self,
        put_left: screen_x_t,
        put_top: vram_y_t,
        unput_left: screen_x_t,
        unput_top: vram_y_t,
        put_image: i16,
        unput_image: i16,
    ) {
        let distance = ((put_left + PLAYER_W) >> 3) - ((unput_left + PLAYER_W) >> 3);
        let Some(put) = self.image(put_image) else { return };
        let unput = self.image(unput_image);
        let w = self.vram_w as usize;
        let mut unput_mask = [0u8; 64 / 8];
        let mut bos_p = 0usize;
        // ((((x + RES_X) / 8) + (y << 6) + (y << 4)) - ROW_SIZE) is the same
        let mut vram_offset_row = vram_offset_divmul_wtf(put_left, put_top);

        for y in 0..self.h {
            let intended_y = vram_intended_y_for(vram_offset_row, put_left);
            let prev = |x: usize| unput.map_or(0, |u| u.alpha[bos_p + x]);
            let next = |x: usize| put.alpha[bos_p + x];

            if distance > 0 {
                unput_mask[0] = prev(0);
                for x in 1..w {
                    unput_mask[x] = !next(x - 1) & prev(x);
                }
            } else if distance < 0 {
                for x in 0..(w - 1) {
                    unput_mask[x] = !next(x + 1) & prev(x);
                }
                unput_mask[w - 1] = prev(w - 1);
            } else {
                for x in 0..w {
                    unput_mask[x] = !next(x) & prev(x);
                }
            }
            if unput_left >= 0 {
                graph_hline_unput_masked_8(unput_left, unput_top + y, &unput_mask, self.vram_w);
            } else {
                graph_hline_unput_masked_8(0, unput_top + y, &unput_mask[1..], self.vram_w - 1);
            }
            self.put_row(put, vram_offset_row, intended_y, bos_p);

            bos_p += w;
            vram_offset_row = vram_offset_row.wrapping_add(ROW_SIZE as i16);
            if vram_offset_row >= PLANE_SIZE as i16 {
                break;
            }
        }
        graph_accesspage_func(0);
    }
}
