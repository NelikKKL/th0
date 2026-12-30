//! Port of th01/fuuin_01.cpp: entry point of FUUIN.EXE.
//!
//! The "resident structure fields" that the original defines here are the
//! static copies in resident.rs. The ending preview feature (`argv[1]`
//! starting with 't') is not available, since no arguments are passed.

use crate::host;
use crate::libs::master_lib::random::irand_init;
use crate::th01::common::SCENE_COUNT;
use crate::th01::core::initexit::{execl, game_init, game_switch_binary};
use crate::th01::end::end::end_and_verdict_and_regist_animate;
use crate::th01::hiscore::regist::regist_in_fuuin;
use crate::th01::resident::{
    continues_per_scene, continues_total, credit_lives_extra, end_flag, rank, resident,
    resident_load, score, score_highest, ES_NONE,
};
use crate::th01::shiftjis::fns::BINARY_OP;
use crate::th01::snd::mdrv2::{mdrv2_enable_if_board_installed, mdrv2_resident};

pub fn end_init() -> bool {
    if !resident_load() {
        host::log("ERROR : cfg_id is not alloc!!");
        return false;
    }
    unsafe {
        if resident.end_flag == ES_NONE {
            host::log("ERROR : end_flag is not ture !!");
            return false;
        }
        score = resident.score as u32;
        continues_total = 0;
        end_flag = resident.end_flag;
        rank = resident.rank;
        score_highest = resident.score_highest;

        for i in 0..SCENE_COUNT as usize {
            continues_per_scene[i] = resident.continues_per_scene[i] as i32;
            resident.continues_per_scene[i] = 0;
            continues_total += continues_per_scene[i];
        }

        irand_init(resident.rand);
        credit_lives_extra = resident.credit_lives_extra;
        resident.score = 0;
        resident.continues_total = 0;
        resident.score_highest = 0;
    }
    true
}

pub fn end_resident_clear() -> bool {
    unsafe {
        resident.score = 0;
        resident.continues_total = 0;
        resident.end_flag = ES_NONE;
        resident.score_highest = 0;
        for i in 0..SCENE_COUNT as usize {
            resident.continues_per_scene[i] = 0;
        }
        resident.stage_id = 0;
    }
    true
}

pub fn main() {
    if !mdrv2_resident() {
        return;
    }
    if !end_init() {
        return;
    }

    // ZUN bug: Should be done conditionally based on resident_t::bgm_mode.
    // This is why you still get music during this binary despite disabling BGM
    // in the options.
    mdrv2_enable_if_board_installed();

    game_init();
    unsafe { regist_in_fuuin = true };
    end_and_verdict_and_regist_animate();
    game_switch_binary();
    execl(BINARY_OP);
}
