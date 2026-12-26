//! Port of th01/main/bullet/pellet.hpp + pellet.cpp
//!
//! The original's global "current pellet" pointer `p` is `self` here, and the
//! `*_for_cur()` methods are methods of `Pellet`.

use super::super::player::orb::*;
use super::super::player::player::*;
use super::super::player::shot::*;
use super::super::playfld::*;
use super::pellet_c::{pellet_cloud_put_8, pellet_cloud_unput_8};
use super::pellet_s::PELLET_SPEED_MULTIPLIER;
use crate::libs::master_lib::atan::iatan2;
use crate::libs::master_lib::random::irand;
use crate::pc98::*;
use crate::planar::*;
use crate::th01::hardware::egcrect::egc_copy_rect_1_to_0_16_word_w;
use crate::th01::hardware::graph::{grcg_off_func, grcg_setcolor_rmw};
use crate::th01::hardware::input_mf::player_is_hit;
use crate::th01::math::overlap::overlap_xywh_xywh_lt_gt;
use crate::th01::math::polar::{polar_x, polar_y};
use crate::th01::math::subpixel::*;
use crate::th01::math::vector::{vector2, vector2_between};
use crate::th01::rank::*;
use crate::th01::resident::{rank, resident};
use crate::th01::sprites::pellet::{sPELLET, PELLET_H, PELLET_W};
use crate::th01::v_colors::V_WHITE;

pub const PELLET_COUNT: usize = 100;

pub const PELLET_SLING_DELTA_ANGLE: i16 = 0x08;
pub const PELLET_SPIN_DELTA_ANGLE: i16 = 0x04;
const PELLET_SPIN_CIRCLE_RADIUS: subpixel_t = 16 * SUBPIXEL_FACTOR;
const PELLET_CHASE_TOP_MAX: subpixel_t = (PLAYFIELD_BOTTOM - 80) * SUBPIXEL_FACTOR;

const PELLET_LEFT_MIN: screen_x_t = PLAYFIELD_LEFT;
const PELLET_LEFT_MAX: screen_x_t = PLAYFIELD_RIGHT - PELLET_W;
const PELLET_TOP_MIN: screen_y_t = PLAYFIELD_TOP;
const PELLET_TOP_MAX: screen_y_t = PLAYFIELD_BOTTOM;
const PELLET_BOUNCE_TOP_MIN: screen_y_t = PLAYFIELD_TOP + ((PELLET_H / 4) * 3);
const PELLET_VELOCITY_MAX: subpixel_t = 8 * SUBPIXEL_FACTOR;

const PELLET_DESTROY_SCORE: u16 = 10;
const PELLET_DECAY_FRAMES: i16 = 20;
const PELLET_DECAY_CELS: i16 = 2;

fn decay_frames_for_cel(cel: i16) -> i16 {
    (PELLET_DECAY_FRAMES / PELLET_DECAY_CELS) * cel
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum pellet_motion_t {
    PM_REGULAR = 0,
    PM_GRAVITY = 1,
    PM_SLING_AIMED = 2,
    PM_BOUNCE_FROM_TOP_THEN_GRAVITY = 3,
    PM_FALL_STRAIGHT_FROM_TOP_THEN_REGULAR = 4,
    PM_SPIN = 5,
    PM_CHASE = 6,
}
pub use pellet_motion_t::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum pellet_sling_direction_t {
    PSD_NONE = 0,
    PSD_CLOCKWISE = 1,
    PSD_COUNTERCLOCKWISE = 2,
}
pub use pellet_sling_direction_t::*;

/// The PG_?_ number indicates the number of pellets created by this group.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum pellet_group_t {
    /// Not a valid pellet type, due to a potential ZUN bug in
    /// group_velocity_set()!
    PG_NONE = 0,

    PG_1 = 1,
    PG_1_AIMED = 12,

    PG_2_SPREAD_WIDE = 13,
    PG_2_SPREAD_NARROW,
    PG_3_SPREAD_WIDE,
    PG_3_SPREAD_NARROW,
    PG_4_SPREAD_WIDE,
    PG_4_SPREAD_NARROW,
    PG_5_SPREAD_WIDE,
    PG_5_SPREAD_NARROW,

    PG_2_SPREAD_WIDE_AIMED,
    PG_2_SPREAD_NARROW_AIMED,
    PG_3_SPREAD_WIDE_AIMED,
    PG_3_SPREAD_NARROW_AIMED,
    PG_4_SPREAD_WIDE_AIMED,
    PG_4_SPREAD_NARROW_AIMED,
    PG_5_SPREAD_WIDE_AIMED,
    PG_5_SPREAD_NARROW_AIMED,

    /// -11.25 deg to +11.25 deg, around the player
    PG_1_RANDOM_NARROW_AIMED = 29,
    /// -45 deg to +45 deg, facing down
    PG_1_RANDOM_WIDE = 30,
}
pub use pellet_group_t::*;

