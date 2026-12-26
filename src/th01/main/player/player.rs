//! Port of th01/main/player/player.hpp. The globals are defined in
//! main_01.cpp in the original.
//!
//! TODO(port): player.cpp (movement, special moves, rendering, miss animation).

use super::super::playfld::*;
use crate::pc98::*;

pub const PLAYER_W: pixel_t = 32;
pub const PLAYER_H: pixel_t = 32;

pub const PLAYER_LEFT_MIN: screen_x_t = PLAYFIELD_LEFT;
pub const PLAYER_LEFT_MAX: screen_x_t = PLAYFIELD_RIGHT - PLAYER_W;
pub const PLAYER_LEFT_START: screen_x_t = PLAYFIELD_CENTER_X - (PLAYER_W / 2);

pub const PLAYER_MISS_INVINCIBILITY_FRAMES: i16 = 150;

pub const player_top: screen_y_t = PLAYFIELD_BOTTOM - PLAYER_H;
pub static mut player_left: screen_x_t = 0;
pub static mut player_deflecting: bool = false;
pub static mut player_sliding: bool = false;
pub static mut player_invincible: bool = false;
pub static mut player_invincibility_time: i16 = 0;

pub fn player_center_x() -> screen_x_t {
    unsafe { player_left + (PLAYER_W / 2) }
}

pub fn player_center_y() -> screen_y_t {
    player_top + (PLAYER_H / 2)
}

pub fn player_right() -> screen_x_t {
    unsafe { player_left + PLAYER_W }
}

pub fn player_bottom() -> screen_y_t {
    player_top + PLAYER_H
}
