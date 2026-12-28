//! Port of th01/main/bullet/missile.hpp + missile.cpp

use crate::libs::master_lib::atan::iatan2;
use crate::pc98::*;
use crate::th01::formats::ptn::{ptn_load, ptn_put_quarter, PTN_QUARTER_H, PTN_QUARTER_W};
use crate::th01::hardware::egcrect::egc_copy_rect_1_to_0_16_word_w;
use crate::th01::hardware::input_mf::player_is_hit;
use crate::th01::main::player::player::{
    player_invincible, player_left, player_top, PLAYER_H, PLAYER_W,
};
use crate::th01::main::playfld::*;
use crate::th01::math::overlap::overlap_xy_lrtb_le_ge;
use crate::th01::math::subpixel::{subpixel_t, TO_PIXEL, TO_SP};
use crate::th01::resident::frame_rand;
use crate::th01::snd::mdrv2::mdrv2_se_play;
use crate::th01::sprites::main_ptn::{main_ptn_slot_t, PTN_ID};

pub const MISSILE_COUNT: usize = 50;

pub const MISSILE_W: pixel_t = PTN_QUARTER_W;
pub const MISSILE_H: pixel_t = PTN_QUARTER_H;

// Missiles explode when reaching these coordinates.
const MISSILE_LEFT_MIN: screen_x_t = PLAYFIELD_LEFT;
const MISSILE_TOP_MIN: screen_y_t = PLAYFIELD_TOP;
const MISSILE_LEFT_MAX: screen_x_t = PLAYFIELD_RIGHT - MISSILE_W;
const MISSILE_TOP_MAX: screen_y_t = PLAYFIELD_BOTTOM - 1;

/// Indicates that this missile hasn't been rendered before.
const MISSILE_NEW: subpixel_t = -1;

const MISSILE_CELS: i32 = 16;
const MISSILE_PTNS: i32 = MISSILE_CELS / 4;
const MISSILE_HIT_IMAGE: i16 = (MISSILE_CELS / 4) as i16;
const MISSILE_HIT_CELS: u8 = 2;

pub const MF_FREE: u8 = 0;
pub const MF_MOVING: u8 = 1;
pub const MF_HIT: u8 = 2;
const MF_HIT_LAST: u8 = MF_HIT + MISSILE_HIT_CELS - 1;

#[derive(Clone, Copy)]
pub struct CMissiles {
    cur_left: [subpixel_t; MISSILE_COUNT],
    cur_top: [subpixel_t; MISSILE_COUNT],
    prev_left: [subpixel_t; MISSILE_COUNT],
    prev_top: [subpixel_t; MISSILE_COUNT],
    velocity_x: [subpixel_t; MISSILE_COUNT],
    velocity_y: [subpixel_t; MISSILE_COUNT],
    /// Very bold to limit this to 8 bits!
    ptn_id_base: u8,
    pub flag: [u8; MISSILE_COUNT],
}

pub static mut Missiles: CMissiles = CMissiles::new();

impl CMissiles {
    pub const fn new() -> CMissiles {
        CMissiles {
            cur_left: [0; MISSILE_COUNT],
            cur_top: [0; MISSILE_COUNT],
            prev_left: [0; MISSILE_COUNT],
            prev_top: [0; MISSILE_COUNT],
            velocity_x: [0; MISSILE_COUNT],
            velocity_y: [0; MISSILE_COUNT],
            ptn_id_base: 0,
            flag: [MF_FREE; MISSILE_COUNT],
        }
    }

    /// Loads the missile sprites into the given .PTN [slot].
    pub fn load(&mut self, slot: main_ptn_slot_t) {
        ptn_load(slot, "boss3_m.ptn");
        self.ptn_id_base = PTN_ID(slot, 0) as u8;
    }

    /// Spawns a new missile if there is a free slot left. (The original takes
    /// the velocity as `double`, but is only ever called with whole pixels.)
    pub fn add(
        &mut self,
        left: screen_x_t,
        top: screen_y_t,
        velocity_x: pixel_t,
        velocity_y: pixel_t,
    ) {
        for i in 0..MISSILE_COUNT {
            if self.flag[i] != MF_FREE {
                continue;
            }
            self.cur_left[i] = TO_SP(left);
            self.cur_top[i] = TO_SP(top);
            self.prev_left[i] = MISSILE_NEW;
            self.velocity_x[i] = TO_SP(velocity_x);
            self.velocity_y[i] = TO_SP(velocity_y);
            self.flag[i] = MF_MOVING;
            return;
        }
    }

    pub fn reset(&mut self) {
        self.flag = [MF_FREE; MISSILE_COUNT];
    }