/// Aimed versions of the n-way spreads have values >= this one.
pub const PG_AIMED_SPREADS: pellet_group_t = PG_2_SPREAD_WIDE_AIMED;

#[derive(Clone, Copy)]
pub struct Pellet {
    pub moving: bool,
    pub motion_type: pellet_motion_t,

    // Automatically calculated every frame for PM_SPIN
    pub cur_left: Subpixel,
    pub cur_top: Subpixel,

    pub spin_center: SPPoint, // only used for PM_SPIN
    pub prev_left: Subpixel,
    pub prev_top: Subpixel,
    pub from_group: pellet_group_t,
    pub velocity: SPPoint,      // unused for PM_SPIN
    pub spin_velocity: SPPoint, // only used for PM_SPIN

    // Used only for poor attempts at reducing flickering. Does not disable
    // hit testing if true.
    pub not_rendered: bool,

    pub age: i16,
    pub speed: Subpixel, // for recalculating velocities with certain motion types
    pub decay_frame: i16,
    pub cloud_frame: i16,
    pub cloud_left: screen_x_t, // Not subpixels!
    pub cloud_top: screen_y_t,  // Not subpixels!
    pub angle: i16,             // for recalculating velocities with certain motion types

    // Direction for PM_SLING_AIMED. Not reset when a pellet is destroyed -
    // and therefore effectively only calculated once for every instance of
    // this structure.
    pub sling_direction: pellet_sling_direction_t,
}

pub struct CPellets {
    pub pellets: [Pellet; PELLET_COUNT],

    // Only used to skip the looping over all pellets in the spawn functions if
    // this reached [PELLET_COUNT].
    pub alive_count_excluding_cloud_pellets_after_reset: i16,

    unknown_zero: [i16; 10], // ZUN bloat
    pub unknown_seven: i16,  // ZUN bloat

    // Rendering pellets at odd or even indices this frame?
    pub interlace_field: bool,
    pub spawn_with_cloud: bool,
}

pub static mut Pellets: CPellets = CPellets::new();

/// If true, hit testing against the Orb, deflection and rendering are done for
/// only half of the pellets each frame.
pub static mut pellet_interlace: bool = false;
pub static mut pellet_destroy_score_delta: u16 = 0;

fn vector2_to_player_from(
    x: screen_x_t,
    y: screen_y_t,
    ret_x: &mut subpixel_t,
    ret_y: &mut subpixel_t,
    length: subpixel_t,
    plus_angle: u8,
) {
    let angle = (iatan2(
        player_center_y() - y,
        (player_center_x() - (PELLET_W / 2)) - x,
    ) + plus_angle as i16) as u8;
    *ret_x = polar_x(0, length, angle as i32);
    *ret_y = polar_y(0, length, angle as i32);
}

