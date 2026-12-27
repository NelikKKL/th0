//! Port of th01/main/select_r.cpp: per-rank pattern parameters.
//!
//! The original writes to a reference parameter; these return the value.
//! (b05.rs still has its own copies.)

use crate::th01::math::subpixel::*;
use crate::th01::rank::*;
use crate::th01::resident::rank;

/// Returns the parameter for the current [rank].
pub fn select_for_rank<T>(for_easy: T, for_normal: T, for_hard: T, for_lunatic: T) -> T {
    match unsafe { rank } as rank_t {
        RANK_EASY => for_easy,
        RANK_NORMAL => for_normal,
        RANK_HARD => for_hard,
        RANK_LUNATIC => for_lunatic,
        _ => for_normal,
    }
}

pub fn select_subpixel_for_rank(easy: f32, normal: f32, hard: f32, lunatic: f32) -> subpixel_t {
    select_for_rank(to_sp(easy), to_sp(normal), to_sp(hard), to_sp(lunatic))
}

/// Returns a `speed_multiplied_by_8` value for CShootoutLaser::spawn().
pub fn select_laser_speed_for_rank(easy: f32, normal: f32, hard: f32, lunatic: f32) -> subpixel_t {
    select_subpixel_for_rank(easy / 2.0, normal / 2.0, hard / 2.0, lunatic / 2.0)
}
