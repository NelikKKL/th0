//! Headless tests for th01/main/bonus.cpp, without any game files.

use th01_web::host;
use th01_web::platform::x86real::pc98::keyboard::*;
use th01_web::platform::x86real::pc98::machine::*;
use th01_web::th01::formats::pf::{arc_key, arc_load};
use th01_web::th01::formats::ptn::{ptn_new, PE_OK};
use th01_web::th01::hardware::graph::*;
use th01_web::th01::hardware::vsync::vsync_init;
use th01_web::th01::main::bonus::*;
use th01_web::th01::main::stage::timer::stage_timer;
use th01_web::th01::main_01::cardcombo_max;
use th01_web::th01::resident::{continues_total, rem_bombs, rem_lives, resident, score};
use th01_web::th01::sprites::main_ptn::*;

const KEY: u8 = 0x76;

/// Taps Z every 20 ticks, until the screen notices.
fn hook(tick: u32) {
    assert!(tick < 3000, "the screen never returned");
    host::test_set_keys(5, if (tick % 20) < 10 { K5_Z as u8 } else { 0 });
}

fn fresh() {
    std::env::set_var("TH01_ASSETS", "no-such-directory");
    host::test_clear_saved_files();
    host::test_set_tick_hook(None);
    for g in 0..15 {
        host::test_set_keys(g, 0);
    }
    machine_reset();
    vsync_init();
    graph_accesspage_func(0);
    assert_eq!(ptn_new(PTN_SLOT_STG, 40), PE_OK);
    assert_eq!(ptn_new(PTN_SLOT_BG_HUD, 26), PE_OK);
    unsafe {
        score = 0;
        score_bonus = 0;
        stage_timer = 1000;
        rem_lives = 4;
        rem_bombs = 1;
        continues_total = 2;
    }
}

fn pf_entry(name: &str, size: usize, offset: usize) -> Vec<u8> {
    let mut e = vec![0x20, 0x20, 3];
    let mut n = [0u8; 13];
    for (i, c) in name.bytes().enumerate() {
        n[i] = !c;
    }
    e.extend_from_slice(&n);
    for v in [size as i32, size as i32, offset as i32, 0] {
        e.extend_from_slice(&v.to_le_bytes());
    }
    e
}

/// An archive with a numb.ptn made of 13 blue images, covering all the TOTLE
/// numeral IDs.
fn load_numeral_archive() {
    let mut ptn = Vec::new();
    ptn.extend_from_slice(b"HPTN");
    ptn.push(1);
    ptn.push(13);
    ptn.extend_from_slice(&[0u8; 48]);
    for _ in 0..13 {
        ptn.push(0); // unused_zero
        for plane in [0xFFu8, 0, 0, 0] {
            ptn.extend_from_slice(&[plane; 32 * 4]);
        }
    }
    let mut arc = pf_entry("NUMB.PTN", ptn.len(), 2048);
    arc.resize(2048, 0);
    arc.extend(ptn.iter().map(|b| b ^ KEY));
    host::file_save("numb.arc", &arc);
    unsafe { arc_key = KEY };
    arc_load("numb.arc");
}

#[test]
fn stagebonus_adds_all_four_metrics() {
    fresh();
    unsafe { cardcombo_max = 5 };
    host::test_set_tick_hook(Some(hook));
    stagebonus_animate(3);
    host::test_set_tick_hook(None);

    // 10 × (1000 × 3 + 5 × 100 + (4 × 200 + 1 × 100) + (3 − 1) × 200)
    let total = 48000;
    unsafe {
        assert_eq!({ score }, total);
        assert_eq!({ score_bonus }, 0);
        assert_eq!(resident.bonus_per_stage[2], total as i32);
    }

    // The red title in the first row of the box
    let m = machine();
    assert!((80..96).any(|y| (64..336).any(|x| m.pixel(0, x, y) == 10)));
}

#[test]
fn totle_transfers_page_1_and_adds_all_four_metrics() {
    fresh();
    load_numeral_archive();
    unsafe { cardcombo_max = 3 };
    // Stands in for the missing CLEAR3.GRP
    graph_accesspage_func(1);
    z_grcg_boxfill(0, 0, 639, 399, 5);
    graph_accesspage_func(0);

    host::test_set_tick_hook(Some(hook));
    totle_animate(5);
    host::test_set_tick_hook(None);

    // 10 × (1000 × 5 + 3 × 200 + (4 × 500 + 1 × 200) + 5 × 1000)
    unsafe {
        assert_eq!({ score }, 128000);
        assert_eq!(resident.continues_per_scene[0], 2);
    }

    // Both row shift directions have moved all of page 1 onto page 0
    let m = machine();
    for (x, y) in [(0, 0), (639, 0), (0, 1), (639, 1), (0, 398), (639, 399), (400, 300)] {
        assert_eq!(m.pixel(0, x, y), 5, "({x}, {y})");
    }
}