/// Sets the velocity for pellet #[i] in the given [group]. Returns true if
/// this was the last pellet for this group.
fn group_velocity_set(
    ret_x: &mut Subpixel,
    ret_y: &mut Subpixel,
    group: pellet_group_t,
    speed: subpixel_t,
    i: &mut i16,
    pellet_left: screen_x_t,
    pellet_top: screen_y_t,
) -> bool {
    // Due to this default, invalid group values will lead to add_group()
    // repeatedly calling this function, until it completely filled the pellet
    // array with identical bullets.
    let mut done = false;
    let mut angle: u8 = 0x00;
    let mut spread_delta: u8 = 0x00;
    // `to_aim_or_not_to_aim()`: None = the velocity is already set
    let mut aim: Option<bool> = None;

    match group {
        PG_NONE => {}
        PG_1 => {
            ret_y.v = speed;
            ret_x.set_f32(0.0);
            done = true;
        }
        PG_1_AIMED => {
            vector2_between(
                pellet_left,
                pellet_top,
                player_center_x() - PELLET_W,
                player_center_y(),
                &mut ret_x.v,
                &mut ret_y.v,
                speed,
            );
            done = true;
        }

        PG_2_SPREAD_WIDE | PG_2_SPREAD_WIDE_AIMED | PG_2_SPREAD_NARROW
        | PG_2_SPREAD_NARROW_AIMED => {
            if matches!(group, PG_2_SPREAD_WIDE | PG_2_SPREAD_WIDE_AIMED) {
                spread_delta = 0x08;
            }
            if *i == 0 {
                angle = 0x04 + spread_delta;
            } else if *i == 1 {
                angle = 0u8.wrapping_sub(0x04 + spread_delta);
                done = true;
            }
            aim = Some(group >= PG_AIMED_SPREADS);
        }

        PG_3_SPREAD_WIDE | PG_3_SPREAD_WIDE_AIMED | PG_3_SPREAD_NARROW
        | PG_3_SPREAD_NARROW_AIMED => {
            if matches!(group, PG_3_SPREAD_WIDE | PG_3_SPREAD_WIDE_AIMED) {
                spread_delta = 0x05;
            }
            if *i == 0 {
                angle = 0x00;
            } else if *i == 1 {
                angle = 0x04 + spread_delta;
            } else if *i == 2 {
                angle = 0u8.wrapping_sub(0x04 + spread_delta);
                done = true;
            }
            aim = Some(group >= PG_AIMED_SPREADS);
        }

        PG_4_SPREAD_WIDE | PG_4_SPREAD_WIDE_AIMED | PG_4_SPREAD_NARROW
        | PG_4_SPREAD_NARROW_AIMED => {
            if matches!(group, PG_4_SPREAD_WIDE | PG_4_SPREAD_WIDE_AIMED) {
                spread_delta = 0x04;
            }
            if *i == 0 {
                angle = 0x04 + spread_delta;
            } else if *i == 1 {
                angle = 0u8.wrapping_sub(0x04 + spread_delta);
            } else if *i == 2 {
                angle = 0x0C + (spread_delta * 3);
            } else if *i == 3 {
                angle = 0u8.wrapping_sub(0x0C + (spread_delta * 3));
                done = true;
            }
            aim = Some(group >= PG_AIMED_SPREADS);
        }

        PG_5_SPREAD_WIDE | PG_5_SPREAD_WIDE_AIMED | PG_5_SPREAD_NARROW
        | PG_5_SPREAD_NARROW_AIMED => {
            if matches!(group, PG_5_SPREAD_WIDE | PG_5_SPREAD_WIDE_AIMED) {
                spread_delta = 0x04;
            }
            if *i == 0 {
                angle = 0x00;
            } else if *i == 1 {
                angle = 0x04 + spread_delta;
            } else if *i == 2 {
                angle = 0u8.wrapping_sub(0x04 + spread_delta);
            } else if *i == 3 {
                angle = 0x08 + (spread_delta * 2);
            } else if *i == 4 {
                angle = 0u8.wrapping_sub(0x08 + (spread_delta * 2));
                done = true;
            }
            aim = Some(group >= PG_AIMED_SPREADS);
        }

        PG_1_RANDOM_NARROW_AIMED => {
            angle = ((irand() & 0x0F) - 0x07) as u8;
            done = true;
            aim = Some(true);
        }

        PG_1_RANDOM_WIDE => {
            angle = ((irand() & 0x3F) + 0x20) as u8;
            done = true;
            vector2(&mut ret_x.v, &mut ret_y.v, speed, angle);
        }
    }

    match aim {
        Some(true) => vector2_to_player_from(
            pellet_left, pellet_top, &mut ret_x.v, &mut ret_y.v, speed, angle,
        ),
        // Static group; add a 90° angle, so that 0° points downwards
        Some(false) => vector2(&mut ret_x.v, &mut ret_y.v, speed, angle.wrapping_add(0x40)),
        None => {}
    }
    *i += 1;
    done
}

fn base_speed_for_rank() -> subpixel_t {
    match unsafe { rank } as rank_t {
        RANK_EASY => to_sp(0.0),
        RANK_NORMAL => to_sp(0.375),
        RANK_HARD => to_sp(0.75),
        _ => to_sp(1.125),
    }
}

fn speed_set(speed: &mut subpixel_t) {
    *speed = speed.wrapping_add(base_speed_for_rank());
    // 16-bit `int` arithmetic
    let pellet_speed = unsafe { resident.pellet_speed };
    *speed = speed.wrapping_add(pellet_speed.wrapping_mul(*speed) / PELLET_SPEED_MULTIPLIER);
    if *speed < to_sp(1.0) {
        *speed = to_sp(1.0);
    }
}

