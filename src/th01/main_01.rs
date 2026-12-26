//! Port of th01/main_01.cpp: REIIDEN.EXE.
//!
//! TODO(port): Only the globals, input_sense() and stage_entrance() are ported.
//! `main()` is a temporary stage loop without bosses, HUD, items, scoring
//! screens or Game Over.

use crate::libs::master_lib::key::{key_sense, key_start};
use crate::libs::master_lib::random::{irand, irand_init};
use crate::pc98::*;
use crate::th01::common::STAGES_PER_SCENE;
use crate::th01::main::stage::card::{card_flip_cycle, CARD_FLIP_CYCLE_INITIAL_MAX};
use crate::th01::main::stage::palette::stage_palette_set;
use crate::th01::main::stage::stageobj::*;
use crate::th01::main::stage::stages::*;
use crate::th01::score::score_t;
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
use crate::th01::main::player::shot::Shots;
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
pub static mut cardcombo_max: i16 = 0;
pub static mut score: score_t = 0;
pub static mut stage_num: i8 = 0;
pub static mut first_stage_in_scene: bool = true;
pub static mut test_damage: bool = false;
pub static mut stage_cleared: bool = false;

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

pub fn stage_entrance(stage_id: i16, bg_fn: &str, clear_vram_page_0: bool) {
    unsafe {
        if first_stage_in_scene {
            // TODO(port): text_fill_black(), text_color_reset()
            if bg_fn != "empty.grf" {
                grp_put_palette_show(bg_fn);
            }
            stage_palette_set(&z_Palettes);

            // Copy the raw background image to page 1, so that
            // stageobjs_init_and_render() can snap the correct backgrounds.
            graph_copy_accessed_page_to_other();
        } else {
            graph_accesspage_func(1);
            graph_copy_accessed_page_to_other();
            graph_accesspage_func(0);

            // Keep the player on screen during stage_num_animate()
            player_put_default();
        }

        stageobjs_init_and_render(stage_id); // rendered to page 0

        if first_stage_in_scene {
            graph_copy_accessed_page_to_other(); // 0 → 1, with new objects
        } else {
            stageobjs_copy_0_to_1(stage_id);
            graph_accesspage_func(0);
            graph_accesspage_func(1);
            graph_accesspage_func(0);
            player_put_default();
            // TODO(port): items_bomb_render(), items_point_render()
        }
        if clear_vram_page_0 {
            z_graph_clear();
        }
    }
}

/// The start of the life loop.
fn sandbox_life_start() {
    player_reset();
    player_put_default();
    orb_put_default();
    unsafe { bomb_doubletap_frame = BOMB_DOUBLETAP_WINDOW * 3 };
    obstacles_update_and_render(true);
    input_reset_sense();
}

/// The part of the original stage loop before the life loop.
fn sandbox_stage_start(stage_id: i16) {
    unsafe {
        Pellets.unput_and_reset_nonclouds();
        Shots.unput_and_reset();
        player_invincible = false;
        player_invincibility_time = 0;
        stage_num = (stage_id + 1) as i8;

        let grp_fn = default_grp_fn;
        let grp_fn = core::str::from_utf8(&grp_fn).unwrap_or("ST0.GRP");
        stage_entrance(stage_id % STAGES_PER_SCENE, grp_fn, false);

        cardcombo_max = 0;
        orb_in_portal = false;
        bomb_frame = 0;
        Pellets.unknown_seven = 7;
        orb_cur_left = ORB_LEFT_START;
        orb_cur_top = ORB_TOP_START;
        if stage_resets_game_state(stage_id) {
            player_left = PLAYER_LEFT_START;
        }
        orb_force = ORB_FORCE_START;
        orb_force_frame = 0;
        orb_velocity_x = ORB_VELOCITY_X_START;
        orb_prev_left = ORB_LEFT_START;
        orb_prev_top = ORB_TOP_START;
        player_deflecting = false;
        bomb_damaging = false;
        cardcombo_cur = 0;
    }
    sandbox_life_start();
    unsafe { first_stage_in_scene = false };
}

/// Scene for the given stage on the Makai route.
fn sandbox_scene(stage_id: i16) -> u8 {
    [0, 1, 3, 5][(stage_id / STAGES_PER_SCENE) as usize]
}

/// TEMPORARY: Plays the non-boss stages of the Makai route instead of the
/// original `main()`. Arrows move, Z shoots, X strikes or slides, Esc returns
/// to the menu.
pub fn main() {
    let mut stage_id: i16 = 0;

    unsafe {
        if resident_load() {
            rank = resident.rank;
            irand_init(resident.rand);
        }
        game_init();
        key_start();
        arc_key = ARC_KEY;
        arc_load(ARC_FN);
        scene_init_and_load(sandbox_scene(stage_id));

        player_48x48.load("miko_ac.bos");
        player_48x32.load("miko_ac2.bos");
        ptn_load(PTN_SLOT_STG, PTN_STG_CARDFLIP_FN);
        ptn_load(PTN_SLOT_MIKO, "miko.ptn");
        ptn_new(PTN_SLOT_BG_HUD, (PTN_BG_last - PTN_BG_first) + 1);

        z_graph_init();
        graph_accesspage_func(0);
        z_graph_clear();
        card_flip_cycle = (irand() % CARD_FLIP_CYCLE_INITIAL_MAX as i16) as u8;
        first_stage_in_scene = true;
        player_left = PLAYER_LEFT_START;
        sandbox_stage_start(stage_id);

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
            orb_force_frame = orb_force_frame.wrapping_add(1);
            bomb_frame = bomb_frame.wrapping_add(1);
            bomb_doubletap_frame = bomb_doubletap_frame.saturating_add(1);

            orb_and_pellets_and_stage_unput_update_render__vsync_wait(stage_id);
            pellet_destroy_score_delta = 0;

            if paused {
                game_switch_binary();
                execl("op");
            }
            if stage_cleared {
                stage_cleared = false;
                player_is_hit = false;
                z_vsync_wait_and_scrollup(0);
                let scene_prev = sandbox_scene(stage_id);
                stage_id += 1;
                if stage_is_boss(stage_id) {
                    stage_id += 1;
                }
                stage_id %= 4 * STAGES_PER_SCENE;
                if resident.pellet_speed < 0 {
                    resident.pellet_speed = 0;
                }
                orb_in_portal = false;
                graph_accesspage_func(1);
                stageobj_bgs_put_all();
                graph_accesspage_func(0);
                stageobj_bgs_free();
                cards.free();
                obstacles.free();
                if sandbox_scene(stage_id) != scene_prev {
                    scene_init_and_load(sandbox_scene(stage_id));
                    first_stage_in_scene = true;
                }
                sandbox_stage_start(stage_id);
            } else if player_is_hit {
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
