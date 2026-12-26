//! Headless tests for stage cards and obstacles, on hand-made stage data.

use th01_web::libs::master_lib::random::irand_init;
use th01_web::platform::x86real::pc98::machine::*;
use th01_web::th01::formats::ptn::ptn_new;
use th01_web::th01::hardware::graph::graph_accesspage_func;
use th01_web::th01::hardware::input_mf::player_is_hit;
use th01_web::th01::hardware::vsync::vsync_init;
use th01_web::th01::main::bullet::pellet::*;
use th01_web::th01::main::player::orb::*;
use th01_web::th01::main::stage::card::*;
use th01_web::th01::main::stage::stageobj::*;
use th01_web::th01::main_01::{
    bomb_damaging, cardcombo_cur, cardcombo_max, first_stage_in_scene, score, stage_cleared,
    test_damage,
};
use th01_web::th01::resident::rank;
use th01_web::th01::sprites::main_ptn::{PTN_SLOT_BG_HUD, PTN_SLOT_STG};

fn fresh() {
    machine_reset();
    vsync_init();
    graph_accesspage_func(0);
    ptn_new(PTN_SLOT_STG, 32);
    ptn_new(PTN_SLOT_BG_HUD, 26); // updated by the score HUD
    unsafe {
        Pellets = CPellets::new();
        cards = CCards::new();
        obstacles = CObstacles::new();
        scene_stage[0] = [0; STAGEDAT_STAGE_SIZE];
        card_flip_cycle = 1;
        cardcombo_cur = 0;
        cardcombo_max = 0;
        score = 0;
        stage_cleared = false;
        test_damage = false;
        bomb_damaging = false;
        first_stage_in_scene = true;
        player_is_hit = false;
        rank = 0;
        orb_cur_left = 0;
        orb_cur_top = 0;
        orb_in_portal = false;
    }
}

fn card_byte(offset: usize, bits: u8) {
    unsafe { scene_stage[0][offset] = bits };
}

fn obstacle(x: usize, y: usize, type_: u8) {
    unsafe { scene_stage[0][50 + (y * 20) + x] = type_ };
}

fn orb_at(left: i16, top: i16) {
    unsafe {
        orb_cur_left = left;
        orb_cur_top = top;
    }
}

/// Loads the hand-made stage and resets the obstacle logic.
fn init() {
    stageobjs_init_and_render(0);
    obstacles_update_and_render(true);
}

fn frames(n: usize, f: impl Fn()) {
    for _ in 0..n {
        f();
    }
}

#[test]
fn stage_data_places_cards_and_obstacles() {
    fresh();
    card_byte(0, 0b1001);
    card_byte(1, 0b1000);
    card_byte(5, 0b0001);
    obstacle(0, 0, 15); // HP of the first card
    obstacle(10, 2, 1); // bumper
    init();
    unsafe {
        assert_eq!(cards.count, 4);
        assert_eq!(cards.left, [0, 96, 128, 96]);
        assert_eq!(cards.top, [64, 64, 64, 96]);
        assert_eq!(cards.hp, [2, 0, 0, 0]);
        assert_eq!(obstacles.count, 1);
        assert_eq!((obstacles.left[0], obstacles.top[0]), (320, 128));
    }
}

#[test]
fn card_is_flipped_twice_and_clears_the_stage() {
    fresh();
    card_byte(0, 0b1000);
    obstacle(0, 0, 14); // one extra flip
    init();
    orb_at(0, 64);

    cards_hittest(0);
    assert_eq!(unsafe { (cards.flag[0], score, cardcombo_cur) }, (CARD_FLIPPING, 100, 1));
    frames(29, cards_update_and_render);
    assert_eq!(unsafe { cards.flag[0] }, CARD_FLIPPING);
    cards_update_and_render();
    assert_eq!(unsafe { (cards.flag[0], cards.hp[0]) }, (CARD_ALIVE, 0));

    cards_hittest(0);
    assert_eq!(unsafe { score }, 100 + 120);
    frames(30, cards_update_and_render);
    assert_eq!(unsafe { cards.flag[0] }, CARD_REMOVED);
    assert!(unsafe { stage_cleared && player_is_hit });
}

#[test]
fn flip_in_animation_terminates() {
    fresh();
    card_byte(0, 0b1110);
    unsafe { first_stage_in_scene = false };
    stageobjs_init_and_render(0);
    assert_eq!(unsafe { cards.count }, 3);
}

#[test]
fn bumper_teleports_the_orb_above_itself() {
    fresh();
    card_byte(0, 0b1000);
    obstacle(10, 2, 1);
    init();
    orb_at(320, 128);
    unsafe {
        orb_velocity_x = OVX_4_LEFT;
        orb_velocity_y = 5.0;
    }
    obstacles_update_and_render(false);
    unsafe {
        assert_eq!((orb_cur_top, obstacles.frame[0]), (104, 2));
        assert!((orb_force + 3.9).abs() < 1e-9);
    }
}

#[test]
fn horizontal_bar_reflects_the_orb() {
    fresh();
    card_byte(0, 0b1000);
    obstacle(5, 5, 18); // top bar at (160, 224)
    init();
    orb_at(160, 200);
    unsafe { orb_velocity_y = 5.0 };
    obstacles_update_and_render(false);
    assert!(unsafe { orb_force } == -5.0);
}

#[test]
fn turrets_fire_above_easy_only() {
    fresh();
    card_byte(0, 0b1000);
    obstacle(10, 2, 8); // quick 1-aimed
    init();
    frames(200, || obstacles_update_and_render(false));
    assert_eq!(unsafe { Pellets.alive_count_excluding_cloud_pellets_after_reset }, 0);

    unsafe { rank = 1 };
    obstacles_update_and_render(true);
    frames(109, || obstacles_update_and_render(false));
    assert_eq!(unsafe { Pellets.alive_count_excluding_cloud_pellets_after_reset }, 0);
    obstacles_update_and_render(false);
    assert_eq!(unsafe { Pellets.alive_count_excluding_cloud_pellets_after_reset }, 1);
}

#[test]
fn portal_moves_the_orb_to_the_other_portal() {
    fresh();
    card_byte(0, 0b1000);
    obstacle(2, 2, 17);
    obstacle(15, 2, 17);
    init();
    irand_init(1);
    orb_at(64, 128);

    obstacles_update_and_render(false);
    assert!(unsafe { orb_in_portal });
    frames(39, || obstacles_update_and_render(false));
    assert_eq!(unsafe { (orb_in_portal, orb_cur_left, orb_cur_top) }, (false, 480, 128));
}
