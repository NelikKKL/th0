//! Port of th01/main/boss/entity_a.hpp + entity_a.cpp: boss sprites from .BOS
//! files.
//!
//! TODO(port): only what the ported bosses need (not CBossAnim yet). Line-wise and wave blitting, the
//! precise unblitting functions and CBossAnim are still missing.

use crate::pc98::*;
use crate::planar::*;
use crate::th01::formats::bos::*;
use crate::th01::formats::pf::{arc_file_free, arc_file_get};
use crate::th01::hardware::egcrect::egc_copy_rect_1_to_0_16;
use crate::th01::hardware::graph::graph_accesspage_func;
use crate::th01::hardware::planar::vram_erase;
use crate::th01::math::wave::wave_x;
use crate::th01::main::player::orb::*;
use crate::th01::main::playfld::*;

pub const BOS_ENTITY_SLOT_COUNT: usize = 4;

const ORB_HITBOX_W: pixel_t = ORB_W / 2;
const ORB_HITBOX_H: pixel_t = ORB_W / 2;
const ORB_HITBOX_LEFT: pixel_t = (ORB_W / 2) - (ORB_HITBOX_W / 2);
const ORB_HITBOX_TOP: pixel_t = (ORB_H / 2) - (ORB_HITBOX_H / 2);
const ORB_HITBOX_RIGHT: pixel_t = (ORB_W / 2) + (ORB_HITBOX_W / 2);
const ORB_HITBOX_BOTTOM: pixel_t = (ORB_H / 2) + (ORB_HITBOX_H / 2);

/// Word-aligned image. Alpha bits are 1 where the sprite is transparent.
pub struct bos_word_image_t {
    pub planes: [Vec<dots16_t>; 4], // B, R, G, E
    pub alpha: Vec<dots16_t>,
}

pub static mut bos_entity_images: [Vec<bos_word_image_t>; BOS_ENTITY_SLOT_COUNT] =
    [Vec::new(), Vec::new(), Vec::new(), Vec::new()];

const PLANES: [usize; 4] = [PL_B, PL_R, PL_G, PL_E];

#[derive(Clone, Copy)]
pub struct CBossEntity {
    pub cur_left: screen_x_t,
    pub cur_top: screen_y_t,
    pub prev_left: screen_x_t,
    pub prev_top: screen_y_t,
    pub vram_w: i16,
    pub h: pixel_t,
    // Relative to VRAM
    pub move_clamp_left: screen_x_t,
    pub move_clamp_right: screen_x_t,
    pub move_clamp_top: screen_y_t,
    pub move_clamp_bottom: screen_y_t,
    // Relative to [cur_left] and [cur_top]
    pub hitbox_orb_left: pixel_t,
    pub hitbox_orb_right: pixel_t,
    pub hitbox_orb_top: pixel_t,
    pub hitbox_orb_bottom: pixel_t,
    pub prev_delta_y: pixel_t,
    pub prev_delta_x: pixel_t,
    pub bos_image_count: i16,
    bos_image: i16,
    unknown: i16,
    pub hitbox_orb_inactive: bool,
    /// Locks both movement and rendering via the locked_*() methods if nonzero.
    pub lock_frame: i16,
    pub bos_slot: usize,
}

pub static mut boss_entity_0: CBossEntity = CBossEntity::new();
pub static mut boss_entity_1: CBossEntity = CBossEntity::new();
pub static mut boss_entity_2: CBossEntity = CBossEntity::new();
pub static mut boss_entity_3: CBossEntity = CBossEntity::new();
pub static mut boss_entity_4: CBossEntity = CBossEntity::new();

