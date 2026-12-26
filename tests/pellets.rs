//! Headless tests for pellets, player shots and the Orb's physics.

use th01_web::pc98::*;
use th01_web::platform::x86real::pc98::machine::*;
use th01_web::th01::formats::ptn::ptn_new;
use th01_web::th01::hardware::graph::*;
use th01_web::th01::hardware::input_mf::player_is_hit;
use th01_web::th01::main::bullet::pellet::*;
use th01_web::th01::main::bullet::pellet_s::*;
use th01_web::th01::main::player::orb::*;
use th01_web::th01::main::player::player::*;
use th01_web::th01::main::player::shot::*;
use th01_web::th01::resident::{rank, resident};
use th01_web::th01::sprites::main_ptn::PTN_SLOT_STG;

/// 2 pixels per frame
const SPEED: i16 = 32;

fn fresh() {
    machine_reset();
    graph_accesspage_func(0);
    unsafe {
        Pellets = CPellets::new();
        Shots = CShots::new();
        pellet_interlace = false;
        pellet_destroy_score_delta = 0;
        player_left = 304;
        player_deflecting = false;
        player_sliding = false;
        player_invincible = false;
        player_is_hit = false;
        orb_cur_left = 0;
        orb_cur_top = 0;
        orb_in_portal = false;
        rank = 0;
        resident.pellet_speed = 0;
    }
}

fn add(left: i16, top: i16, group: pellet_group_t) {
    unsafe { Pellets.add_group(left, top, group, SPEED) };
}

fn update(frames: usize) {
    for _ in 0..frames {
        unsafe { Pellets.unput_update_render() };
    }
}

fn pellet(i: usize) -> Pellet {
    unsafe { Pellets.pellets[i] }
}

fn alive() -> i16 {
    unsafe { Pellets.alive_count_excluding_cloud_pellets_after_reset }
}

fn color(x: usize, y: usize) -> u8 {
    machine().pixel(0, x, y)
}

#[test]
fn pellet_is_rendered_moved_and_unblitted() {
    fresh();
    add(100, 100, PG_1);
    update(1);
    assert_eq!((color(101, 102), color(102, 102)), (0, 7));
    assert_eq!((color(100, 105), color(107, 105)), (7, 7));

    update(1);
    assert_eq!(color(102, 102), 0, "old position is unblitted");
    assert_eq!(color(102, 104), 7);
}

#[test]
fn spreads_and_aimed_groups() {
    fresh();
    add(320, 100, PG_3_SPREAD_NARROW);
    assert_eq!(alive(), 3);
    assert_eq!((pellet(0).velocity.x.v, pellet(0).velocity.y.v), (0, SPEED));
    assert!(pellet(1).velocity.x.v < 0);
    assert!(pellet(2).velocity.x.v > 0);
    assert!(!pellet(3).moving);

    fresh();
    add(100, 100, PG_1_AIMED);
    assert!(pellet(0).velocity.x.v > 0 && pellet(0).velocity.y.v > 0);
}

#[test]
fn invalid_group_fills_the_whole_array() {
    fresh();
    add(100, 100, PG_NONE);
    assert_eq!(alive(), PELLET_COUNT as i16);
}

#[test]
fn pellet_hits_the_player() {
    fresh();
    add(312, 366, PG_1);
    update(1);
    assert!(unsafe { player_is_hit });
    assert!(!pellet(0).moving);
    assert_eq!(alive(), 0);
    assert_eq!(color(315, 371), 0);
}

#[test]
fn shot_destroys_pellet() {
    fresh();
    ptn_new(PTN_SLOT_STG, 2);
    unsafe { Shots.add(100, 200) };
    add(104, 196, PG_1);
    update(1);
    assert!(!pellet(0).moving);
    assert_eq!(alive(), 0);
    assert_eq!(unsafe { (Shots.moving[0], Shots.decay_frame[0]) }, (false, 2));
}

#[test]
fn delay_cloud_turns_into_a_pellet() {
    fresh();
    unsafe { Pellets.spawn_with_cloud = true };
    add(200, 200, PG_1);
    assert!(!pellet(0).moving);

    update(1);
    assert_eq!((color(204, 200), color(205, 200)), (0, 7));
    update(3);
    assert_eq!(color(205, 200), 0);
    update(1);
    assert_eq!((color(205, 200), color(207, 200)), (0, 7));
    update(3);
    assert!(pellet(0).moving);
    assert_eq!(pellet(0).cur_top.v, 202 * 16);
    assert_eq!((color(207, 200), color(202, 202)), (0, 7));
}

#[test]
fn decaying_pellets_disappear_after_21_frames() {
    fresh();
    add(100, 100, PG_1);
    unsafe { Pellets.decay() };
    assert_eq!(pellet(0).velocity.y.v, 21);
    assert_eq!(unsafe { pellet_destroy_score_delta }, 10);
    update(20);
    assert!(pellet(0).moving);
    update(1);
    assert!(!pellet(0).moving);
    assert_eq!(alive(), 0);
}

#[test]
fn rain_pellets_accelerate() {
    fresh();
    pellets_add_single_rain(100, 100, 0x40, 2.0);
    assert_eq!(pellet(0).motion_type, PM_GRAVITY);
    update(2);
    assert_eq!(pellet(0).velocity.y.v, SPEED + 2);
}

#[test]
fn speed_depends_on_rank_and_resident_speed() {
    fresh();
    unsafe { rank = 3 };
    pellet_speed_raise(100);
    assert_eq!(unsafe { resident.pellet_speed }, 20);
    add(100, 100, PG_1);
    // (32 + 18) * 1.5
    assert_eq!(pellet(0).velocity.y.v, 75);

    pellet_speed_lower(0, -2);
    assert_eq!(unsafe { resident.pellet_speed }, 0);
    pellet_speed_lower(0, -20);
    assert_eq!(unsafe { resident.pellet_speed }, -15);
}

#[test]
fn orb_physics() {
    unsafe {
        orb_force = ORB_FORCE_START;
        orb_force_frame = 0;
    }
    assert_eq!(orb_velocity_y_update(), -8);

    unsafe { orb_force_frame = 10 };
    orb_force_new(0.0, OF_BOUNCE_FROM_TOP);
    assert_eq!(orb_velocity_y_update(), 6);

    // ZUN bug: the clamped velocity is stored, the unclamped one returned
    unsafe { orb_force = 20.0 };
    assert_eq!(orb_velocity_y_update(), 20);
    assert!(unsafe { orb_velocity_y } == 16.0);

    unsafe {
        orb_cur_left = 4;
        orb_velocity_x = OVX_4_LEFT;
    }
    orb_move_x(OVX_4_LEFT);
    assert!(unsafe { orb_cur_left == 0 && orb_velocity_x == OVX_4_RIGHT });
}
