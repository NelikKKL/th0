//! Headless tests for the player, its animation sprites and Orb repulsion.

use th01_web::planar::Planar;
use th01_web::platform::x86real::pc98::machine::*;
use th01_web::th01::formats::bos::bos_image_t;
use th01_web::th01::formats::ptn::ptn_new;
use th01_web::th01::hardware::graph::graph_accesspage_func;
use th01_web::th01::hardware::input::*;
use th01_web::th01::hardware::input_mf::*;
use th01_web::th01::hardware::vsync::vsync_init;
use th01_web::th01::main::player::anim::CPlayerAnim;
use th01_web::th01::main::player::orb::*;
use th01_web::th01::main::player::player::*;
use th01_web::th01::main::player::shot::*;
use th01_web::th01::main_01::rem_bombs;
use th01_web::th01::resident::resident;
use th01_web::th01::sprites::main_ptn::{PTN_SLOT_BG_HUD, PTN_SLOT_MIKO, PTN_SLOT_STG};

fn fresh() {
    machine_reset();
    // frame_delay() only counts vsyncs after this
    vsync_init();
    graph_accesspage_func(0);
    ptn_new(PTN_SLOT_STG, 8);
    ptn_new(PTN_SLOT_MIKO, 24);
    ptn_new(PTN_SLOT_BG_HUD, 26);
    unsafe {
        Shots = CShots::new();
        player_left = PLAYER_LEFT_START;
        player_invincible = false;
        player_is_hit = false;
        input_lr = INPUT_NONE;
        input_shot = false;
        input_strike = false;
        orb_cur_left = 0;
        orb_cur_top = 0;
    }
    player_reset();
}

fn update() {
    player_unput_update_render(true);
}

fn left() -> i16 {
    unsafe { player_left }
}

#[test]
fn walking_is_clamped_to_the_playfield() {
    fresh();
    unsafe { input_lr = INPUT_RIGHT };
    for _ in 0..3 {
        update();
    }
    assert_eq!(left(), PLAYER_LEFT_START + 12);
    unsafe { input_lr = INPUT_LEFT };
    for _ in 0..100 {
        update();
    }
    assert_eq!(left(), 0);
}

#[test]
fn shooting_adds_one_shot_and_releases_the_button() {
    fresh();
    unsafe { input_shot = true };
    update();
    update();
    assert_eq!(unsafe { (Shots.moving[0], Shots.left[0]) }, (true, PLAYER_LEFT_START + 8));
    update();
    update();
    assert!(!unsafe { input_shot });
}

#[test]
fn sliding_lasts_13_frames() {
    fresh();
    unsafe {
        input_lr = INPUT_LEFT;
        input_strike = true;
    }
    update();
    assert!(unsafe { player_sliding });
    unsafe { input_strike = false };

    let mut frames = 0;
    while unsafe { player_sliding } && frames < 100 {
        update();
        frames += 1;
    }
    assert_eq!(frames, 13);
    assert_eq!(left(), PLAYER_LEFT_START - 4 - (13 * 6));
}

#[test]
fn orb_is_repelled_or_hits() {
    fresh();
    unsafe {
        orb_cur_left = PLAYER_LEFT_START - 10;
        orb_cur_top = player_top;
    }
    orb_player_hittest(1);
    assert!(unsafe { orb_velocity_x == OVX_4_LEFT });
    assert!(unsafe { orb_force } == -13.0);
    assert!(!unsafe { player_is_hit });

    orb_player_hittest(OR_NONE);
    assert!(unsafe { player_is_hit });
}

#[test]
fn miss_animation_refills_bombs_and_slows_pellets() {
    fresh();
    unsafe {
        player_left = 100;
        rem_bombs = 1;
        resident.pellet_speed = 0;
    }
    player_miss_animate_and_update();
    // ZUN quirk: integer division stops short of the start position
    assert_eq!(left(), 300);
    assert_eq!(unsafe { rem_bombs }, 2);
    assert_eq!(unsafe { resident.pellet_speed }, -2);
}

#[test]
fn animation_sprites_are_blitted_clipped_and_unblitted() {
    machine_reset();
    graph_accesspage_func(0);
    let plane = vec![0xFFu8; 6 * 48];
    let anim = CPlayerAnim {
        images: vec![bos_image_t {
            planes: Planar { B: plane.clone(), R: plane.clone(), G: plane.clone(), E: plane.clone() },
            alpha: plane,
        }],
        vram_w: 6,
        h: 48,
    };
    let color = |x: usize, y: usize| machine().pixel(0, x, y);

    anim.put_0_8(96, 100, 0);
    assert_eq!((color(95, 100), color(96, 100), color(143, 147), color(144, 100)), (0, 15, 15, 0));

    anim.unput_and_put_overlapped_8(104, 100, 96, 100, 0, 0);
    assert_eq!((color(96, 100), color(104, 100), color(151, 147)), (0, 15, 15));

    anim.unput_8(104, 100, 0);
    assert_eq!((color(104, 100), color(151, 147)), (0, 0));

    anim.put_0_8(624, 10, 0);
    assert_eq!((color(639, 10), color(0, 10), color(0, 11)), (15, 0, 0));
}
