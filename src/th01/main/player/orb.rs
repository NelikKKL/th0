//! Port of th01/main/player/orb.hpp + orb.cpp: the Yin-Yang Orb's physics.
//! The globals are defined in main_01.cpp in the original.
//!
//! `orb_player_hittest()` is in player.rs, as in the original.
//!
//! TODO(port): stage cards and obstacles are stubs at the end of this file.

use super::super::bullet::pellet::Pellets;
use super::super::playfld::*;
use super::player::orb_player_hittest;
use crate::th01::common::{BOSS_STAGE, STAGES_PER_SCENE};
use crate::th01::formats::ptn_main::{ptn_put_8, ptn_unput_8};
use crate::th01::hardware::frmdelay::frame_delay;
use crate::th01::hardware::input_mf::player_is_hit;
use crate::th01::main_01::cardcombo_cur;
use crate::th01::sprites::main_ptn::{ORB_CELS, PTN_ORB};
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

// Repel frictions for orb_player_hittest()
pub const OR_NONE: i16 = 0; // No repulsion, kills player on collision
// Wouldn't it be cool if those *exactly* matched the orb_velocity_x_t order?
pub const OR_3_X_UNCHANGED: i16 = 100;
pub const OR_3_X_4_LEFT: i16 = 101;
pub const OR_3_X_4_RIGHT: i16 = 102;
pub const OR_3_X_8_RIGHT: i16 = 103;
pub const OR_3_X_8_LEFT: i16 = 104;

pub static mut orb_frames_outside_portal: i16 = 0; // unused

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

/// Blits the default Orb sprite to its current position.
pub fn orb_put_default() {
    let (left, top) = unsafe { (orb_cur_left, orb_cur_top) };
    ptn_put_8(left, top, PTN_ORB);
}

fn orb_anim_cel() -> i16 {
    PTN_ORB + (unsafe { orb_rotation_frame } / ORB_FRAMES_PER_CEL)
}

/// Unblits, updates, and renders the Orb, handling collisions with the top and
/// bottom of the playfield. Also does the per-frame VSync wait, followed by the
/// pellets and (on non-boss stages) the stage objects.
pub fn orb_and_pellets_and_stage_unput_update_render__vsync_wait(stage_id: i16) {
    let stage_is_boss = (stage_id % STAGES_PER_SCENE) == BOSS_STAGE;

    unsafe {
        if !orb_in_portal {
            orb_move_x(orb_velocity_x);
            orb_cur_top += orb_velocity_y_update();
            orb_frames_outside_portal = orb_frames_outside_portal.wrapping_add(1);

            if orb_velocity_x == OVX_4_LEFT || orb_velocity_x == OVX_8_LEFT {
                orb_rotation_frame += 1;
            }
            if orb_velocity_x == OVX_4_RIGHT || orb_velocity_x == OVX_8_RIGHT {
                orb_rotation_frame -= 1;
            }

            // ZUN quirk: The fourth cel is only visible for a single frame?
            if orb_rotation_frame >= ((ORB_CELS * ORB_FRAMES_PER_CEL) - 2) {
                orb_rotation_frame = 0;
            }
            if orb_rotation_frame < 0 {
                orb_rotation_frame = (ORB_CELS - 1) * ORB_FRAMES_PER_CEL;
            }

            if orb_cur_top > ORB_TOP_MAX {
                orb_force_new(COEFFICIENT_OF_RESTITUTION, OF_BOUNCE_FROM_SURFACE);
                orb_cur_top = ORB_TOP_MAX;
                cardcombo_cur = 0;
            }
            if orb_cur_top < ORB_TOP_MIN {
                orb_force_new(0.0, OF_BOUNCE_FROM_TOP);
                orb_cur_top = ORB_TOP_MIN;
            }
        }

        frame_delay(1);
        Pellets.unput_update_render();

        if !stage_is_boss {
            cards_hittest(stage_id);
            obstacles_update_and_render(false);
        }

        if !orb_in_portal {
            orb_player_hittest(OR_NONE);
        }

        if !orb_in_portal {
            // ZUN landmine: Shouldn't you unblit *before* updating the
            // rotation frame?
            ptn_unput_8(orb_prev_left, orb_prev_top, orb_anim_cel());
        }

        if !stage_is_boss {
            cards_update_and_render();
        }

        if !orb_in_portal && !player_is_hit {
            ptn_put_8(orb_cur_left, orb_cur_top, orb_anim_cel());
        }

        orb_prev_left = orb_cur_left;
        orb_prev_top = orb_cur_top;
    }
}

// Not ported yet
// --------------

/// card.cpp
fn cards_hittest(stage_id: i16) {
    crate::todo_stub!("cards_hittest (card.cpp)");
}

/// card.cpp
fn cards_update_and_render() {
    crate::todo_stub!("cards_update_and_render (card.cpp)");
}

/// stageobj.cpp
fn obstacles_update_and_render(reset: bool) {
    crate::todo_stub!("obstacles_update_and_render (stageobj.cpp)");
}