pub fn pellet_put(left: screen_x_t, top: vram_y_t, cel: usize) {
    let mut vram_offset: vram_offset_t = vram_offset_shift(left, top);
    let dots = &sPELLET[cel][(left & 7) as usize];
    for y in 0..PELLET_H as usize {
        grcg_put(vram_offset, dots[y]);
        vram_offset = vram_offset.wrapping_add(ROW_SIZE as i16);
        if vram_offset >= PLANE_SIZE as i16 {
            return;
        }
    }
}

pub fn pellet_render(left: screen_x_t, top: screen_y_t, cel: usize) {
    grcg_setcolor_rmw(V_WHITE);
    pellet_put(left, top, cel);
    grcg_off_func();
}

fn overlaps_shot(pellet_left: screen_x_t, pellet_top: screen_y_t, i: usize) -> bool {
    let (left, top) = unsafe { (Shots.left[i], Shots.top[i]) };
    overlap_xywh_xywh_lt_gt(
        pellet_left, pellet_top, PELLET_W, PELLET_H, left, top, SHOT_W, SHOT_H,
    )
}

fn overlaps_orb(pellet_left: screen_x_t, pellet_top: screen_y_t) -> bool {
    let (left, top) = unsafe { (orb_cur_left, orb_cur_top) };
    overlap_xywh_xywh_lt_gt(
        pellet_left, pellet_top, PELLET_W, PELLET_H, left, top, ORB_W, ORB_H,
    )
}

/// `chase(cur, target)`
fn chase(cur: subpixel_t, target: subpixel_t) -> subpixel_t {
    if cur > target {
        to_sp(-0.0625)
    } else if cur < target {
        to_sp(0.0625)
    } else {
        to_sp(0.0)
    }
}

impl Pellet {
    pub const fn new() -> Pellet {
        const ZERO: Subpixel = Subpixel::new(0);
        const POINT: SPPoint = SPPoint { x: ZERO, y: ZERO };
        Pellet {
            moving: false,
            motion_type: PM_REGULAR,
            cur_left: ZERO,
            cur_top: ZERO,
            spin_center: POINT,
            prev_left: ZERO,
            prev_top: ZERO,
            from_group: PG_NONE,
            velocity: POINT,
            spin_velocity: POINT,
            not_rendered: false,
            age: 0,
            speed: ZERO,
            decay_frame: 0,
            cloud_frame: 0,
            cloud_left: 0,
            cloud_top: 0,
            angle: 0,
            sling_direction: PSD_NONE,
        }
    }

    /// `pellet_init()`
    fn init(
        &mut self,
        left: screen_x_t,
        top: screen_y_t,
        group: pellet_group_t,
        spawn_with_cloud: bool,
    ) {
        self.decay_frame = 0;
        self.cur_left.v = TO_SP(left);
        self.cur_top.v = TO_SP(top);
        self.cloud_left = left;
        self.cloud_top = top;
        if spawn_with_cloud {
            self.cloud_frame = 1;
        } else {
            self.moving = true;
        }
        self.from_group = group;
    }

