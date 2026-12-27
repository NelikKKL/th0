//! Port of th01/main/bullet/laser_s.hpp + laser_s.cpp: "shootout" lasers.

use crate::libs::master_lib::atan::iatan2;
use crate::libs::master_lib::sin8::{cos8, sin8};
use crate::pc98::*;
use crate::planar::*;
use crate::th01::hardware::egcrect::egc_copy_rect_1_to_0_16;
use crate::th01::hardware::graph::{graph_r_line_unput, grcg_off_func, grcg_setcolor_rmw};
use crate::th01::hardware::input_mf::player_is_hit;
use crate::th01::main::player::player::{player_invincible, player_left, player_top, PLAYER_W};
use crate::th01::main::playfld::*;
use crate::th01::sprites::laser_s::sSHOOTOUT_LASER;

pub const SHOOTOUT_LASER_COUNT: usize = 10;
pub const SHOOTOUT_LASER_W_MAX: pixel_t = 8;

/// Q24.8 fixed-point, matching the precision of [SinTable8] and [CosTable8].
pub type laser_pixel_t = i32;

pub const fn to_laser_pixel(pixel_v: pixel_t) -> laser_pixel_t {
    (pixel_v as laser_pixel_t) << 8
}

#[derive(Clone, Copy)]
pub struct CShootoutLaser {
    pub origin_left: laser_pixel_t,
    pub origin_y: laser_pixel_t,
    pub ray_start_left: laser_pixel_t,
    pub ray_start_y: laser_pixel_t,
    // For internal iteration over each ray segment
    ray_i_left: laser_pixel_t,
    ray_i_y: laser_pixel_t,
    pub ray_length: pixel_t,
    pub ray_moveout_speed: pixel_t,
    pub step_y: laser_pixel_t, // per ray pixel, [-1.0, +1.0]
    pub step_x: laser_pixel_t, // per ray pixel, [-1.0, +1.0]
    pub ray_extend_speed: pixel_t,
    pub alive: bool,
    pub age: i16,
    /// At this [age], [ray_extend_speed] stops being added to [ray_length],
    /// and [ray_start_*] starts being moved by [ray_moveout_speed] instead.
    pub moveout_at_age: i16,
    pub col: u8,
    pub width_cel: u8,
    pub damaging: bool,
    // ([target_*], [velocity_*], [unknown], [unused_*] and [id] of the
    // original are written but never read.)
}

pub static mut shootout_lasers: [CShootoutLaser; SHOOTOUT_LASER_COUNT] =
    [CShootoutLaser::new(); SHOOTOUT_LASER_COUNT];

impl CShootoutLaser {
    pub const fn new() -> CShootoutLaser {
        CShootoutLaser {
            origin_left: 0,
            origin_y: 0,
            ray_start_left: 0,
            ray_start_y: 0,
            ray_i_left: 0,
            ray_i_y: 0,
            ray_length: 0,
            ray_moveout_speed: 0,
            step_y: 0,
            step_x: 0,
            ray_extend_speed: 0,
            alive: false,
            age: 0,
            moveout_at_age: 0,
            col: 0,
            width_cel: 0,
            damaging: false,
        }
    }

    /// Does nothing if this laser is already [alive], and patterns do rely on
    /// that behavior.
    #[allow(clippy::too_many_arguments)]
    pub fn spawn(
        &mut self,
        origin_left: screen_x_t,
        origin_y: vram_y_t,
        target_left: screen_x_t,
        target_y: vram_y_t,
        speed_multiplied_by_8: i16,
        col: vc2,
        moveout_at_age: i16,
        w: pixel_t,
    ) {
        if self.alive {
            return;
        }
        self.origin_left = to_laser_pixel(origin_left);
        self.origin_y = to_laser_pixel(origin_y);
        self.ray_start_left = self.origin_left;
        self.ray_start_y = self.origin_y;

        let angle = iatan2(
            target_y.wrapping_sub(origin_y),
            target_left.wrapping_sub(origin_left),
        ) as u8;
        self.step_x = cos8(angle as i32) as laser_pixel_t;
        self.step_y = sin8(angle as i32) as laser_pixel_t;
        self.ray_extend_speed = speed_multiplied_by_8 / 8;

        self.width_cel = (w - 1) as u8;
        self.alive = true;
        self.damaging = true;
        self.moveout_at_age = moveout_at_age;
        self.age = 0;
        self.col = col as u8;
        self.ray_moveout_speed = self.ray_extend_speed;
        self.ray_length = 0;
    }

