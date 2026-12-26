//! Port of th01/main/player/move.cpp

use super::player::*;
use crate::pc98::*;

// Global state that is defined here for some reason
pub static mut player_invincible_against_orb: bool = false;

pub fn player_move_and_clamp(delta: pixel_t) {
    unsafe {
        player_left += delta;
        if player_left < PLAYER_LEFT_MIN {
            player_left = PLAYER_LEFT_MIN;
        } else if player_left >= PLAYER_LEFT_MAX {
            player_left = PLAYER_LEFT_MAX;
        }
    }
}