impl CBossEntity {
    pub const fn new() -> CBossEntity {
        CBossEntity {
            cur_left: 0,
            cur_top: 0,
            prev_left: 0,
            prev_top: 0,
            vram_w: 0,
            h: 0,
            move_clamp_left: 0,
            move_clamp_right: 0,
            move_clamp_top: 0,
            move_clamp_bottom: 0,
            hitbox_orb_left: 0,
            hitbox_orb_right: 0,
            hitbox_orb_top: 0,
            hitbox_orb_bottom: 0,
            prev_delta_y: 0,
            prev_delta_x: 0,
            bos_image_count: 0,
            bos_image: 0,
            unknown: 0,
            hitbox_orb_inactive: false,
            lock_frame: 0,
            bos_slot: 0,
        }
    }

    /// Loads all images from the .BOS file [fn_] inside the current packfile
    /// into the given [slot].
    pub fn load(&mut self, fn_: &str, slot: usize) {
        let info = bos_header_load(fn_, true);
        self.vram_w = info.vram_w as i16;
        self.h = info.h as pixel_t;
        self.bos_image_count = info.bos_image_count as i16;
        let plane_size = info.plane_size as usize;

        let images: Vec<bos_word_image_t> = (0..info.bos_image_count)
            .map(|_| {
                let read = || -> Vec<dots16_t> {
                    let mut bytes = vec![0u8; plane_size];
                    arc_file_get(&mut bytes);
                    bytes.chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect()
                };
                let alpha = read();
                let planes = [read(), read(), read(), read()];
                bos_word_image_t { planes, alpha }
            })
            .collect();
        unsafe { bos_entity_images[slot] = images };
        self.bos_slot = slot;
        arc_file_free();
    }

