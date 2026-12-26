//! Port of th01/main_01.cpp: REIIDEN.EXE.
//!
//! TODO(port): Only the globals and input_sense() are ported. `main()` is a
//! temporary sandbox with the player, the Orb and a pellet spawner, not the
//! original stage loop.

use crate::libs::master_lib::key::{key_sense, key_start};
use crate::libs::master_lib::random::irand_init;
use crate::pc98::*;
use crate::platform::x86real::pc98::keyboard::*;
use crate::th01::core::initexit::{execl, game_init, game_switch_binary};
use crate::th01::formats::grp::grp_put_palette_show;
use crate::th01::formats::pf::{arc_key, arc_load};
use crate::th01::formats::ptn::{ptn_load, ptn_new};
use crate::th01::hardware::graph::*;
use crate::th01::hardware::input::*;
use crate::th01::hardware::input_mf::*;
use crate::th01::hardware::scrollup::z_vsync_wait_and_scrollup;
use crate::th01::main::bullet::pellet::*;
use crate::th01::main::player::anim::{player_48x32, player_48x48};
use crate::th01::main::player::orb::*;
use crate::th01::main::player::player::*;
use crate::th01::math::subpixel::to_sp;
use crate::th01::resident::{rank, resident, resident_load};
use crate::th01::shiftjis::fns::{ARC_FN, ARC_KEY, PTN_STG_CARDFLIP_FN};
use crate::th01::snd::mdrv2::mdrv2_se_play;
use crate::th01::sprites::main_ptn::*;

pub const BOMB_DOUBLETAP_WINDOW: i16 = 20;

pub static mut rem_bombs: i8 = 1;
pub static mut rem_lives: i16 = 4;
pub static mut bombs_extra_per_life_lost: i8 = 1;
pub static mut bomb_frame: u32 = 0;
pub static mut bomb_damaging: bool = false;
pub static mut bomb_doubletap_frame: i16 = 0;
pub static mut player_swing_deflection_frames: i8 = 0;
pub static mut cardcombo_cur: i16 = 0;

static mut input_prev: [u8; 16] = [0; 16];

/// `input_onchange()`
fn onchange(slot: usize, cur: i16, if_changed: impl FnOnce(bool)) {
    unsafe {
        if input_prev[slot] as i16 != cur {
            if_changed(cur != 0);
        }
        input_prev[slot] = cur as u8;
    }
}

/// `input_onchange_2()`
fn onchange_2(slots: (usize, usize), cur: (i16, i16), if_changed: impl FnOnce(bool)) {
    unsafe {
        if input_prev[slots.0] as i16 != cur.0 || input_prev[slots.1] as i16 != cur.1 {
            if_changed(cur.0 != 0 || cur.1 != 0);
        }
        input_prev[slots.0] = cur.0 as u8;
        input_prev[slots.1] = cur.1 as u8;
    }
}

fn bomb_doubletap_update(pressed: usize, other: usize) {
    unsafe {
        if bomb_doubletap_frame < BOMB_DOUBLETAP_WINDOW {
            input_prev[pressed] = input_prev[pressed].wrapping_add(1);
        } else {
            bomb_doubletap_frame = 0;
            input_prev[pressed] = 1;
            input_prev[other] = 0;
        }
    }
}

fn set_lr(flag: u8, pressed: bool) {
    unsafe {
        if pressed {
            input_lr |= flag;
        } else {
            input_lr &= !flag;
        }
    }
}

const BOMB_DOUBLETAP_SHOT: usize = 12;
const BOMB_DOUBLETAP_STRIKE: usize = 13;

fn sense(group: i16) -> i16 {
    key_sense(group) | key_sense(group)
}

