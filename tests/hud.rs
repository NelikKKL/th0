//! Headless tests for the HUD, stage timer, items and extends.

use th01_web::platform::x86real::pc98::machine::*;
use th01_web::th01::formats::ptn::ptn_new;
use th01_web::th01::hardware::graph::graph_accesspage_func;
use th01_web::th01::hardware::vsync::vsync_init;
use th01_web::th01::main::extend::*;
use th01_web::th01::main::hud::hud::*;
use th01_web::th01::main::player::player::player_left;
use th01_web::th01::main::stage::item::*;
use th01_web::th01::main::stage::stageobj::{cards, CCards};
use th01_web::th01::main::stage::timer::*;
use th01_web::th01::main_01::{first_stage_in_scene, stage_num, timer_initialized};
use th01_web::th01::resident::{rem_bombs, rem_lives, resident, score};
use th01_web::th01::sprites::main_ptn::{PTN_SLOT_BG_HUD, PTN_SLOT_STG};

fn fresh() {
    machine_reset();
    vsync_init();
    graph_accesspage_func(0);
    ptn_new(PTN_SLOT_STG, 40);
    ptn_new(PTN_SLOT_BG_HUD, 26);
    unsafe {
        score = 0;
        rem_lives = 4;
        rem_bombs = 1;
        resident.point_value = 0;
        resident.hiscore = 0;
        resident.pellet_speed = 0;
        cards = CCards::new();
        cards.left = vec![304];
        cards.top = vec![64];
    }
    items_reset();
}

#[test]
fn whole_hud_can_be_drawn() {
    fresh();
    unsafe {
        first_stage_in_scene = true;
        timer_initialized = false;
        stage_num = 1;
    }
    hud_bg_snap_and_put();
    assert_eq!(unsafe { stage_timer }, 1000);
    hud_lives_put(5);
    hud_bombs_put(0);
}

#[test]
fn hud_background_puts_one_byte_after_every_run() {
    fresh();
    unsafe {
        hud_bg_rle_run_byte = 0xAA;
        hud_bg = vec![0xAA, 2, 0xF0, 0x0F];
    }
    hud_bg_put();
    let color = |x: usize| machine().pixel(0, x, 0);
    assert_eq!((color(0), color(8), color(16)), (10, 10, 10));
    assert_eq!((color(24), color(28)), (0, 10));
}

#[test]
fn timer_times_ticks_and_extends() {
    fresh();
    for (stage_id, route, time) in [(0, 0, 1000), (9, 0, 3000), (9, 1, 2000), (19, 1, 8000)] {
        timer_init_for(stage_id, route);
        assert_eq!(unsafe { stage_timer }, time);
    }
    timer_tick_and_put();
    assert_eq!(unsafe { stage_timer }, 7998);

    unsafe { stage_timer = 2 };
    timer_tick_and_put();
    assert_eq!(unsafe { (stage_timer, resident.pellet_speed) }, (0, 2));
    timer_extend_and_put();
    assert_eq!(unsafe { stage_timer }, 1000);
}

#[test]
fn score_grants_extends() {
    fresh();
    unsafe {
        extend_next = 1;
        score = SCORE_PER_EXTEND as u32;
    }
    score_extend_update_and_render();
    score_extend_update_and_render();
    assert_eq!(unsafe { (rem_lives, extend_next) }, (5, 2));
}

#[test]
fn point_item_is_collected() {
    fresh();
    unsafe { player_left = 304 };
    items_point_add(0);
    for _ in 0..200 {
        items_unput_update_render();
    }
    assert_eq!(unsafe { (items_point[0].flag, resident.point_value, score) }, (IF_FREE, 1000, 1000));
}

#[test]
fn dropped_point_item_resets_the_point_value() {
    fresh();
    unsafe {
        player_left = 0;
        resident.point_value = 5000;
    }
    items_point_add(0);
    for _ in 0..250 {
        items_unput_update_render();
    }
    assert_eq!(unsafe { (items_point[0].flag, resident.point_value, score) }, (IF_FREE, 0, 0));
}
