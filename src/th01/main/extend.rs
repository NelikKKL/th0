//! Port of th01/main/extend.hpp + extend.cpp

use crate::th01::common::LIVES_MAX;
use crate::th01::main::bullet::pellet_s::pellet_speed_raise;
use crate::th01::main::hud::hud::hud_lives_put;
use crate::th01::resident::{rem_lives, resident, score};
use crate::th01::score::score_t;
use crate::th01::snd::mdrv2::mdrv2_se_play;

pub const SCORE_PER_EXTEND: score_t = 400000;

pub static mut extend_next: i16 = 1;

pub fn score_extend_update_and_render() {
    unsafe {
        if score >= (extend_next as score_t).wrapping_mul(SCORE_PER_EXTEND) as u32 {
            if rem_lives < LIVES_MAX {
                rem_lives += 1;
                resident.rem_lives = rem_lives as i8;
                hud_lives_put(rem_lives - 1);
                mdrv2_se_play(15);
                pellet_speed_raise(1);
            }
            extend_next += 1;
        }
    }
}