    fn bos(&self, image: i16) -> Option<&'static bos_word_image_t> {
        if image < 0 || self.bos_image_count <= image {
            return None;
        }
        unsafe { bos_entity_images[self.bos_slot].get(image as usize) }
    }

    pub fn image(&self) -> i16 {
        self.bos_image
    }

    pub fn set_image(&mut self, image: i16) {
        self.bos_image = image;
    }

    /// Blits [image] to (⌊left/8⌋*8, top). Clips at the bottom edge of VRAM.
    pub fn put_8_at(&self, left: screen_x_t, top: vram_y_t, image: i16) {
        let Some(bos) = self.bos(image) else { return };
        let mut vram_offset_row = vram_offset_muldiv(left, top);
        let mut bos_p = 0usize;

        for _y in 0..self.h {
            let mut vram_offset = vram_offset_row;
            let intended_y = vram_intended_y_for(vram_offset_row, left);
            for _x in 0..(self.vram_w / 2) {
                if (vram_offset / (ROW_SIZE as i16)) == intended_y && !bos.alpha[bos_p] != 0 {
                    vram_erase(vram_offset, !bos.alpha[bos_p]);
                    for (i, plane) in PLANES.into_iter().enumerate() {
                        vram_or_emptyopt(plane, vram_offset, bos.planes[i][bos_p]);
                    }
                }
                vram_offset = vram_offset.wrapping_add(2);
                bos_p += 1;
            }
            vram_offset_row = vram_offset_row.wrapping_add(ROW_SIZE as i16);
            if vram_offset_row >= PLANE_SIZE as i16 {
                break;
            }
        }
    }

    /// Like unput_and_put_8(), but only blits the given [row] of [image] to
    /// (left, y). Also supports unaligned X positions.
    pub fn unput_and_put_1line(
        &self,
        left: screen_x_t,
        y: vram_y_t,
        image: i16,
        row: pixel_t,
    ) {
        let Some(bos) = self.bos(image) else { return };
        let vram_offset_row = vram_offset_shift(left, y);
        let first_bit: i16 = left & 7;
        let other_shift: i16 = 16 - first_bit;
        let mut vram_offset = vram_offset_row;
        let intended_y = vram_intended_y_for(vram_offset_row, left);
        let mut bos_p = ((self.vram_w / 2) * row) as usize;

        for _x in 0..(self.vram_w / 2) {
            if (vram_offset / (ROW_SIZE as i16)) == intended_y {
                let alpha: dots16_t = bos.alpha[bos_p];
                let mask: dots16_t = if first_bit == 0 {
                    alpha
                } else {
                    (alpha >> first_bit).wrapping_add(alpha << other_shift)
                };
                graph_accesspage_func(1);
                let mut bg = [0u16; 4];
                for (i, plane) in PLANES.into_iter().enumerate() {
                    bg[i] = vram_chunk::<dots16_t>(plane, vram_offset) & mask;
                }
                graph_accesspage_func(0);
                for (i, plane) in PLANES.into_iter().enumerate() {
                    let mut fg: dots16_t = bos.planes[i][bos_p];
                    if first_bit != 0 {
                        // ZUN bug: Arithmetic shift on a signed value
                        fg = (((fg as i16) >> first_bit) as dots16_t)
                            .wrapping_add(fg << other_shift);
                    }
                    vram_put(plane, vram_offset, fg | bg[i]);
                }
            }
            vram_offset = vram_offset.wrapping_add(2);
            bos_p += 1;
        }
    }

    pub fn put_8(&self) {
        self.put_8_at(self.cur_left, self.cur_top, self.bos_image);
    }

    /// Like put_8_at(), but restores all pixels in the sprite rectangle from
    /// VRAM page 1. Additionally clips at the top edge.
    pub fn unput_and_put_8(&self, left: screen_x_t, top: vram_y_t, image: i16) {
        let Some(bos) = self.bos(image) else { return };
        let mut vram_offset_row = vram_offset_muldiv(left, top);
        let mut bos_p = 0usize;

        for _y in 0..self.h {
            let mut vram_offset = vram_offset_row;
            let intended_y = vram_intended_y_for(vram_offset_row, left);
            for _x in 0..(self.vram_w / 2) {
                if vram_offset_at_intended_y_16(vram_offset, intended_y) && vram_offset >= 0 {
                    graph_accesspage_func(1);
                    let mut bg = [0u16; 4];
                    if bos.alpha[bos_p] != 0 {
                        for (i, plane) in PLANES.into_iter().enumerate() {
                            bg[i] = vram_chunk::<dots16_t>(plane, vram_offset) & bos.alpha[bos_p];
                        }
                    }
                    graph_accesspage_func(0);
                    for (i, plane) in PLANES.into_iter().enumerate() {
                        vram_put(plane, vram_offset, bos.planes[i][bos_p] | bg[i]);
                    }
                }
                vram_offset = vram_offset.wrapping_add(2);
                bos_p += 1;
            }
            vram_offset_row = vram_offset_row.wrapping_add(ROW_SIZE as i16);
            if vram_offset_row >= PLANE_SIZE as i16 {
                break;
            }
        }
    }

    /// Sets the position and the move clamping area. (Original defaults:
    /// PLAYFIELD_LEFT, PLAYFIELD_RIGHT + 96, PLAYFIELD_TOP,
    /// PLAYFIELD_BOTTOM - 96.)
    pub fn pos_set(&mut self, left: screen_x_t, top: screen_y_t, unknown: i16) {
        self.cur_left = left;
        self.cur_top = top;
        self.unknown = unknown;
        self.move_clamp_left = PLAYFIELD_LEFT;
        self.move_clamp_right = PLAYFIELD_RIGHT + 96;
        self.move_clamp_top = PLAYFIELD_TOP;
        self.move_clamp_bottom = PLAYFIELD_BOTTOM - 96;
    }

    /// pos_set() with a custom move clamping area.
    #[allow(clippy::too_many_arguments)]
    pub fn pos_set_clamped(
        &mut self,
        left: screen_x_t,
        top: screen_y_t,
        unknown: i16,
        move_clamp_left: screen_x_t,
        move_clamp_right: screen_x_t,
        move_clamp_top: screen_y_t,
        move_clamp_bottom: screen_y_t,
    ) {
        self.cur_left = left;
        self.cur_top = top;
        self.unknown = unknown;
        self.move_clamp_left = move_clamp_left;
        self.move_clamp_right = move_clamp_right;
        self.move_clamp_top = move_clamp_top;
        self.move_clamp_bottom = move_clamp_bottom;
    }

    /// Copies the .BOS header data of [src] to this instance.
    pub fn metadata_assign(&mut self, src: &CBossEntity) {
        self.bos_image_count = src.bos_image_count;
        self.bos_slot = src.bos_slot;
        self.vram_w = src.vram_w;
        self.h = src.h;
    }

    fn move_by(&mut self, delta_x: pixel_t, delta_y: pixel_t) {
        self.prev_delta_x = delta_x;
        self.prev_delta_y = delta_y;
        self.prev_left = self.cur_left;
        self.prev_top = self.cur_top;

        self.cur_left += delta_x;
        if self.move_clamp_left > self.cur_left {
            self.cur_left = self.move_clamp_left;
        }
        if self.move_clamp_right < self.cur_left {
            self.cur_left = self.move_clamp_right;
        }
        self.cur_top += delta_y;
        if self.cur_top < self.move_clamp_top {
            self.cur_top = self.move_clamp_top;
        }
        if self.cur_top > self.move_clamp_bottom {
            self.cur_top = self.move_clamp_bottom;
        }
    }

    pub fn locked_move_unput_and_put_8(
        &mut self,
        delta_x: pixel_t,
        delta_y: pixel_t,
        lock_frames: i16,
    ) {
        if self.lock_frame == 0 {
            self.move_by(delta_x, delta_y);

            let unput_left = if self.prev_delta_x > 0 {
                (self.prev_left / BYTE_DOTS) * BYTE_DOTS
            } else {
                ((self.cur_left / BYTE_DOTS) * BYTE_DOTS) + (self.vram_w * BYTE_DOTS)
            };
            egc_copy_rect_1_to_0_16(unput_left, self.prev_top, 8, self.h);

            let unput_top = if self.cur_top > self.prev_top {
                self.prev_top
            } else {
                self.cur_top + self.h
            };
            egc_copy_rect_1_to_0_16(
                self.prev_left,
                unput_top,
                self.vram_w << 3,
                (self.cur_top - self.prev_top).abs(),
            );

            self.unput_and_put_8(self.cur_left, self.cur_top, self.bos_image);
            self.lock_frame = 1;
        } else if self.lock_frame >= lock_frames {
            self.lock_frame = 0;
        } else {
            self.lock_frame += 1;
        }
    }

    pub fn locked_unput_and_put_8(&mut self) {
        self.locked_move_unput_and_put_8(0, 0, 3);
    }

    pub fn locked_move_and_put_8(&mut self, delta_x: pixel_t, delta_y: pixel_t, lock_frames: i16) {
        if self.lock_frame == 0 {
            self.move_by(delta_x, delta_y);
            self.put_8();
            self.lock_frame = 1;
        } else if self.lock_frame >= lock_frames {
            self.lock_frame = 0;
        } else {
            self.lock_frame += 1;
        }
    }

    pub fn unlock_put_lock_8(&mut self) {
        self.lock_frame = 0;
        self.locked_move_and_put_8(0, 0, 3);
    }

    pub fn unlock_put_image_lock_8(&mut self, image: i16) {
        self.lock_frame = 0;
        self.bos_image = image;
        self.locked_move_and_put_8(0, 0, 3);
    }

    pub fn unlock_unput_put_image_lock_8(&mut self, image: i16) {
        self.lock_frame = 0;
        self.bos_image = image;
        self.locked_unput_and_put_8();
    }

    pub fn pos_cur_set(&mut self, left: screen_x_t, top: screen_y_t) {
        self.cur_left = left;
        self.cur_top = top;
    }

    /// Width of the area that egc_wave_unput() has to restore.
    pub fn w_aligned(&self) -> pixel_t {
        (self.vram_w * BYTE_DOTS) + 16
    }

    /// Blits the given [row] of [image] to (left, y), without unblitting.
    /// Also supports unaligned X positions.
    pub fn put_1line(&self, left: screen_x_t, y: vram_y_t, image: i16, row: pixel_t) {
        let Some(bos) = self.bos(image) else { return };
        let vram_offset_row = vram_offset_shift(left, y);
        let first_bit: i16 = left & 7;
        let other_shift: i16 = 8 - first_bit;
        let mut vram_offset = vram_offset_row;
        let intended_y = vram_intended_y_for(vram_offset_row, left);
        let mut bos_p = ((self.vram_w / 2) * row) as usize;

        for _x in 0..(self.vram_w / 2) {
            if (vram_offset / (ROW_SIZE as i16)) == intended_y {
                let alpha = (!bos.alpha[bos_p]).to_le_bytes();
                for b in 0..2 {
                    let o = vram_offset.wrapping_add(b as i16);
                    if first_bit == 0 {
                        vram_erase::<dots8_t>(o, alpha[b]);
                        for (i, plane) in PLANES.into_iter().enumerate() {
                            vram_or8(plane, o, bos.planes[i][bos_p].to_le_bytes()[b]);
                        }
                    } else {
                        vram_erase::<dots8_t>(o, alpha[b] >> first_bit);
                        vram_erase::<dots8_t>(o.wrapping_add(1), alpha[b] << other_shift);
                        for (i, plane) in PLANES.into_iter().enumerate() {
                            let dots = bos.planes[i][bos_p].to_le_bytes()[b];
                            vram_or8(plane, o, dots >> first_bit);
                            vram_or8(plane, o.wrapping_add(1), dots << other_shift);
                        }
                    }
                }
            }
            vram_offset = vram_offset.wrapping_add(2);
            bos_p += 1;
        }
    }

    /// Blits [image] with a sine wave applied to the X position of each row.
    #[allow(clippy::too_many_arguments)]
    pub fn wave_put(
        &self,
        left: screen_x_t,
        top: vram_y_t,
        image: i16,
        len: i16,
        amp: pixel_t,
        phase: i16,
    ) {
        let mut t: i16 = phase;
        for bos_y in 0..self.h {
            let x: screen_x_t = wave_x(amp, t).wrapping_add(left);
            t = t.wrapping_add(0x100 / len);
            self.put_1line(x, top + bos_y, image, bos_y);
        }
    }

    /// Sets the area that the Orb's centered hitbox has to fully overlap,
    /// relative to the top-left corner of the image.
    pub fn hitbox_orb_set(&mut self, left: pixel_t, top: pixel_t, right: pixel_t, bottom: pixel_t) {
        self.hitbox_orb_left = left + ORB_HITBOX_W;
        self.hitbox_orb_right = right - ORB_HITBOX_W;
        self.hitbox_orb_top = top + ORB_HITBOX_H;
        self.hitbox_orb_bottom = bottom - ORB_HITBOX_H;
    }

    pub fn hittest_orb(&self) -> bool {
        if self.hitbox_orb_inactive {
            return false;
        }
        let (orb_left, orb_top) = unsafe { (orb_prev_left, orb_prev_top) };
        (self.hitbox_orb_left + self.cur_left - ORB_HITBOX_RIGHT) <= orb_left
            && (self.hitbox_orb_right + self.cur_left - ORB_HITBOX_LEFT) >= orb_left
            && (self.cur_top + self.hitbox_orb_top - ORB_HITBOX_BOTTOM) <= orb_top
            && (self.cur_top + self.hitbox_orb_bottom - ORB_HITBOX_TOP) >= orb_top
    }
}

/// Frees all images in the given [slot].
pub fn bos_entity_free(slot: usize) {
    unsafe { bos_entity_images[slot] = Vec::new() };
}
