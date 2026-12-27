//! Port of th01/main/player/bomb_d_f.cpp

use crate::th01::main_01::bomb_damaging;
use crate::th01::resident::rem_lives;

/// ZUN quirk: Bombs only damage bosses on the last life.
pub fn bomb_deals_damage(frame: u32) -> bool {
    unsafe { rem_lives == 0 && bomb_damaging && (frame % 50) == 0 }
}