    fn hittest_and_render(&mut self, put: bool) {
        let mut left: screen_x_t = (self.ray_i_left >> 8) as screen_x_t;
        let mut y: vram_y_t = (self.ray_i_y >> 8) as vram_y_t;
        let preshifts = &sSHOOTOUT_LASER[(self.width_cel as usize) % sSHOOTOUT_LASER.len()];
        let mut dots: dots16_t = 0;
        let pixel_count: u16;

        if put {
            pixel_count = self.ray_length as u16;
            grcg_setcolor_rmw(self.col as vc2);
        } else {
            pixel_count = self.ray_moveout_speed as u16;
        }

        for _i in 0..pixel_count {
            if ((left >> BYTE_BITS) as i32) != (self.ray_i_left >> (8 + BYTE_BITS))
                || (y as i32) != (self.ray_i_y >> 8)
            {
                if put {
                    grcg_put16(vram_offset_shift(left, y), dots);
                    dots = 0;

                    unsafe {
                        if !player_invincible
                            && self.damaging
                            && y > (player_top + 8)
                            && (player_left + ((PLAYER_W / 8) * 1)) <= left
                            && (player_left + ((PLAYER_W / 8) * 6)) > left
                        {
                            player_is_hit = true;
                        }
                    }
                }
                left = (self.ray_i_left >> 8) as screen_x_t;
                y = (self.ray_i_y >> 8) as vram_y_t;
                if left > (PLAYFIELD_RIGHT - 2)
                    || left < PLAYFIELD_LEFT
                    || y < PLAYFIELD_TOP
                    || y > (PLAYFIELD_BOTTOM - 1)
                {
                    break;
                }
            }

            dots |= preshifts[((self.ray_i_left >> 8) & (BYTE_MASK as i32)) as usize];

            if !put {
                egc_copy_rect_1_to_0_16(
                    (self.ray_i_left >> 8) as screen_x_t,
                    (self.ray_i_y >> 8) as vram_y_t,
                    16,
                    1,
                );
            }
            self.ray_i_left += self.step_x;
            self.ray_i_y += self.step_y;
        }

        if put {
            grcg_off_func();
        }
    }

    pub fn update_hittest_and_render(&mut self) {
        if !self.alive {
            return;
        }
        if self.age >= self.moveout_at_age {
            self.ray_i_left = self.ray_start_left;
            self.ray_i_y = self.ray_start_y;

            self.hittest_and_render(false);

            // hittest_and_render() has conveniently advanced [ray_i_*] by
            // [ray_moveout_speed]...
            self.ray_start_left = self.ray_i_left;
            self.ray_start_y = self.ray_i_y;
            if self.ray_start_left >= to_laser_pixel(PLAYFIELD_RIGHT)
                || self.ray_start_left < to_laser_pixel(PLAYFIELD_LEFT)
                || self.ray_start_y < to_laser_pixel(PLAYFIELD_TOP)
                || self.ray_start_y >= to_laser_pixel(PLAYFIELD_BOTTOM)
            {
                self.alive = false;
                return;
            }
        } else {
            self.ray_length += self.ray_extend_speed;
        }
        self.age += 1;
        self.ray_i_left = self.ray_start_left;
        self.ray_i_y = self.ray_start_y;

        self.hittest_and_render(true);
    }

    /// Tries to unblit the entire laser, but fails hilariously.
    pub fn unput_and_reset(&mut self) {
        if self.alive {
            // ZUN bug: Passes Q24.8 values truncated to 16 bits as screen
            // coordinates, and unblits from the origin to the start of the ray
            // rather than over the ray itself.
            graph_r_line_unput(
                self.ray_start_left as screen_x_t,
                self.ray_start_y as vram_y_t,
                self.origin_left as screen_x_t,
                self.origin_y as vram_y_t,
            );
            self.alive = false;
        }
    }
}

/// The per-frame update of all lasers in main().
pub fn shootout_lasers_update_hittest_and_render() {
    for i in 0..SHOOTOUT_LASER_COUNT {
        unsafe { shootout_lasers[i].update_hittest_and_render() };
    }
}

/// `shootout_lasers_unput_and_reset_broken(i, count)`
pub fn shootout_lasers_unput_and_reset_broken(count: usize) {
    for i in 0..count {
        unsafe { shootout_lasers[i].unput_and_reset() };
    }
}

/// Forgets all lasers without unblitting them. Not in the original, which
/// restarts its process after a boss fight instead.
pub fn shootout_lasers_reset() {
    unsafe { shootout_lasers = [CShootoutLaser::new(); SHOOTOUT_LASER_COUNT] };
}