    /// Updates the velocity, depending on the [motion_type].
    fn motion_type_apply_for_cur(&mut self) {
        match self.motion_type {
            PM_REGULAR => {}
            PM_GRAVITY => {
                self.velocity.y.v = self.velocity.y.v.wrapping_add(self.speed.v);
            }
            PM_SLING_AIMED => {
                if self.sling_direction == PSD_NONE {
                    self.sling_direction = if (irand() & 1) == 0 {
                        PSD_CLOCKWISE
                    } else {
                        PSD_COUNTERCLOCKWISE
                    };
                }
                if self.sling_direction == PSD_CLOCKWISE {
                    vector2(
                        &mut self.velocity.x.v, &mut self.velocity.y.v,
                        self.speed.v, self.angle as u8,
                    );
                } else {
                    vector2(
                        &mut self.velocity.y.v, &mut self.velocity.x.v,
                        self.speed.v, self.angle as u8,
                    );
                }
                self.angle = self.angle.wrapping_add(PELLET_SLING_DELTA_ANGLE);
                if self.angle > 0x100 {
                    vector2_between(
                        self.cur_left.to_pixel(),
                        self.cur_top.to_pixel(),
                        player_center_x() - PELLET_W,
                        player_center_y(),
                        &mut self.velocity.x.v,
                        &mut self.velocity.y.v,
                        self.speed.v,
                    );
                    self.from_group = PG_1_AIMED;
                    self.angle = 0x00;
                }
            }
            PM_BOUNCE_FROM_TOP_THEN_GRAVITY => {
                // ZUN landmine: Compares screen-space coordinates to
                // subpixels. Pellets are also clipped at the left and right
                // edges before this code gets to run.
                if (self.cur_left.v <= PELLET_LEFT_MIN)
                    || (self.cur_left.to_pixel() >= TO_SP(PELLET_LEFT_MAX))
                    || (self.cur_top.v <= TO_SP(PELLET_BOUNCE_TOP_MIN))
                {
                    self.velocity.x.v = self.velocity.x.v.wrapping_neg();
                    self.velocity.y.set_f32(0.0);
                    self.motion_type = PM_GRAVITY;
                    // Nope, this doesn't help.
                    if self.cur_left.v <= TO_SP(PELLET_LEFT_MIN) {
                        self.cur_left.set_f32((PELLET_LEFT_MIN + 1) as f32);
                    }
                    if self.cur_left.v >= TO_SP(PELLET_LEFT_MAX) {
                        self.cur_left.set_f32((PELLET_LEFT_MAX - 1) as f32);
                    }
                    if self.cur_top.v <= TO_SP(PELLET_TOP_MIN) {
                        self.cur_top.set_f32((PELLET_TOP_MIN + 1) as f32);
                    }
                }
            }
            PM_FALL_STRAIGHT_FROM_TOP_THEN_REGULAR => {
                if self.cur_top.to_pixel() <= PELLET_BOUNCE_TOP_MIN {
                    self.velocity.x.set_f32(0.0);
                    self.velocity.y.v = self.speed.v;
                    self.motion_type = PM_REGULAR;
                    if self.cur_top.to_pixel() <= PLAYFIELD_TOP {
                        self.cur_top.set_f32((PLAYFIELD_TOP + 1) as f32);
                    }
                }
            }
            PM_SPIN => {
                self.cur_left.v = polar_x(
                    self.spin_center.x.v, PELLET_SPIN_CIRCLE_RADIUS, self.angle as i32,
                );
                self.cur_top.v = polar_y(
                    self.spin_center.y.v, PELLET_SPIN_CIRCLE_RADIUS, self.angle as i32,
                );
                self.spin_center.x.v =
                    self.spin_center.x.v.wrapping_add(self.spin_velocity.x.v);
                self.spin_center.y.v =
                    self.spin_center.y.v.wrapping_add(self.spin_velocity.y.v);
                self.velocity.set(0.0, 0.0);
                self.angle = self.angle.wrapping_add(PELLET_SPIN_DELTA_ANGLE);
            }
            PM_CHASE => {
                let mut velocity_to_player_x: subpixel_t = 0;
                let mut velocity_to_player_y: subpixel_t = 0;
                vector2_between(
                    self.cur_left.to_pixel(),
                    self.cur_top.to_pixel(),
                    player_center_x() - PELLET_W,
                    player_center_y(),
                    &mut velocity_to_player_x,
                    &mut velocity_to_player_y,
                    self.speed.v,
                );
                if self.cur_top.v < PELLET_CHASE_TOP_MAX {
                    let delta_x = chase(self.velocity.x.v, velocity_to_player_x);
                    let delta_y = chase(self.velocity.y.v, velocity_to_player_y);
                    self.velocity.x.v = self.velocity.x.v.wrapping_add(delta_x);
                    self.velocity.y.v = self.velocity.y.v.wrapping_add(delta_y);
                }
            }
        }
    }

