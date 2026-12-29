//! Headless tests for Konngara, without any game files.

use th01_web::platform::x86real::pc98::machine::*;
use th01_web::th01::formats::ptn::ptn_new;
use th01_web::th01::hardware::graph::graph_accesspage_func;
use th01_web::th01::hardware::input_mf::player_is_hit;
use th01_web::th01::hardware::vsync::vsync_init;
use th01_web::th01::main::boss::b20j::*;
use th01_web::th01::main::bullet::laser_s::*;
use th01_web::th01::main::bullet::pellet::{pellet_interlace, CPellets, Pellets};
use th01_web::th01::main::player::orb::{orb_cur_left, orb_cur_top};
use th01_web::th01::main::player::player::{player_invincible, player_left};
use th01_web::th01::main::player::shot::{CShots, Shots};
use th01_web::th01::main::shape::shape8x8_diamond_put;
use th01_web::th01::main_01::{bomb_damaging, game_cleared, test_damage};
use th01_web::th01::resident::{frame_rand, rank, rem_lives, resident, score};
use th01_web::th01::sprites::main_ptn::{PTN_SLOT_BG_HUD, PTN_SLOT_MIKO, PTN_SLOT_STG};

fn fresh() {
    machine_reset();
    vsync_init();
    graph_accesspage_func(0);
    ptn_new(PTN_SLOT_STG, 40);
    ptn_new(PTN_SLOT_MIKO, 24);
    ptn_new(PTN_SLOT_BG_HUD, 26);
    shootout_lasers_reset();
    unsafe {
        Pellets = CPellets::new();
        Shots = CShots::new();
        pellet_interlace = false;
        rank = 1;
        resident.pellet_speed = 0;
        rem_lives = 4;
        score = 0;
        frame_rand = 1234;
        bomb_damaging = false;
        test_damage = false;
        game_cleared = false;
        player_is_hit = false;
        player_left = 88;
        player_invincible = true;
        orb_cur_left = 40;
        orb_cur_top = 300;
    }
}

#[test]
fn diamond_shape_is_drawn() {
    fresh();
    shape8x8_diamond_put(100, 100, 9);
    let m = machine();
    let dots = (100..108).any(|y| (100..108).any(|x| m.pixel(0, x, y) == 9));
    assert!(dots);
}

/// Runs the whole fight, using test mode damage to get through the phases.
#[test]
fn konngara_fight_runs_through_all_patterns() {
    fresh();
    konngara_init();
    konngara_load_and_entrance();

    let frame = || {
        unsafe { frame_rand = frame_rand.wrapping_add(1) };
        konngara_main();
        shootout_lasers_update_hittest_and_render();
    };
    // Deals damage until the HP are below [hp], then runs until [phase].
    let advance = |hp: i16, phase: i8| {
        while konngara_hp() >= hp {
            unsafe { test_damage = true };
            frame();
        }
        for _ in 0..4000 {
            if konngara_phase() == phase {
                return;
            }
            frame();
        }
        panic!("phase {phase} was never reached");
    };

    frame();
    assert_eq!((konngara_phase(), konngara_hp()), (1, 18));
    for _ in 0..600 {
        frame();
    }
    assert!(unsafe { Pellets.alive_count_excluding_cloud_pellets_after_reset } > 0);

    advance(16, 3);
    advance(13, 5);
    advance(10, 7);

    // All 12 patterns of the last phase
    for pattern in 0..12 {
        konngara_pattern_force(pattern);
        for _ in 0..1000 {
            frame();
            if konngara_pattern() != pattern {
                break;
            }
        }
        assert_ne!(konngara_pattern(), pattern, "pattern {pattern} never ended");
    }
    assert!(!unsafe { game_cleared });

    while konngara_hp() > 0 {
        unsafe { test_damage = true };
        frame();
    }
    assert!(unsafe { game_cleared });
    let total = unsafe { score };
    assert!(total >= 50000);
}
