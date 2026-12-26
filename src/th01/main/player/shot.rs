//! Port of th01/main/player/shot.hpp + shot.cpp

use super::super::playfld::*;
use super::orb::*;
use crate::pc98::*;
use crate::th01::formats::ptn::ptn_sloppy_unput_quarter_16;
use crate::th01::formats::ptn_main::{ptn_put_quarter_8, ptn_unput_quarter_8};
use crate::th01::math::overlap::*;
use crate::th01::snd::mdrv2::mdrv2_se_play;
use crate::th01::sprites::main_ptn::PTN_SHOT;
use crate::th01::sprites::pellet::{PELLET_H, PELLET_W};

pub const SHOT_COUNT: usize = 8;
pub const SHOT_W: pixel_t = 16;
pub const SHOT_H: pixel_t = 16;

const SHOT_SPRITE_MARGIN: pixel_t = 2;
const SHOT_DECAY_FRAMES: u8 = 7;

pub static mut unused_boss_stage_flag: bool = false; // ZUN bloat

pub struct CShots {
    pub left: [screen_x_t; SHOT_COUNT],
    pub top: [screen_y_t; SHOT_COUNT],
    pub unknown: [i16; SHOT_COUNT],

    // A shot slot can be considered "alive" if either of these are nonzero.
    pub moving: [bool; SHOT_COUNT],
    pub decay_frame: [u8; SHOT_COUNT],
}

pub static mut Shots: CShots = CShots::new();

fn decay_quarter(frame: u8) -> i16 {
    ((frame / 4) + 1) as i16
}

impl CShots {
    pub const fn new() -> CShots {
        CShots {
            left: [0; SHOT_COUNT],
            top: [0; SHOT_COUNT],
            unknown: [0x50, 0x60, 0x70, 0, 0, 0, 0, 0],
            moving: [false; SHOT_COUNT],
            decay_frame: [0; SHOT_COUNT],
        }
    }

    pub fn add(&mut self, new_left: screen_x_t, new_top: screen_y_t) {
        if new_left < PLAYFIELD_LEFT || new_left > (PLAYFIELD_RIGHT - 1) {
            return;
        }
        for i in 0..SHOT_COUNT {
            if self.moving[i] || self.decay_frame[i] != 0 {
                continue;
            }
            self.left[i] = new_left;
            self.top[i] = new_top;
            self.moving[i] = true;
            mdrv2_se_play(1);
            self.decay_frame[i] = 0;
            return;
        }
    }

    pub fn unput_and_reset(&mut self) {
        for i in 0..SHOT_COUNT {
            if self.moving[i] {
                ptn_sloppy_unput_quarter_16(self.left[i], self.top[i]);
                self.moving[i] = false;
            } else if self.decay_frame[i] != 0 {
                ptn_sloppy_unput_quarter_16(self.left[i], self.top[i]);
                self.decay_frame[i] = 0;
            }
        }
    }

    pub fn unput_update_render(&mut self) {
        for i in 0..SHOT_COUNT {
            if self.moving[i] {
                ptn_sloppy_unput_quarter_16(self.left[i], self.top[i]);
                self.top[i] -= 12;

                let (in_portal, orb_left, orb_top) =
                    unsafe { (orb_in_portal, orb_cur_left, orb_cur_top) };
                if !in_portal && self.hittest_orb(i, orb_left, orb_top) {
                    continue;
                }
                if self.top[i] >= PLAYFIELD_TOP {
                    ptn_put_quarter_8(self.left[i], self.top[i], PTN_SHOT, 0);
                } else {
                    self.moving[i] = false;
                }
            } else if self.decay_frame[i] != 0 {
                ptn_unput_quarter_8(
                    self.left[i], self.top[i], PTN_SHOT, decay_quarter(self.decay_frame[i]),
                );
                self.decay_frame[i] += 1;
                if self.decay_frame[i] > SHOT_DECAY_FRAMES {
                    self.decay_frame[i] = 0;
                    self.moving[i] = false;
                } else {
                    ptn_put_quarter_8(
                        self.left[i], self.top[i], PTN_SHOT, decay_quarter(self.decay_frame[i]),
                    );
                }
            }
        }
    }

    pub fn is_moving(&self, i: usize) -> bool {
        self.moving[i]
    }

    /// Processes any collision between *the given* shot and the Orb, placed at
    /// the given position, and returns true if they did collide.
    pub fn hittest_orb(&mut self, i: usize, orb_left: screen_x_t, orb_top: screen_y_t) -> bool {
        if !self.moving[i] {
            return false;
        }
        if !overlap_xywh_xywh_lt_gt(
            self.left[i], self.top[i], SHOT_W, SHOT_H, orb_left, orb_top, ORB_W, ORB_H,
        ) {
            return false;
        }
        let delta = self.left[i] - orb_left;
        unsafe {
            if delta > (SHOT_W / 2) {
                orb_velocity_x = OVX_4_LEFT;
            } else if delta == (SHOT_W / 2) {
                orb_velocity_x = OVX_0;
            } else if delta > -SHOT_W {
                orb_velocity_x = OVX_4_RIGHT;
            }
        }
        orb_force_new(0.0, OF_SHOT);
        self.moving[i] = false;

        // Yup, an extra orb update... *Very* sloppy!
        let velocity_x = unsafe { orb_velocity_x };
        orb_move_x(velocity_x);
        let velocity_y = orb_velocity_y_update();
        unsafe { orb_cur_top += velocity_y };
        true
    }

    fn on_hit(&mut self, i: usize) {
        ptn_sloppy_unput_quarter_16(self.left[i], self.top[i]);
        self.moving[i] = false;
        self.decay_frame[i] = 1;
        mdrv2_se_play(16);
    }

    /// Processes any collision between *any* shot and a pellet, placed at the
    /// given position, and returns true if they did collide.
    pub fn hittest_pellet(&mut self, pellet_left: screen_x_t, pellet_top: screen_y_t) -> bool {
        for i in 0..SHOT_COUNT {
            if !self.moving[i] || self.decay_frame[i] == 1 {
                continue;
            }
            if overlap_xywh_xywh_le_ge(
                self.left[i],
                self.top[i],
                SHOT_W - SHOT_SPRITE_MARGIN,
                SHOT_H - SHOT_SPRITE_MARGIN,
                pellet_left,
                pellet_top,
                PELLET_W - SHOT_SPRITE_MARGIN,
                PELLET_H - SHOT_SPRITE_MARGIN,
            ) {
                self.on_hit(i);
                return true;
            }
        }
        false
    }

    /// Processes any collision between *any* shot and a boss with the given
    /// hitbox, whose size excludes the shot sprite.
    pub fn hittest_boss(
        &mut self,
        hitbox_left: screen_x_t,
        hitbox_top: screen_y_t,
        hitbox_w_minus_shot_w: pixel_t,
        hitbox_h_minus_shot_h: pixel_t,
    ) -> bool {
        for i in 0..SHOT_COUNT {
            if !self.moving[i] {
                continue;
            }
            if overlap_xy_xywh_le_ge(
                self.left[i],
                self.top[i],
                hitbox_left,
                hitbox_top,
                hitbox_w_minus_shot_w,
                hitbox_h_minus_shot_h,
            ) {
                self.on_hit(i);
                return true;
            }
        }
        false
    }
}