    /// Processes any collision with player shots, the Orb, or a deflecting
    /// player. Returns true if the bullet remains visible.
    fn visible_after_hittests_for_cur(
        &mut self,
        pellet_left: screen_x_t,
        pellet_top: screen_y_t,
    ) -> bool {
        // Only done for the first 3 shots, to prevent the sloppy 16×8
        // unblitting from removing parts of them.
        for i in 0..3 {
            if unsafe { Shots.is_moving(i) } && overlaps_shot(pellet_left, pellet_top, i) {
                return false;
            } else if overlaps_shot(pellet_left + 8, pellet_top, i) {
                return false;
            }
        }
        if self.decay_frame != 0 {
            return true;
        }
        if overlaps_orb(pellet_left, pellet_top) || overlaps_orb(pellet_left + 8, pellet_top) {
            // Hey, let's also process a collision! Why not?!
            self.velocity.y.v >>= 1;
            self.velocity.x.v >>= 1;
            self.decay_frame = 1;
            unsafe {
                pellet_destroy_score_delta =
                    pellet_destroy_score_delta.wrapping_add(PELLET_DESTROY_SCORE);
            }
            return true;
        }
        let (deflecting, left) = unsafe { (player_deflecting, player_left) };
        if deflecting
            && overlap_xywh_xywh_lt_gt(
                pellet_left,
                pellet_top,
                PELLET_W,
                PELLET_H,
                left - PELLET_W,
                player_top - (PELLET_H * 2),
                PLAYER_W + (PELLET_W * 2),
                PLAYER_H + (PELLET_H * 2),
            )
        {
            let deflect_angle: u8 = if self.cur_left.to_pixel() <= (left + 12) {
                0x80
            } else {
                0x00
            };
            vector2(
                &mut self.velocity.x.v, &mut self.velocity.y.v, to_sp(8.0), deflect_angle,
            );
            if self.from_group == PG_NONE {
                self.motion_type = PM_REGULAR;
            }
            // Yes, deflected pellets aren't rendered on the frames they're
            // deflected on!
            return false;
        }
        true
    }

    fn hittest_player_for_cur(&mut self) -> bool {
        let (invincible, left, sliding) =
            unsafe { (player_invincible, player_left, player_sliding) };
        if invincible || self.decay_frame != 0 {
            return false;
        }
        if (self.cur_left.to_pixel() >= (left + 4))
            && (self.cur_left.to_pixel() <= (left + 20))
            && (self.cur_top.to_pixel() >= (player_top + (sliding as i16 * 8)))
            // Yup, <, not <= as in the overlap_point_le_ge() macro.
            && (self.cur_top.to_pixel() < (player_top + PLAYER_H - PELLET_H))
        {
            unsafe { player_is_hit = true };
            return true;
        }
        false
    }

    // Why, I don't even?!?
    fn sloppy_wide_unput(&self) {
        egc_copy_rect_1_to_0_16_word_w(
            self.prev_left.to_pixel(), self.prev_top.to_pixel(), PELLET_W, PELLET_H,
        );
    }

    fn sloppy_wide_unput_at_cur_pos(&self) {
        egc_copy_rect_1_to_0_16_word_w(
            self.cur_left.to_pixel(), self.cur_top.to_pixel(), PELLET_W, PELLET_H,
        );
    }
}

impl CPellets {
    pub const fn new() -> CPellets {
        CPellets {
            pellets: [Pellet::new(); PELLET_COUNT],
            alive_count_excluding_cloud_pellets_after_reset: 0,
            unknown_zero: [0; 10],
            unknown_seven: 0,
            interlace_field: false,
            spawn_with_cloud: false,
        }
    }

    /// Spawns a number of bullets according to the given [group], with their
    /// corresponding velocities, at (left, top).
    pub fn add_group(
        &mut self,
        left: screen_x_t,
        top: screen_y_t,
        group: pellet_group_t,
        speed_base: subpixel_t,
    ) {
        let mut speed = speed_base;
        let mut group_i: i16 = 0;
        let mut vel_x = Subpixel::new(0);
        let mut vel_y = Subpixel::new(0);

        // Should be >=, but yeah, it's just an inconsequential oversight.
        if self.alive_count_excluding_cloud_pellets_after_reset > PELLET_COUNT as i16 {
            return;
        }
        if (left >= PLAYFIELD_RIGHT)
            || (top < (PLAYFIELD_TOP - PELLET_H))
            || (left < (PLAYFIELD_LEFT - PELLET_W))
            || (top > PLAYFIELD_BOTTOM)
        {
            return;
        }
        speed_set(&mut speed);

        for i in 0..PELLET_COUNT {
            let p = &mut self.pellets[i];
            if p.moving || p.cloud_frame != 0 {
                continue;
            }
            p.init(left, top, group, self.spawn_with_cloud);
            p.prev_left.v = -1;
            p.age = 0;
            self.alive_count_excluding_cloud_pellets_after_reset += 1;
            let group_done = group_velocity_set(
                &mut vel_x, &mut vel_y, group, speed, &mut group_i, left, top,
            );
            p.velocity.x.v = vel_x.v;
            p.velocity.y.v = vel_y.v;
            if group_done {
                return;
            }
        }
    }