pub fn input_sense(reset_repeat: bool) {
    unsafe {
        if reset_repeat {
            // Yup, no reset for 14 or 15.
            for slot in 0..14 {
                input_prev[slot] = 0;
            }
            input_bomb = false;
            return;
        }

        let group_1 = sense(7);
        let group_2 = sense(5);
        let group_3 = sense(8);
        let group_4 = sense(9);

        onchange_2((0, 8), (group_1 & K7_ARROW_UP, group_3 & K8_NUM_8), |p| unsafe {
            input_up = p
        });
        onchange_2((1, 9), (group_1 & K7_ARROW_DOWN, group_4 & K9_NUM_2), |p| unsafe {
            input_down = p
        });
        onchange_2((2, 10), (group_1 & K7_ARROW_LEFT, group_3 & K8_NUM_4), |p| {
            set_lr(INPUT_LEFT, p)
        });
        onchange_2((3, 11), (group_1 & K7_ARROW_RIGHT, group_4 & K9_NUM_6), |p| {
            set_lr(INPUT_RIGHT, p)
        });
        onchange(4, group_2 & K5_Z, |p| unsafe {
            input_shot = p;
            if p {
                bomb_doubletap_update(BOMB_DOUBLETAP_SHOT, BOMB_DOUBLETAP_STRIKE);
            }
        });
        onchange(5, group_2 & K5_X, |p| unsafe {
            input_strike = p;
            if p {
                bomb_doubletap_update(BOMB_DOUBLETAP_STRIKE, BOMB_DOUBLETAP_SHOT);
            }
        });

        // `input_pause_ok_sense()`
        let esc = sense(0);
        let ret = sense(3);
        onchange(6, esc & K0_ESC, |p| unsafe {
            if p {
                paused = !paused;
            }
        });
        onchange(7, ret & K3_RETURN, |p| unsafe {
            if p {
                if paused && input_shot {
                    player_is_hit = true;
                }
                input_ok = true;
            } else {
                input_ok = false;
            }
        });

        if (input_prev[BOMB_DOUBLETAP_STRIKE] >= 2 && input_prev[BOMB_DOUBLETAP_SHOT] >= 2)
            || (input_lr == INPUT_LEFT_RIGHT && input_shot)
        {
            input_bomb = true;
            input_prev[BOMB_DOUBLETAP_STRIKE] = 0;
            input_prev[BOMB_DOUBLETAP_SHOT] = 0;
        }
        // TODO(port): debug_mem() / debug_show_game() in test mode
    }
}

/// th01/hardware/input_rs.cpp
pub fn input_reset_sense() {
    unsafe {
        input_lr = INPUT_NONE;
        input_up = false;
        input_down = false;
        input_ok = false;
        paused = false;
        input_shot = false;
        input_strike = false;
        input_mem_enter = false;
        input_mem_leave = false;
    }
    input_sense(true);
}

/// The start of the life loop.
fn sandbox_life_start() {
    player_reset();
    player_put_default();
    orb_put_default();
    unsafe { bomb_doubletap_frame = BOMB_DOUBLETAP_WINDOW * 3 };
    input_reset_sense();
}

/// TEMPORARY: A sandbox instead of the original `main()`.
/// Arrows move, Z shoots, X strikes or slides, Esc returns to the menu.
pub fn main() {
    let mut frame: u32 = 0;

    unsafe {
        if resident_load() {
            rank = resident.rank;
            irand_init(resident.rand);
        }
        game_init();
        key_start();
        arc_key = ARC_KEY;
        arc_load(ARC_FN);

        player_48x48.load("miko_ac.bos");
        player_48x32.load("miko_ac2.bos");
        ptn_load(PTN_SLOT_STG, PTN_STG_CARDFLIP_FN);
        ptn_load(PTN_SLOT_MIKO, "miko.ptn");
        ptn_new(PTN_SLOT_BG_HUD, (PTN_BG_last - PTN_BG_first) + 1);

        z_graph_init();
        graph_accesspage_func(0);
        z_graph_clear();
        grp_put_palette_show("ST0.GRP");
        graph_copy_accessed_page_to_other();

        player_left = PLAYER_LEFT_START;
        orb_cur_left = ORB_LEFT_START;
        orb_cur_top = ORB_TOP_START;
        orb_prev_left = ORB_LEFT_START;
        orb_prev_top = ORB_TOP_START;
        orb_force = ORB_FORCE_START;
        orb_force_frame = 0;
        orb_velocity_x = ORB_VELOCITY_X_START;
        Pellets.spawn_with_cloud = true;
        sandbox_life_start();

        loop {
            input_sense(false);

            if player_invincibility_time > 1 {
                player_invincibility_time -= 1;
                player_invincible = true;
            } else if player_invincibility_time == 1 {
                player_invincible = false;
                player_invincibility_time = 0;
            }

            player_unput_update_render(true);
            frame = frame.wrapping_add(1);
            orb_force_frame = orb_force_frame.wrapping_add(1);
            bomb_frame = bomb_frame.wrapping_add(1);
            bomb_doubletap_frame = bomb_doubletap_frame.saturating_add(1);

            // Sandbox only: something to dodge
            if frame % 90 == 0 {
                Pellets.add_group(320, 100, PG_5_SPREAD_WIDE_AIMED, to_sp(3.0));
            }

            orb_and_pellets_and_stage_unput_update_render__vsync_wait(0);
            pellet_destroy_score_delta = 0;

            if paused {
                game_switch_binary();
                execl("op");
            }
            if player_is_hit {
                z_vsync_wait_and_scrollup(0);
                mdrv2_se_play(5);
                player_miss_animate_and_update();
                player_is_hit = false;
                player_invincibility_time = PLAYER_MISS_INVINCIBILITY_FRAMES;
                sandbox_life_start();
            }
        }
    }
}