    /// Current .PTN ID and quarter for the missile at the given index.
    fn ptn_cel_for(&self, i: usize) -> (i16, i16) {
        const ANGLE_PER_PTN: i32 = 0x100 / MISSILE_PTNS;
        const ANGLE_PER_CEL: i32 = 0x100 / MISSILE_CELS;

        let angle = iatan2(self.velocity_y[i], self.velocity_x[i]) as i32;
        let (ptn, quarter) = if angle < 0 || angle >= (ANGLE_PER_PTN * MISSILE_PTNS) {
            (0, 0)
        } else {
            (angle / ANGLE_PER_PTN, (angle % ANGLE_PER_PTN) / ANGLE_PER_CEL)
        };
        (self.ptn_id_base as i16 + ptn as i16, quarter as i16)
    }

    fn sloppy_unput(&self, i: usize) {
        egc_copy_rect_1_to_0_16_word_w(
            TO_PIXEL(self.prev_left[i]),
            TO_PIXEL(self.prev_top[i]),
            15 + MISSILE_W,
            MISSILE_H,
        );
    }

    pub fn unput_update_render(&mut self) {
        let field = unsafe { frame_rand } & 1;
        let in_current_interlace_field = |i: usize| ((i as u32) % 2) == field;

        // Unput/update/explode
        for i in 0..MISSILE_COUNT {
            if self.flag[i] == MF_FREE {
                continue;
            }
            if in_current_interlace_field(i) && self.prev_left[i] != MISSILE_NEW {
                self.sloppy_unput(i);
            }
            if self.flag[i] == MF_MOVING {
                self.cur_left[i] = self.cur_left[i].wrapping_add(self.velocity_x[i]);
                self.cur_top[i] = self.cur_top[i].wrapping_add(self.velocity_y[i]);
                let left = TO_PIXEL(self.cur_left[i]);
                let top = TO_PIXEL(self.cur_top[i]);

                if !overlap_xy_lrtb_le_ge(
                    left,
                    top,
                    MISSILE_LEFT_MIN,
                    MISSILE_TOP_MIN,
                    MISSILE_LEFT_MAX,
                    MISSILE_TOP_MAX,
                ) {
                    self.flag[i] = MF_HIT;
                    self.sloppy_unput(i);

                    if left < MISSILE_LEFT_MIN {
                        self.prev_left[i] = TO_SP(MISSILE_LEFT_MIN);
                    } else if left > MISSILE_LEFT_MAX {
                        self.prev_left[i] = TO_SP(MISSILE_LEFT_MAX);
                    }
                    if top < MISSILE_TOP_MIN {
                        self.prev_top[i] = TO_SP(MISSILE_TOP_MIN);
                    } else if top > MISSILE_TOP_MAX {
                        self.prev_top[i] = TO_SP(PLAYFIELD_BOTTOM - (MISSILE_H / 2));
                    }
                }
            } else {
                if in_current_interlace_field(i) {
                    self.flag[i] += 1;
                }
                if self.flag[i] > MF_HIT_LAST {
                    self.flag[i] = MF_FREE;
                    self.sloppy_unput(i);
                    mdrv2_se_play(7);
                }
            }
        }

        // Render
        for i in 0..MISSILE_COUNT {
            if self.flag[i] == MF_FREE || !in_current_interlace_field(i) {
                continue;
            } else if self.flag[i] == MF_MOVING {
                let (ptn_id, quarter) = self.ptn_cel_for(i);
                ptn_put_quarter(
                    TO_PIXEL(self.cur_left[i]),
                    TO_PIXEL(self.cur_top[i]),
                    ptn_id,
                    quarter,
                );
                self.prev_left[i] = self.cur_left[i];
                self.prev_top[i] = self.cur_top[i];
            } else {
                ptn_put_quarter(
                    TO_PIXEL(self.prev_left[i]),
                    TO_PIXEL(self.prev_top[i]),
                    self.ptn_id_base as i16 + MISSILE_HIT_IMAGE,
                    (self.flag[i] - MF_HIT) as i16,
                );
            }
        }

        // Collision detection
        unsafe {
            if player_invincible {
                return;
            }
            for i in 0..MISSILE_COUNT {
                if self.flag[i] == MF_FREE {
                    continue;
                }
                // 46×46 pixels around the player's center point
                let left = TO_PIXEL(self.cur_left[i]);
                let top = TO_PIXEL(self.cur_top[i]);
                if left > (player_left - (MISSILE_W / 2))
                    && left < (player_left + ((PLAYER_W / 2) + (MISSILE_W / 2)))
                    && top < (player_top + PLAYER_H)
                    && top > (player_top - (MISSILE_H / 2))
                {
                    player_is_hit = true;
                    return;
                }
            }
        }
    }
}