    /// Spawns a single new pellet with a customizable [motion_type].
    /// [speed_for_motion_fixed] is never tuned. The spin center is only used
    /// with PM_SPIN. (Original defaults: PM_REGULAR, 0, 0, 0.)
    #[allow(clippy::too_many_arguments)]
    pub fn add_single(
        &mut self,
        left: screen_x_t,
        top: screen_y_t,
        angle: u8,
        speed_base: subpixel_t,
        motion_type: pellet_motion_t,
        speed_for_motion_fixed: subpixel_t,
        spin_center_x: screen_x_t,
        spin_center_y: screen_y_t,
    ) {
        let mut speed_base = speed_base;
        let mut vel_x: subpixel_t = 0;
        let mut vel_y: subpixel_t = 0;

        // Should be >=, but yeah, it's just an inconsequential oversight.
        if self.alive_count_excluding_cloud_pellets_after_reset > PELLET_COUNT as i16 {
            return;
        }
        speed_set(&mut speed_base);

        for i in 0..PELLET_COUNT {
            let p = &mut self.pellets[i];
            if p.moving || p.cloud_frame != 0 {
                continue;
            }
            p.init(left, top, PG_NONE, self.spawn_with_cloud);
            p.motion_type = motion_type;
            p.prev_left.v = -1;
            p.age = 0;
            self.alive_count_excluding_cloud_pellets_after_reset += 1;
            p.spin_center.x.v = TO_SP(spin_center_x);
            p.spin_center.y.v = TO_SP(spin_center_y);
            if motion_type == PM_SPIN {
                vector2(&mut vel_x, &mut vel_y, speed_for_motion_fixed, angle);
                p.spin_velocity.x.v = vel_x;
                p.spin_velocity.y.v = vel_y;
                p.angle = iatan2(
                    p.cur_top.v.wrapping_sub(p.spin_center.y.v),
                    p.cur_left.v.wrapping_sub(p.spin_center.x.v),
                );
            }
            vector2(&mut vel_x, &mut vel_y, speed_base, angle);
            p.speed.v = speed_for_motion_fixed;
            p.velocity.x.v = vel_x;
            p.velocity.y.v = vel_y;
            return;
        }
    }

    fn decay_tick_for_cur(&mut self, i: usize) {
        let p = &mut self.pellets[i];
        p.decay_frame += 1;
        if p.decay_frame > (PELLET_DECAY_FRAMES + 1) {
            p.decay_frame = 0;
            p.moving = false;
            self.alive_count_excluding_cloud_pellets_after_reset -= 1;
        }
    }

    /// Transitions all living pellets into their decay state, awarding score
    /// points for each one.
    pub fn decay(&mut self) {
        for p in self.pellets.iter_mut() {
            if !p.moving || p.decay_frame != 0 {
                continue;
            }
            p.velocity.y.v = (p.velocity.y.v as f32 / 1.5) as subpixel_t;
            p.velocity.x.v = (p.velocity.x.v as f32 / 1.5) as subpixel_t;
            p.decay_frame = 1;
            unsafe {
                pellet_destroy_score_delta =
                    pellet_destroy_score_delta.wrapping_add(PELLET_DESTROY_SCORE);
            }
        }
    }

