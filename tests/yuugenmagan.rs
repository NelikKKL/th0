//! Headless tests for YuugenMagan, without any game files.

use th01_web::platform::x86real::pc98::machine::*;
use th01_web::th01::formats::ptn::ptn_new;
use th01_web::th01::hardware::graph::graph_accesspage_func;
use th01_web::th01::hardware::input_mf::player_is_hit;
use th01_web::th01::hardware::vsync::vsync_init;
use th01_web::th01::main::boss::b10m::*;
use th01_web::th01::main::bullet::laser_s::shootout_lasers_reset;
use th01_web::th01::main::bullet::missile::{CMissiles, Missiles};
use th01_web::th01::main::bullet::pellet::{pellet_interlace, CPellets, Pellets};
use th01_web::th01::main::player::orb::{orb_cur_left, orb_cur_top, orb_prev_left, orb_prev_top};
use th01_web::th01::main::player::player::{player_invincible, player_left};
use th01_web::th01::main::player::shot::{CShots, Shots};
use th01_web::th01::main_01::{bomb_damaging, stage_cleared, test_damage};
use th01_web::th01::resident::{frame_rand, rank, rem_lives, resident, score};
use th01_web::th01::sprites::main_ptn::{
    PTN_SLOT_BG_HUD, PTN_SLOT_BOSS_1, PTN_SLOT_MIKO, PTN_SLOT_STG,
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
        rank = 2; // Hard, for the extra pellets
        resident.pellet_speed = 0;
        rem_lives = 4;
        score = 0;
        frame_rand = 1;
        bomb_damaging = false;
        test_damage = false;
        stage_cleared = false;
        player_is_hit = false;
        player_left = 304;
        player_invincible = true;
        orb_cur_left = 40;
        orb_cur_top = 300;
        orb_prev_left = 40;
        orb_prev_top = 300;
    }
}

/// Runs the whole fight. All phases up to the pentagram attacks end by
/// themselves, the rest uses test mode damage.
#[test]
fn yuugenmagan_fight_runs_through_all_phases() {
    fresh();
    yuugenmagan_load();
    // Stands in for the missing missile sprites
    ptn_new(PTN_SLOT_BOSS_1, 6);

    let frame = || {
        unsafe { frame_rand = frame_rand.wrapping_add(1) };
        yuugenmagan_main();
    };
    let run_until_phase = |phase: i8| {
        for _ in 0..6000 {
            if yuugenmagan_phase() == phase {
                return;
            }
            frame();
        }
        panic!("phase {phase} was never reached, stuck in {}", yuugenmagan_phase());
    };

    for phase in 1..=13 {
        run_until_phase(phase);
    }
    assert!(unsafe { Pellets.alive_count_excluding_cloud_pellets_after_reset } > 0);
    assert_eq!(yuugenmagan_hp(), 16);

    // A real hit on the open western eye, which then switches to the next one
    unsafe {
        orb_prev_left = 80;
        orb_prev_top = 136;
    }
    frame();
    assert_eq!(yuugenmagan_hp(), 15);
    unsafe {
        orb_prev_left = 40;
        orb_prev_top = 300;
    }

    // Both slams into the player lead back to the respawn of the pentagram
    run_until_phase(10);
    run_until_phase(13);
    run_until_phase(10);
    run_until_phase(13);
    assert!(!unsafe { stage_cleared });

    while yuugenmagan_hp() > 0 {
        unsafe { test_damage = true };
        frame();
    }
    assert!(unsafe { stage_cleared });
}
