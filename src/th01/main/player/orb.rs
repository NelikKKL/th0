//! Port of th01/main/player/orb.hpp + orb.cpp: the Yin-Yang Orb's physics.
//! The globals are defined in main_01.cpp in the original.
//!
//! TODO(port): `orb_player_hittest()`, `orb_put_default()` and
//! `orb_and_pellets_and_stage_unput_update_render__vsync_wait()`, which need
//! the player, stage cards and obstacles.

use super::super::playfld::*;
use crate::libs::master_lib::random::irand;
use crate::pc98::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum orb_velocity_x_t {
    OVX_0 = 0,
    OVX_4_LEFT = 1,
    OVX_4_RIGHT = 2,
    OVX_8_LEFT = 3,
    OVX_8_RIGHT = 4,
}
pub use orb_velocity_x_t::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum orb_force_t {
    OF_BOUNCE_FROM_SURFACE = 0, // bottom of playfield, or bumper
    OF_BOUNCE_FROM_TOP = 1,     // ignores [immediate]
    OF_SHOT = 2,
    OF_IMMEDIATE = 3, // new force passed directly in [immediate]
}
pub use orb_force_t::*;

pub const ORB_W: pixel_t = 32;
pub const ORB_H: pixel_t = 32;

pub const ORB_LEFT_MIN: screen_x_t = PLAYFIELD_LEFT;
pub const ORB_LEFT_MAX: screen_x_t = PLAYFIELD_RIGHT - ORB_W;
pub const ORB_TOP_MIN: screen_y_t = PLAYFIELD_TOP;
pub const ORB_TOP_MAX: screen_y_t = PLAYFIELD_BOTTOM - ORB_H;

pub const ORB_LEFT_START: screen_x_t = ORB_LEFT_MAX - 8;
pub const ORB_TOP_START: screen_y_t = ORB_TOP_MAX - 88;
pub const ORB_VELOCITY_X_START: orb_velocity_x_t = OVX_4_LEFT;
pub const ORB_FORCE_START: f64 = -8.0;
pub const ORB_FORCE_REPEL: i16 = -13;
pub const ORB_FRAMES_PER_CEL: i16 = 3;

const COEFFICIENT_OF_RESTITUTION: f64 = 0.78;

pub static mut orb_cur_left: screen_x_t = 0;
pub static mut orb_cur_top: screen_y_t = 0;
pub static mut orb_prev_left: screen_x_t = ORB_LEFT_START;
pub static mut orb_prev_top: screen_y_t = ORB_TOP_START;
pub static mut orb_in_portal: bool = false;
pub static mut orb_rotation_frame: i16 = 0;

/// Initial value of the current force acting on the orb
pub static mut orb_force: f64 = 0.0;
/// Number of frames that [orb_force] has been acting on the orb
pub static mut orb_force_frame: i16 = 0;
pub static mut orb_velocity_x: orb_velocity_x_t = OVX_0;
pub static mut orb_velocity_y: f64 = 0.0;

fn gravity() -> f64 {
    unsafe { (orb_force_frame / 5) as f64 + orb_force }
}

/// Updates the Orb's Y velocity with the currently active force, and returns
/// the orb's velocity for this frame, in pixels to be added to [orb_cur_top].
pub fn orb_velocity_y_update() -> pixel_t {
    unsafe {
        orb_velocity_y = gravity();
        if orb_velocity_y > 16.0 {
            orb_velocity_y = 16.0;
        } else if orb_velocity_y < -16.0 {
            orb_velocity_y = -16.0;
        }
    }
    // ZUN bug: Returns the unclamped value.
    gravity() as pixel_t
}

fn random_velocity_change(val: i16, new_velocity: orb_velocity_x_t) {
    unsafe {
        if orb_force_frame < 17 && (irand() % 50) == val {
            orb_velocity_x = new_velocity;
        }
    }
}

/// Applies a new force of the given type onto the orb.
pub fn orb_force_new(immediate: f64, force: orb_force_t) {
    unsafe {
        match force {
            OF_BOUNCE_FROM_SURFACE => {
                orb_force = -orb_velocity_y * COEFFICIENT_OF_RESTITUTION;
                if orb_velocity_x == OVX_0 {
                    random_velocity_change(0, OVX_4_LEFT);
                    random_velocity_change(1, OVX_4_RIGHT);
                }
            }
            OF_BOUNCE_FROM_TOP => {
                orb_force = -orb_velocity_y - (orb_force_frame / 4) as f64;
            }
            OF_SHOT => orb_force = -10.0 + (orb_velocity_y / 2.0),
            OF_IMMEDIATE => orb_force = immediate,
        }
        orb_force_frame = 0;
    }
}

/// Directly inverts the Orb's X velocity.
pub fn orb_velocity_reflect_x() {
    unsafe {
        orb_velocity_x = match orb_velocity_x {
            OVX_4_LEFT => OVX_4_RIGHT,
            OVX_4_RIGHT => OVX_4_LEFT,
            OVX_8_LEFT => OVX_8_RIGHT,
            OVX_8_RIGHT => OVX_8_LEFT,
            OVX_0 => OVX_0,
        };
    }
}

/// Inverts the Orb's Y velocity by applying a new force in the opposite
/// direction.
pub fn orb_velocity_reflect_y() {
    let velocity_y = unsafe { orb_velocity_y };
    orb_force_new(-velocity_y, OF_IMMEDIATE);
}

/// Updates [orb_cur_left] depending on the passed [velocity_x], *as well as*
/// the global [orb_velocity_x] (!) to bounce the orb off the left or right
/// edge of the playfield, if necessary.
pub fn orb_move_x(velocity_x: orb_velocity_x_t) {
    unsafe {
        match velocity_x {
            OVX_4_LEFT => orb_cur_left -= 4,
            OVX_4_RIGHT => orb_cur_left += 4,
            OVX_8_LEFT => orb_cur_left -= 8,
            OVX_8_RIGHT => orb_cur_left += 8,
            OVX_0 => {}
        }
        if orb_cur_left <= ORB_LEFT_MIN {
            if orb_velocity_x == OVX_4_LEFT {
                orb_velocity_x = OVX_4_RIGHT;
            } else if orb_velocity_x == OVX_8_LEFT {
                orb_velocity_x = OVX_8_RIGHT;
            }
        }
        if orb_cur_left >= ORB_LEFT_MAX {
            if orb_velocity_x == OVX_4_RIGHT {
                orb_velocity_x = OVX_4_LEFT;
            } else if orb_velocity_x == OVX_8_RIGHT {
                orb_velocity_x = OVX_8_LEFT;
            }
        }
    }
}
