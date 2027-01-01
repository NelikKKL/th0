//! Port of th01/main_01.cpp: REIIDEN.EXE.
//!
//! TODO(port): Only the globals, input_sense(), stage_num_animate() and
//! stage_entrance() are ported. `main()` is a temporary stage loop without
//! bosses. All bosses except for Sariel are ported; her stage is still skipped.

use crate::libs::master_lib::key::{key_sense, key_start};
use crate::libs::master_lib::random::{irand, irand_init};
use crate::pc98::*;
use crate::th01::common::{BOSS_STAGE, STAGES_PER_SCENE};
use crate::th01::formats::ptn::ptn_free;
use crate::th01::main::boss::b05::{singyoku_free, singyoku_load, singyoku_main};
use crate::th01::main::boss::b10j::{mima_free, mima_load, mima_main};
use crate::th01::main::boss::b10m::{yuugenmagan_free, yuugenmagan_load, yuugenmagan_main};
use crate::th01::main::boss::b15j::{kikuri_free, kikuri_load, kikuri_main};
use crate::th01::main::boss::b15m::{elis_free, elis_load, elis_main};
use crate::th01::main::boss::b20j::{
    konngara_free, konngara_init, konngara_load_and_entrance, konngara_main,
};
use crate::th01::main::bullet::missile::Missiles;
use crate::th01::main::bullet::laser_s::{
    shootout_lasers_reset, shootout_lasers_update_hittest_and_render,
};
use crate::th01::main::bullet::pellet::pellet_interlace;
use crate::th01::main::boss::boss::boss_id_t;
use crate::th01::main::boss::boss::boss_id_t::*;
use crate::th01::main::stage::card::{card_flip_cycle, CARD_FLIP_CYCLE_INITIAL_MAX};
use crate::th01::main::stage::palette::stage_palette_set;
use crate::th01::main::stage::stageobj::*;
use crate::th01::main::stage::stages::*;
use crate::platform::x86real::pc98::keyboard::*;
use crate::th01::core::initexit::{execl, game_init, game_switch_binary};
use crate::th01::formats::grp::grp_put_palette_show;
use crate::th01::formats::pf::{arc_key, arc_load};
use crate::th01::formats::ptn::{ptn_load, ptn_new};
use crate::th01::hardware::graph::*;
use crate::th01::hardware::input::*;
use crate::th01::hardware::frmdelay::frame_delay;
use crate::th01::hardware::input_mf::*;
use crate::th01::hardware::text::{text_color_reset, text_fill_black};
use crate::th01::hardware::tram_x16::{TRAMCursor, TX_BLACK};
use crate::th01::hardware::ztext::z_text_clear_inlined;
use crate::th01::main::hud::menu::{continue_menu, pause_menu};
use crate::th01::main::player::bomb::bomb_kuji_load;
use crate::th01::main::player::gameover::player_gameover_animate;
use crate::th01::shiftjis::entrance::touhou_reiiden_animate;
use crate::th01::hardware::scrollup::z_vsync_wait_and_scrollup;
use crate::th01::main::bullet::pellet::*;
use crate::th01::main::bullet::pellet_s::{pellet_speed_raise, to_pellet_speed};
use crate::th01::main::extend::{extend_next, score_extend_update_and_render, SCORE_PER_EXTEND};
use crate::th01::hiscore::regist::regist_menu;
use crate::th01::main::bonus::{stagebonus_animate, totle_animate};
use crate::th01::main::hiscore::hiscore_load;
use crate::th01::score::score_t;
use crate::th01::shiftjis::scoredat::*;
use crate::th01::main::hud::hud::*;
use crate::th01::main::stage::item::*;
use crate::th01::main::stage::timer::timer_tick_and_put;
use crate::th01::main::player::anim::{player_48x32, player_48x48};
use crate::th01::main::player::orb::*;
use crate::th01::main::player::player::*;
use crate::th01::main::player::shot::Shots;
use crate::th01::resident::{
    continues_total, frame_rand, rank, resident, resident_load, route, ES_MAKAI, ROUTE_JIGOKU,
    ROUTE_MAKAI,
};
use crate::th01::shiftjis::fns::{
    ARC_FN, ARC_KEY, BINARY_END, PTN_STG_BOSS_FN, PTN_STG_CARDFLIP_FN,
};
use crate::th01::snd::mdrv2::mdrv2_se_play;
use crate::th01::sprites::main_ptn::*;

pub const BOMB_DOUBLETAP_WINDOW: i16 = 20;

// Defined with the other copies of resident fields
pub use crate::th01::resident::{rem_bombs, rem_lives, score};

