//! Port of th01/main/player/gameover.hpp + gameover.cpp

use super::player::*;
use crate::pc98::*;
use crate::th01::formats::ptn::ptn_sloppy_unput_16;
use crate::th01::formats::ptn_main::ptn_put_8;
use crate::th01::hardware::frmdelay::frame_delay;
use crate::th01::hardware::graph::graph_copy_accessed_page_to_other;
use crate::th01::hardware::scrollup::z_vsync_wait_and_scrollup;
use crate::th01::main::playfld::*;
use crate::th01::main::stage::item::items_reset;
use crate::th01::main_01::{bombs_extra_per_life_lost, rem_bombs};
use crate::th01::resident::resident;
use crate::th01::sprites::main_ptn::PTN_MISS_EFFECT;

pub fn player_gameover_animate() {
    const EFFECT_COUNT: usize = 5; // ordered clockwise from left to right
    const EFFECT_SPEED: pixel_t = 8;
    // `EFFECT_SPEED / isqrt(2)`, where the integer square root of 2 is 1
    const DIAGONAL_SPEED: pixel_t = EFFECT_SPEED / 1;

    items_reset();
    player_miss_put(); // ZUN bug: Missing an unblitting call.

    // ZUN quirk: Not centered, even though the effects are clearly meant to
    // expand from the center?
    let mut left = [unsafe { player_left }; EFFECT_COUNT];
    let mut top = [player_top; EFFECT_COUNT];
    let mut clipped = [false; EFFECT_COUNT];

    // 0 → 1, to make sure we don't unblit the miss sprite.
    graph_copy_accessed_page_to_other();

    for frame in 0..16i16 {
        z_vsync_wait_and_scrollup(RES_Y - ((frame % 2) * 8));

        // ZUN bug: Indexing [clipped] with [frame] rather than [i]. From frame
        // 5 on, the original reads nonzero coordinates from the stack.
        if (frame as usize) < EFFECT_COUNT && !clipped[frame as usize] {
            for i in 0..EFFECT_COUNT {
                ptn_sloppy_unput_16(left[i], player_top);
            }
        }

        // ZUN quirk: Diagonals move at the full speed on both axes.
        left[0] -= EFFECT_SPEED;
        left[1] -= DIAGONAL_SPEED;
        left[3] += DIAGONAL_SPEED;
        left[4] += EFFECT_SPEED;

        top[1] -= DIAGONAL_SPEED;
        top[3] -= DIAGONAL_SPEED;
        top[2] -= EFFECT_SPEED;

        for i in 0..EFFECT_COUNT {
            if left[i] >= (PLAYFIELD_RIGHT - 32) || left[i] < PLAYFIELD_LEFT {
                clipped[i] = true;
            }
            if !clipped[i] {
                ptn_put_8(left[i], top[i], PTN_MISS_EFFECT + (frame % 2));
            }
        }
        frame_delay((frame / 6) as u16);
    }

    z_vsync_wait_and_scrollup(0);

    // ZUN bug: Both should have been set to [credit_bombs] from REIIDEN.CFG.
    unsafe {
        rem_bombs = bombs_extra_per_life_lost;
        resident.rem_bombs = 1;
    }
}