    /// Also calls Shots.unput_update_render()!
    pub fn unput_update_render(&mut self) {
        self.interlace_field = !self.interlace_field;

        self.clouds_unput_update_render();

        let interlace = unsafe { pellet_interlace };
        let field = self.interlace_field as usize;

        for i in 0..PELLET_COUNT {
            let p = &mut self.pellets[i];
            if !p.moving {
                continue;
            }
            if !interlace || (field == (i % 2)) {
                if !p.not_rendered && (p.prev_left.v != -1) {
                    p.sloppy_wide_unput();
                }
            }
            if p.from_group == PG_NONE && p.motion_type != PM_REGULAR {
                p.motion_type_apply_for_cur();
            }
            if p.velocity.y.v > PELLET_VELOCITY_MAX {
                p.velocity.y.v = PELLET_VELOCITY_MAX;
            }
            if p.velocity.x.v > PELLET_VELOCITY_MAX {
                p.velocity.x.v = PELLET_VELOCITY_MAX;
            }
            p.cur_top.v = p.cur_top.v.wrapping_add(p.velocity.y.v);
            p.cur_left.v = p.cur_left.v.wrapping_add(p.velocity.x.v);

            // Shot<->Pellet hit testing
            if p.decay_frame == 0 {
                if unsafe { Shots.hittest_pellet(p.cur_left.to_pixel(), p.cur_top.to_pixel()) } {
                    p.decay_frame = 0;
                    p.moving = false;
                    self.alive_count_excluding_cloud_pellets_after_reset -= 1;
                    p.sloppy_wide_unput();
                }
            }
            // Clipping
            if p.cur_top.v >= TO_SP(PELLET_TOP_MAX)
                || p.cur_top.v < TO_SP(PELLET_TOP_MIN)
                || p.cur_left.v >= TO_SP(PELLET_LEFT_MAX)
                || p.cur_left.v <= TO_SP(PELLET_LEFT_MIN)
            {
                p.moving = false;
                self.alive_count_excluding_cloud_pellets_after_reset -= 1;
                p.decay_frame = 0;
                p.sloppy_wide_unput();
            }
        }

        unsafe { Shots.unput_update_render() };

        for i in 0..PELLET_COUNT {
            let p = &mut self.pellets[i];
            if !p.moving {
                continue;
            }
            if !interlace || (field == (i % 2)) {
                let (left, top) = (p.cur_left.to_pixel(), p.cur_top.to_pixel());
                if p.visible_after_hittests_for_cur(left, top) {
                    p.not_rendered = false;
                    // A deflection only changes the velocity, so [left] and
                    // [top] are still current.
                    if p.decay_frame == 0 {
                        pellet_render(left, top, 0);
                    } else if p.decay_frame <= decay_frames_for_cel(1) {
                        pellet_render(left, top, 1);
                    } else if p.decay_frame < decay_frames_for_cel(2) {
                        pellet_render(left, top, 2);
                    }
                } else {
                    p.not_rendered = true;
                }
                p.prev_left.v = p.cur_left.v;
                p.prev_top.v = p.cur_top.v;
            }
            p.age = p.age.wrapping_add(1);
            if p.decay_frame != 0 {
                self.decay_tick_for_cur(i);
            } else if p.hittest_player_for_cur() {
                if !p.not_rendered {
                    p.sloppy_wide_unput();
                }
                p.moving = false;
                self.alive_count_excluding_cloud_pellets_after_reset -= 1;
                p.decay_frame = 0;
            }
        }
    }

    pub fn unput_and_reset_nonclouds(&mut self) {
        for p in self.pellets.iter_mut() {
            // ZUN quirk: This condition skips the reset for active delay
            // clouds, which then turn into pellets that aren't reflected in
            // the alive count. Sariel's second form can start with pellets
            // out of seemingly nowhere because of this.
            if !p.moving {
                continue;
            }
            if !p.not_rendered {
                p.sloppy_wide_unput_at_cur_pos();
            }
            p.decay_frame = 0;
            p.moving = false;
            p.cloud_frame = 0;
        }
        self.alive_count_excluding_cloud_pellets_after_reset = 0;
    }

    pub fn reset_nonclouds(&mut self) {
        for p in self.pellets.iter_mut() {
            // ZUN quirk: Same as in unput_and_reset_nonclouds().
            if !p.moving {
                continue;
            }
            p.moving = false;
            p.decay_frame = 0;
            p.cloud_frame = 0;
        }
        self.alive_count_excluding_cloud_pellets_after_reset = 0;
    }

    fn clouds_unput_update_render(&mut self) {
        for p in self.pellets.iter_mut() {
            if p.cloud_frame == 0 {
                continue;
            }
            p.cloud_frame += 1;
            if p.cloud_frame == 2 {
                pellet_cloud_put_8(p.cloud_left, p.cloud_top, V_WHITE, 0);
            } else if p.cloud_frame == 5 {
                pellet_cloud_unput_8(p.cloud_left, p.cloud_top, 0);
            } else if p.cloud_frame == 6 {
                pellet_cloud_put_8(p.cloud_left, p.cloud_top, V_WHITE, 1);
            } else if p.cloud_frame == 9 {
                pellet_cloud_unput_8(p.cloud_left, p.cloud_top, 1);
                p.cloud_frame = 0;
                p.moving = true;
            }
        }
    }
}

/// Helper function for rain pellets.
pub fn pellets_add_single_rain(left: screen_x_t, top: screen_y_t, angle: u8, speed_base: f32) {
    unsafe {
        Pellets.add_single(
            left, top, angle, to_sp(speed_base), PM_GRAVITY, to_sp(0.0625), 0, 0,
        );
    }
}
