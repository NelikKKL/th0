//! Headless tests for the boss framework and SinGyoku.

use th01_web::pc98::*;
use th01_web::platform::x86real::pc98::machine::*;
use th01_web::th01::formats::ptn::ptn_new;
use th01_web::th01::hardware::graph::{graph_accesspage_func, z_Palettes};
use th01_web::th01::hardware::vsync::vsync_init;
use th01_web::th01::main::boss::b05::{singyoku_main, singyoku_setup};
use th01_web::th01::main::boss::boss::boss_nop;
use th01_web::th01::main::boss::defeat::boss_defeat_animate;
use th01_web::th01::main::boss::entity_a::*;
use th01_web::th01::main::boss::hit::boss_hit_update_and_render;
use th01_web::th01::main::bullet::pellet::{CPellets, Pellets};
use th01_web::th01::main::player::orb::*;
use th01_web::th01::main::player::player::{player_invincible, player_left};
use th01_web::th01::main::player::shot::{CShots, Shots};
use th01_web::th01::main_01::{bomb_damaging, stage_cleared, test_damage};
use th01_web::th01::resident::{rank, rem_lives, resident, score};
use th01_web::th01::sprites::main_ptn::{PTN_SLOT_BG_HUD, PTN_SLOT_MIKO, PTN_SLOT_STG};

fn fresh() {
    machine_reset();
    vsync_init();
    graph_accesspage_func(0);
    ptn_new(PTN_SLOT_STG, 40);
    ptn_new(PTN_SLOT_MIKO, 24);
    ptn_new(PTN_SLOT_BG_HUD, 26);
    unsafe {
        Pellets = CPellets::new();
        Shots = CShots::new();
        rank = 1;
        resident.pellet_speed = 0;
        rem_lives = 4;
        score = 0;
        bomb_damaging = false;
        test_damage = false;
        stage_cleared = false;
        player_left = 304;
        player_invincible = true;
        orb_prev_left = 0;
        orb_prev_top = 0;
    }
}

#[test]
fn entity_is_blitted_unblitted_and_hit() {
    fresh();
    let words = 2 * 8;
    unsafe {
        bos_entity_images[3] = vec![
            bos_word_image_t {
                planes: [0; 4].map(|_| vec![0xFFFF; words]),
                alpha: vec![0; words],
            },
            bos_word_image_t {
                planes: [0; 4].map(|_| vec![0; words]),
                alpha: vec![0xFFFF; words],
            },
        ];
    }
    let mut ent = CBossEntity::new();
    ent.vram_w = 4;
    ent.h = 8;
    ent.bos_image_count = 2;
    ent.bos_slot = 3;
    let color = |x: usize, y: usize| machine().pixel(0, x, y);

    ent.put_8_at(64, 100, 0);
    assert_eq!((color(64, 100), color(95, 107), color(96, 100), color(64, 108)), (15, 15, 0, 0));
    ent.unput_and_put_8(64, 100, 1);
    assert_eq!((color(64, 100), color(95, 107)), (0, 0));

    ent.pos_set(272, 96, 32);
    ent.hitbox_orb_set(8, 8, 88, 88);
    assert!(!ent.hittest_orb());
    unsafe {
        orb_prev_left = 304;
        orb_prev_top = 128;
    }
    assert!(ent.hittest_orb());
}

#[test]
fn hits_cost_hp_and_make_the_boss_invincible() {
    fresh();
    let (mut frame, mut invincible, mut hp) = (0i16, false, 8i16);
    let mut hit = |frame: &mut i16, invincible: &mut bool, colliding: bool| {
        boss_hit_update_and_render(
            frame, invincible, &mut hp, &[13], 3000, boss_nop, colliding, (0, 0, 0, 0),
        );
        hp
    };
    unsafe { orb_velocity_x = OVX_4_LEFT };

    assert_eq!(hit(&mut frame, &mut invincible, true), 7);
    assert!(invincible);
    assert_eq!(unsafe { score }, 3000);
    assert!(unsafe { orb_velocity_x == OVX_4_RIGHT });

    frame = 2;
    assert_eq!(hit(&mut frame, &mut invincible, true), 7, "still invincible");
    assert!(unsafe { z_Palettes.colors[13] == RGB4 { r: 15, g: 15, b: 15 } });

    frame = 41;
    hit(&mut frame, &mut invincible, false);
    assert_eq!((frame, invincible), (0, false));
}

#[test]
fn singyoku_sprays_pellets_after_the_entrance() {
    fresh();
    singyoku_setup();
    singyoku_main(); // entrance
    for _ in 0..160 {
        singyoku_main();
    }
    // 15 pellets on Normal
    assert_eq!(unsafe { Pellets.alive_count_excluding_cloud_pellets_after_reset }, 15);
}

#[test]
fn defeat_animation_clears_the_stage() {
    fresh();
    unsafe { orb_cur_top = 200 };
    boss_defeat_animate();
    assert!(unsafe { stage_cleared });
}
