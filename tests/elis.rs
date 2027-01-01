//! Headless tests for Elis, without any game files.

use th01_web::platform::x86real::pc98::machine::*;
use th01_web::th01::formats::ptn::ptn_new;
use th01_web::th01::hardware::graph::graph_accesspage_func;
use th01_web::th01::hardware::input_mf::player_is_hit;
use th01_web::th01::hardware::vsync::vsync_init;
use th01_web::th01::main::boss::b15m::*;
use th01_web::th01::main::bullet::laser_s::{
    shootout_lasers_reset, shootout_lasers_update_hittest_and_render,
};
use th01_web::th01::main::bullet::missile::{CMissiles, Missiles};
use th01_web::th01::main::bullet::pellet::{pellet_interlace, CPellets, Pellets};
use th01_web::th01::main::player::orb::{orb_cur_left, orb_cur_top, orb_prev_left, orb_prev_top};
use th01_web::th01::main::player::player::{player_invincible, player_left};
use th01_web::th01::main::player::shot::{CShots, Shots};
use th01_web::th01::main_01::{bomb_damaging, stage_cleared, test_damage};
use th01_web::th01::resident::{frame_rand, rank, rem_lives, resident, score};
use th01_web::th01::sprites::main_ptn::{
    PTN_SLOT_BG_HUD, PTN_SLOT_BOSS_2, PTN_SLOT_MIKO, PTN_SLOT_STG,
};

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
        Missiles = CMissiles::new();
        pellet_interlace = false;
        rank = 1;
        resident.pellet_speed = 0;
        rem_lives = 4;
        score = 0;
        frame_rand = 42;
        bomb_damaging = false;
        test_damage = false;
        stage_cleared = false;
        player_is_hit = false;
        player_left = 88;
        player_invincible = true;
        orb_cur_left = 40;
        orb_cur_top = 320;
        orb_prev_left = 40;
        orb_prev_top = 320;
    }
}

/// Runs the whole fight long enough for every phase to cycle through its
/// patterns, using test mode damage to get to the next one.
#[test]
fn elis_fight_runs_through_all_phases() {
    fresh();
    elis_load();
    // Stands in for the missing missile sprites
    ptn_new(PTN_SLOT_BOSS_2, 6);

    let frame = || {
        unsafe { frame_rand = frame_rand.wrapping_add(1) };
        elis_main();
        shootout_lasers_update_hittest_and_render();
    };
    let run = |frames: u32| {
        for _ in 0..frames {
            frame();
        }
    };
    // Deals damage until the HP are down to [hp], then runs until [phase].
    let advance = |hp: i16, phase: i8| {
        while elis_hp() > hp {
            unsafe { test_damage = true };
            frame();
        }
        for _ in 0..6000 {
            if elis_phase() == phase {
                return;
            }
            frame();
        }
        panic!("phase {phase} was never reached, stuck in {}", elis_phase());
    };

    frame(); // entrance
    assert_eq!((elis_phase(), elis_hp()), (1, 14));
    run(3000);
    assert!(unsafe { Pellets.alive_count_excluding_cloud_pellets_after_reset } > 0);

    advance(10, 3);
    run(4000);
    advance(6, 5);
    run(5000);
    assert!(!unsafe { stage_cleared });

    while elis_hp() > 0 {
        unsafe { test_damage = true };
        frame();
    }
    assert!(unsafe { stage_cleared });
}
