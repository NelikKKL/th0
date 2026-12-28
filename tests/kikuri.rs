//! Headless tests for shootout lasers, the entrance rings and Kikuri, without
//! any game files.

use th01_web::platform::x86real::pc98::machine::*;
use th01_web::th01::formats::ptn::ptn_new;
use th01_web::th01::hardware::graph::{graph_accesspage_func, graph_r_line_unput};
use th01_web::th01::hardware::grpinv32::entrance_rings_update_and_render;
use th01_web::th01::hardware::input_mf::player_is_hit;
use th01_web::th01::hardware::vsync::vsync_init;
use th01_web::th01::main::boss::b15j::*;
use th01_web::th01::main::bullet::laser_s::*;
use th01_web::th01::main::bullet::pellet::{pellet_interlace, CPellets, Pellets};
use th01_web::th01::main::player::orb::{orb_cur_left, orb_cur_top};
use th01_web::th01::main::player::player::{player_invincible, player_left};
use th01_web::th01::main::player::shot::{CShots, Shots};
use th01_web::th01::main_01::{bomb_damaging, stage_cleared, test_damage};
use th01_web::th01::resident::{rank, rem_lives, resident, score};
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
        pellet_interlace = false;
        rank = 1;
        resident.pellet_speed = 0;
        rem_lives = 4;
        score = 0;
        bomb_damaging = false;
        test_damage = false;
        stage_cleared = false;
        player_is_hit = false;
        player_left = 88;
        player_invincible = true;
        orb_cur_left = 40;
        orb_cur_top = 300;
    }
}

fn lasers_update(frames: usize) {
    for _ in 0..frames {
        shootout_lasers_update_hittest_and_render();
    }
}

#[test]
fn vertical_laser_is_drawn_hits_the_player_and_moves_out() {
    fresh();
    unsafe {
        player_invincible = false;
        // Lasers are cut off right away outside the playfield, which starts
        // at y = 64.
        shootout_lasers[0].spawn(100, 64, 100, 400, 50, 10, 20, 8);
    }
    lasers_update(30);
    let m = machine();
    assert_eq!((m.pixel(0, 99, 150), m.pixel(0, 100, 150), m.pixel(0, 107, 150)), (0, 10, 10));
    assert!(!unsafe { player_is_hit });

    lasers_update(200);
    assert!(unsafe { player_is_hit });
    assert!(!unsafe { shootout_lasers[0].alive });
    // Fully unblitted again
    assert_eq!(machine().pixel(0, 100, 150), 0);
}

#[test]
fn broken_laser_unblitting_does_not_panic() {
    fresh();
    // Coordinates that truncate to -32768
    unsafe { shootout_lasers[0].spawn(384, 128, 200, 400, 50, 10, 20, 8) };
    shootout_lasers_unput_and_reset_broken(1);
    graph_r_line_unput(-32768, 100, 200, 100);
    graph_r_line_unput(100, -32768, 100, 200);
}

#[test]
fn entrance_rings_finish() {
    fresh();
    let mut radius_base = 0;
    let done = (1..2000).find(|&f| entrance_rings_update_and_render(&mut radius_base, f, 0, 70));
    assert!(done.is_some());
}

/// Runs the whole fight, using test mode damage to get through the phases.
#[test]
fn kikuri_fight_runs_through_all_phases() {
    fresh();
    kikuri_load();
    // Stands in for the missing ripple sprites
    ptn_new(PTN_SLOT_BOSS_1, 1);

    let frame = || {
        kikuri_main();
        shootout_lasers_update_hittest_and_render();
    };
    let damage_until = |hp: i16| {
        while kikuri_hp() > hp {
            unsafe { test_damage = true };
            frame();
        }
    };
    let run_until_phase = |phase: i8| {
        for _ in 0..3000 {
            if kikuri_phase() == phase {
                return;
            }
            frame();
        }
        panic!("phase {phase} was never reached");
    };

    frame(); // entrance
    assert_eq!((kikuri_phase(), kikuri_hp()), (2, 14));
    for _ in 0..300 {
        frame();
    }
    assert!(unsafe { Pellets.alive_count_excluding_cloud_pellets_after_reset } > 0);

    damage_until(10);
    run_until_phase(4);
    run_until_phase(5);
    run_until_phase(6); // after 1600 frames of tears, ripples and eye lasers

    // All four patterns of the last phase
    for _ in 0..2000 {
        frame();
    }
    assert!(!unsafe { stage_cleared });

    damage_until(0);
    assert!(unsafe { stage_cleared });
}