pub static mut bombs_extra_per_life_lost: i8 = 1;
pub static mut bomb_frame: u32 = 0;
pub static mut bomb_damaging: bool = false;
pub static mut bomb_doubletap_frame: i16 = 0;
pub static mut player_swing_deflection_frames: i8 = 0;
pub static mut cardcombo_cur: i16 = 0;
pub static mut cardcombo_max: i16 = 0;
pub static mut timer_initialized: bool = false;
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

/// Flashes "STAGE" and the number in giant letters.
pub fn stage_num_animate(stage_num_: u16) {
    let digits = [b'0' + (stage_num_ / 10) as u8, b'0' + (stage_num_ % 10) as u8];
    let mut cursor = TRAMCursor::new();

    cursor.putkanji_for_5_rows(0x0020, TX_BLACK);
    for line in 0..16 {
        for ank in *b"STAGE" {
            cursor.ank_row_put_red(ank, line);
        }
    }
    cursor.putkanji_for_5_rows(0x0020, TX_BLACK); // putkanji_until_end()
    frame_delay(35);

    cursor.rewind_to_topleft();
    cursor.putkanji_for_5_rows(0x0020, TX_BLACK);
    for line in 0..16 {
        cursor.put_center_margin(TX_BLACK);
        for ank in digits {
            cursor.ank_row_put_red(ank, line);
        }
        cursor.put_center_margin(TX_BLACK);
    }
    cursor.putkanji_for_5_rows(0x0020, TX_BLACK); // putkanji_until_end()
    frame_delay(35);
    z_text_clear_inlined();
}

pub fn stage_entrance(stage_id: i16, bg_fn: &str, clear_vram_page_0: bool) {
    unsafe {
        if first_stage_in_scene {
            text_fill_black();
            text_color_reset();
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
            items_render();
        }
        if clear_vram_page_0 {
            z_graph_clear();
        }
        if stage_resets_game_state(stage_id) {
            touhou_reiiden_animate();
        }
        stage_num_animate(stage_num as u16);
    }
}

fn pellet_destroy_score_delta_commit() {
    unsafe {
        score = score.wrapping_add(pellet_destroy_score_delta as u32);
        hud_score_and_cardcombo_render();
        pellet_destroy_score_delta = 0;
    }
}

/// The start of the life loop.
fn sandbox_life_start() {
    player_reset();
    player_put_default();
    orb_put_default();
    hud_score_and_cardcombo_render();
    unsafe { bomb_doubletap_frame = BOMB_DOUBLETAP_WINDOW * 3 };
    obstacles_update_and_render(true);
    input_reset_sense();
}

/// The rest of the start of the life loop.
fn sandbox_life_begin(stage_id: i16) {
    match boss_of(stage_id) {
        BID_SINGYOKU => singyoku_main(),
        BID_MIMA => mima_main(),
        // Kikuri's blocking entrance animation runs in the first frame of the
        // main loop.
        BID_KIKURI => unsafe { input_strike = false },
        _ => {}
    }
    unsafe {
        timer_initialized = true;
        irand_init(frame_rand);
        bomb_doubletap_frame = BOMB_DOUBLETAP_WINDOW;
        first_stage_in_scene = false;
    }
}

