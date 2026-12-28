//! Headless tests for missiles and Mima, without any game files.

use th01_web::platform::x86real::pc98::machine::*;
use th01_web::th01::formats::ptn::ptn_new;
use th01_web::th01::hardware::graph::graph_accesspage_func;
use th01_web::th01::hardware::input_mf::player_is_hit;
use th01_web::th01::hardware::vsync::vsync_init;
use th01_web::th01::main::boss::b10j::*;
use th01_web::th01::main::bullet::laser_s::*;
use th01_web::th01::main::bullet::missile::*;
use th01_web::th01::main::bullet::pellet::{pellet_interlace, CPellets, Pellets};
use th01_web::th01::main::player::orb::{orb_cur_left, orb_cur_top};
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
        frame_rand = 0;
        bomb_damaging = false;
        test_damage = false;
        stage_cleared = false;
        player_is_hit = false;
        player_left = 304;
        player_invincible = true;
        orb_cur_left = 40;
        orb_cur_top = 300;
    }
}

fn missiles_update(frames: u32) {
    for _ in 0..frames {
        unsafe {
            frame_rand = frame_rand.wrapping_add(1);
            Missiles.unput_update_render();
        }
    }
}

fn missiles_alive() -> usize {
    unsafe { Missiles.flag.iter().filter(|&&f| f != MF_FREE).count() }
}

#[test]
fn missiles_hit_the_player_and_explode_at_the_edges() {
    fresh();
    unsafe {
        Missiles.load(PTN_SLOT_BOSS_2); // no file here...
    }
    ptn_new(PTN_SLOT_BOSS_2, 6); // ...so these stand in for it
    unsafe {
        player_invincible = false;
        Missiles.add(312, 100, 0, 8);
    }
    missiles_update(20);
    assert!(!unsafe { player_is_hit });
    missiles_update(20);
    assert!(unsafe { player_is_hit });

    unsafe {
        player_invincible = true;
        Missiles.add(600, 200, 8, 0);
        Missiles.add(20, 200, -8, -8);
    }
    missiles_update(60);
    assert_eq!(missiles_alive(), 0);
}

/// Runs the whole fight, using test mode damage to get through the phases.
#[test]
fn mima_fight_runs_through_all_patterns() {
    fresh();
    mima_load();
    // Stands in for the missing missile sprites
    ptn_new(PTN_SLOT_BOSS_2, 6);

    let frame = || {
        unsafe { frame_rand = frame_rand.wrapping_add(1) };
        mima_main();
        shootout_lasers_update_hittest_and_render();
    };
    let run_until_phase = |phase: i8| {
        for _ in 0..3000 {
            if mima_phase() == phase {
                return;
            }
            frame();
        }
        panic!("phase {phase} was never reached");
    };
    // Runs until each of the 4 patterns of the current phase was seen
    let run_all_patterns = || {
        let mut seen = [false; 4];
        for _ in 0..4000 {
            frame();
            if let Some(v) = seen.get_mut(mima_pattern() as usize) {
                *v = true;
            }
        }
        assert_eq!(seen, [true; 4]);
    };

    frame(); // entrance
    assert_eq!((mima_phase(), mima_hp()), (1, 12));
    for _ in 0..300 {
        frame();
    }
    assert!(unsafe { Pellets.alive_count_excluding_cloud_pellets_after_reset } > 0);
    run_all_patterns();

    while mima_hp() > 6 {
        unsafe { test_damage = true };
        frame();
    }
    run_until_phase(3);
    run_all_patterns();
    assert!(!unsafe { stage_cleared });

    while mima_hp() > 0 {
        unsafe { test_damage = true };
        frame();
    }
    assert!(unsafe { stage_cleared });
}