/// The part of the original stage loop before the life loop.
fn sandbox_stage_start(stage_id: i16) {
    unsafe {
        resident.stage_id = stage_id as u16;
        resident.route = route;
        resident.score = score as i32;
        resident.continues_total = continues_total;
        Pellets.unput_and_reset_nonclouds();
        Shots.unput_and_reset();
        player_invincible = false;
        player_invincibility_time = 0;
        stage_num = (stage_id + 1) as i8;

        let grp_fn = default_grp_fn;
        let mut grp_fn = core::str::from_utf8(&grp_fn).unwrap_or("ST0.GRP");
        let boss = boss_of(stage_id);
        let mut clear_vram_page_0 = false;
        match boss {
            BID_SINGYOKU => {
                grp_fn = "boss1.grp";
                singyoku_load();
            }
            BID_MIMA => {
                grp_fn = "boss3.grp";
                // The original restarts its process here, so mima_load()
                // starts out with a blank screen.
                for page in [1, 0] {
                    graph_accesspage_func(page);
                    z_graph_clear();
                }
                mima_load();
                Pellets.unknown_seven = 7;
            }
            BID_YUUGENMAGAN => {
                grp_fn = "boss2.grp";
                yuugenmagan_load();
                Pellets.unknown_seven = 7;
            }
            BID_KIKURI => {
                grp_fn = "boss4.grp";
                kikuri_load();
                clear_vram_page_0 = true;
            }
            BID_ELIS => {
                grp_fn = "boss5.grp";
                elis_load();
                Pellets.unknown_seven = 7;
            }
            BID_KONNGARA => {
                konngara_init();
                Pellets.unknown_seven = 7;
            }
            _ => {}
        }
        if boss != BID_NONE {
            first_stage_in_scene = true;
            items_reset();
        }
        ptn_slot_stg_switch(boss != BID_NONE);
        if boss == BID_KONNGARA {
            konngara_load_and_entrance();
        } else {
            stage_entrance(stage_id % STAGES_PER_SCENE, grp_fn, clear_vram_page_0);
        }
        hud_bg_snap_and_put();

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
    sandbox_life_begin(stage_id);
}

/// The original `scene_id` calculation.
fn sandbox_scene(stage_id: i16) -> u8 {
    let jigoku = unsafe { route } != 0;
    match stage_id / STAGES_PER_SCENE {
        0 => 0,
        1 => if jigoku { 2 } else { 1 },
        2 => if jigoku { 4 } else { 3 },
        3 => if jigoku { 6 } else { 5 },
        _ => 7,
    }
}

fn quit_to_op() -> ! {
    game_switch_binary();
    execl("op");
}

/// Skips the boss stages that aren't ported yet.
fn sandbox_skip_unported_boss(stage_id: i16) -> i16 {
    let id = if stage_is_boss(stage_id) && boss_of(stage_id) == BID_NONE {
        stage_id + 1
    } else {
        stage_id
    };
    id % (4 * STAGES_PER_SCENE)
}

fn boss_of(stage_id: i16) -> boss_id_t {
    let jigoku = unsafe { route } as i16 == ROUTE_JIGOKU;
    if stage_id == BOSS_STAGE {
        BID_SINGYOKU
    } else if stage_id == (STAGES_PER_SCENE + BOSS_STAGE) {
        if jigoku {
            BID_MIMA
        } else {
            BID_YUUGENMAGAN
        }
    } else if stage_id == ((2 * STAGES_PER_SCENE) + BOSS_STAGE) {
        if jigoku {
            BID_KIKURI
        } else {
            BID_ELIS
        }
    } else if stage_id == ((3 * STAGES_PER_SCENE) + BOSS_STAGE) && jigoku {
        BID_KONNGARA
    } else {
        BID_NONE
    }
}

fn boss_free(stage_id: i16) {
    match boss_of(stage_id) {
        BID_SINGYOKU => singyoku_free(),
        BID_MIMA => {
            mima_free();
            // The original restarts its process after a boss fight.
            shootout_lasers_reset();
            unsafe { Missiles.reset() };
        }
        BID_YUUGENMAGAN => {
            yuugenmagan_free();
            // The original restarts its process after a boss fight.
            shootout_lasers_reset();
            unsafe { Missiles.reset() };
        }
        BID_ELIS => {
            elis_free();
            // The original restarts its process after a boss fight.
            shootout_lasers_reset();
            unsafe {
                Missiles.reset();
                pellet_interlace = false;
            }
        }
        BID_KONNGARA => {
            konngara_free();
            shootout_lasers_reset();
            unsafe { pellet_interlace = false };
        }
        BID_KIKURI => {
            kikuri_free();
            // The original restarts its process after a boss fight.
            shootout_lasers_reset();
            unsafe { pellet_interlace = false };
        }
        _ => {}
    }
}

/// Set by the final boss of a route once it has been defeated.
pub static mut game_cleared: bool = false;

/// Specifies whether PTN_SLOT_STG contains the trimmed-down sprite set for
/// boss stages.
static mut ptn_slot_stg_reduced: bool = false;

fn ptn_slot_stg_switch(reduced: bool) {
    unsafe {
        if ptn_slot_stg_reduced != reduced {
            ptn_free(PTN_SLOT_STG);
            ptn_load(
                PTN_SLOT_STG,
                if reduced { PTN_STG_BOSS_FN } else { PTN_STG_CARDFLIP_FN },
            );
            ptn_slot_stg_reduced = reduced;
        }
    }
}

/// The "Game Over" part at the end of the original `main()`.
fn game_over(stage_id: i16) {
    unsafe {
        boss_free(stage_id);
        cards.free();
        obstacles.free();
        player_gameover_animate();
        Shots.unput_and_reset();
        Pellets.unput_and_reset_nonclouds();
        stageobj_bgs_free();
        extend_next = 1;
        resident.score = score as i32;

        let entered_route = if !stage_on_route(stage_id) {
            SCOREDAT_ROUTE_SHRINE
        } else if route as i16 == ROUTE_MAKAI {
            SCOREDAT_ROUTE_MAKAI
        } else {
            SCOREDAT_ROUTE_JIGOKU
        };
        regist_menu(score as score_t, stage_id + 1, &entered_route);

        resident.stage_id = stage_id as u16;
    }
    continue_menu();
}

/// TEMPORARY: A simplified stage loop instead of the original `main()`.
/// Arrows move, Z shoots, X strikes or slides, Esc pauses.
pub fn main() {
    let mut stage_id: i16 = 0;

    unsafe {
        if resident_load() {
            rank = resident.rank;
            route = resident.route;
            rem_lives = resident.rem_lives as i16;
            rem_bombs = resident.rem_bombs;
            score = resident.score as u32;
            extend_next = ((resident.score / SCORE_PER_EXTEND) + 1) as i16;
            frame_rand = resident.rand;
            continues_total = resident.continues_total;
            // Nonzero after continuing
            stage_id = sandbox_skip_unported_boss(resident.stage_id as i16);
            irand_init(resident.rand);
        } else {
            // Launched without OP.EXE
            rem_lives = 4;
            rem_bombs = 1;
        }
        game_init();
        key_start();
        arc_key = ARC_KEY;
        arc_load(ARC_FN);
        scene_init_and_load(sandbox_scene(stage_id));

        hiscore_load();
        hud_bg_load("mask.grf");
        bomb_kuji_load();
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
        timer_initialized = false;
        game_cleared = false;
        items_reset();
        player_left = PLAYER_LEFT_START;
        sandbox_stage_start(stage_id);

        loop {
            frame_rand = frame_rand.wrapping_add(1);
            let raise_cycle = 1800 - (rem_lives * 200) - (rem_bombs as i16 * 50);
            if raise_cycle > 0 && (frame_rand % raise_cycle as u32) == 0 {
                pellet_speed_raise(to_pellet_speed(0.025));
            }
            input_sense(false);

            if player_invincibility_time > 1 {
                player_invincibility_time -= 1;
                player_invincible = true;
            } else if player_invincibility_time == 1 {
                player_invincible = false;
                player_invincibility_time = 0;
            }

            player_unput_update_render(true);
            items_unput_update_render();
            orb_force_frame = orb_force_frame.wrapping_add(1);
            bomb_frame = bomb_frame.wrapping_add(1);
            bomb_doubletap_frame = bomb_doubletap_frame.saturating_add(1);
            if (frame_rand & 3) == 0 {
                timer_tick_and_put();
            }

            match boss_of(stage_id) {
                BID_SINGYOKU => singyoku_main(),
                BID_MIMA => mima_main(),
                BID_YUUGENMAGAN => yuugenmagan_main(),
                BID_KIKURI => kikuri_main(),
                BID_KONNGARA => konngara_main(),
                BID_ELIS => elis_main(),
                _ => {}
            }
            shootout_lasers_update_hittest_and_render();

            orb_and_pellets_and_stage_unput_update_render__vsync_wait(stage_id);

            if paused && pause_menu() {
                quit_to_op();
            }
            score_extend_update_and_render();

            if game_cleared {
                resident.end_flag = ES_MAKAI + route as i16;
                resident.score = score as i32;
                if resident.score > resident.score_highest {
                    resident.score_highest = resident.score;
                }
                frame_delay(120);
                game_switch_binary();
                execl(BINARY_END);
            }

            if stage_cleared {
                stage_cleared = false;
                player_is_hit = false;
                z_vsync_wait_and_scrollup(0);
                timer_initialized = false;
                pellet_destroy_score_delta_commit();
                let scene_prev = sandbox_scene(stage_id);
                let cleared_boss = boss_of(stage_id) != BID_NONE;
                boss_free(stage_id);
                // Both screens take the 1-based number of the cleared stage.
                if cleared_boss {
                    totle_animate(stage_id + 1);
                } else {
                    stagebonus_animate(stage_id + 1);
                }
                stage_id = sandbox_skip_unported_boss(stage_id + 1);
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
                    items_reset();
                }
                sandbox_stage_start(stage_id);
            } else if player_is_hit {
                z_vsync_wait_and_scrollup(0);
                if rem_lives <= 0 {
                    timer_initialized = false;
                    pellet_destroy_score_delta_commit();
                    game_over(stage_id);
                    quit_to_op();
                }
                mdrv2_se_play(5);
                resident.rem_lives -= 1;
                rem_lives -= 1;
                player_miss_animate_and_update();
                player_is_hit = false;
                player_invincibility_time = PLAYER_MISS_INVINCIBILITY_FRAMES;
                sandbox_life_start();
                sandbox_life_begin(stage_id);
            }
        }
    }
}
