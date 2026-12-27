//! Headless tests for the high score table (th01/hiscore/), without any game
//! files.

use th01_web::host;
use th01_web::platform::x86real::pc98::keyboard::*;
use th01_web::platform::x86real::pc98::machine::*;
use th01_web::th01::hardware::input_mf::input_up;
use th01_web::th01::hardware::vsync::vsync_init;
use th01_web::th01::hiscore::regist::*;
use th01_web::th01::hiscore::scorelod::*;
use th01_web::th01::main::hiscore::hiscore_load;
use th01_web::th01::rank::RANK_NORMAL;
use th01_web::th01::resident::{rank, resident};
use th01_web::th01::shiftjis::scoredat::*;

const FN: &str = "REYHINO.DAT";
const DEFAULT_NAME: [u8; 16] = SCOREDAT_NAME_DEFAULT;

/// (tick, key group, held mask)
static mut SCRIPT: Vec<(u32, usize, u8)> = Vec::new();

fn hook(tick: u32) {
    assert!(tick < 3000, "the menu never returned");
    unsafe {
        for &(t, group, mask) in SCRIPT.iter() {
            if t == tick {
                host::test_set_keys(group, mask);
            }
        }
    }
}

const SHOT: (usize, i16) = (5, K5_Z);
const ENTER: (usize, i16) = (3, K3_RETURN);
const RIGHT: (usize, i16) = (7, K7_ARROW_RIGHT);

/// A key held for 3 ticks, starting at `tick`
fn tap(script: &mut Vec<(u32, usize, u8)>, tick: u32, key: (usize, i16)) {
    script.push((tick, key.0, key.1 as u8));
    script.push((tick + 3, key.0, 0));
}

fn fresh() {
    // Real score files in assets/ must not influence the tests.
    std::env::set_var("TH01_ASSETS", "no-such-directory");
    host::test_clear_saved_files();
    host::test_set_tick_hook(None);
    for g in 0..15 {
        host::test_set_keys(g, 0);
    }
    machine_reset();
    vsync_init();
    unsafe {
        rank = RANK_NORMAL as i8;
        scoredat_name_default = SCOREDAT_NAME_DEFAULT;
    }
}

fn run_menu(score: i32, script: Vec<(u32, usize, u8)>) {
    unsafe { SCRIPT = script };
    host::test_set_tick_hook(Some(hook));
    regist_menu(score, 3, &SCOREDAT_ROUTE_MAKAI);
    host::test_set_tick_hook(None);
    for g in 0..15 {
        host::test_set_keys(g, 0);
    }
}

fn saved() -> Vec<u8> {
    host::test_saved_file(FN).expect("score file was saved")
}

fn name(f: &[u8], place: usize) -> Vec<u8> {
    let o = 7 + (place * 16);
    f[o..o + 16].iter().map(|b| scoredat_name_byte_decode(*b)).collect()
}

fn score(f: &[u8], place: usize) -> i32 {
    let o = 7 + 160 + (place * 4);
    i32::from_le_bytes([f[o], f[o + 1], f[o + 2], f[o + 3]])
}

fn stage(f: &[u8], place: usize) -> i16 {
    let o = 7 + 160 + 40 + (place * 2);
    i16::from_le_bytes([f[o], f[o + 1]])
}

fn route(f: &[u8], place: usize) -> [u8; 2] {
    let o = 7 + 160 + 40 + 20 + (place * 2);
    [f[o], f[o + 1]]
}

#[test]
fn missing_score_file_is_recreated_with_defaults() {
    fresh();
    hiscore_load();
    assert_eq!(unsafe { resident.hiscore }, 1000);

    let f = saved();
    assert_eq!(f.len(), 247);
    assert_eq!(&f[..7], b"HISCORE");
    for place in 0..10 {
        assert_eq!(name(&f, place), DEFAULT_NAME);
        assert_eq!(score(&f, place), 1000 - (place as i32 * 100));
        assert_eq!(stage(&f, place), 10 - place as i16);
        assert_eq!(route(&f, place), SCOREDAT_ROUTE_NONE);
    }
}

#[test]
fn score_file_with_the_wrong_magic_fails_to_load() {
    fresh();
    host::file_save(FN, b"NOTASCOREFILE");
    assert_eq!(scoredat_load(), 1);
}

#[test]
fn new_high_score_is_entered_and_saved() {
    fresh();
    let mut s = Vec::new();
    tap(&mut s, 40, SHOT); // ａ
    tap(&mut s, 60, RIGHT);
    tap(&mut s, 80, SHOT); // ｂ
    tap(&mut s, 100, ENTER);
    run_menu(5000, s);

    let f = saved();
    let mut expected = [b' '; 16];
    expected[..4].copy_from_slice(&[0x82, 0x81, 0x82, 0x82]);
    assert_eq!(name(&f, 0), expected);
    assert_eq!((score(&f, 0), stage(&f, 0), route(&f, 0)), (5000, 3, SCOREDAT_ROUTE_MAKAI));
    // Everyone else moved down by one place
    assert_eq!(name(&f, 1), DEFAULT_NAME);
    assert_eq!((score(&f, 1), stage(&f, 1)), (1000, 10));
    assert_eq!((score(&f, 9), stage(&f, 9)), (200, 2));

    // The name is visible in the first table row
    let m = machine();
    let dots = (64..80).any(|y| (144..272).any(|x| m.pixel(0, x, y) == 3));
    assert!(dots);
}

#[test]
fn low_score_only_shows_the_table() {
    fresh();
    let mut s = Vec::new();
    tap(&mut s, 40, SHOT);
    run_menu(50, s);

    let f = saved();
    assert_eq!((score(&f, 0), score(&f, 9)), (1000, 100));
    assert_eq!(name(&f, 9), DEFAULT_NAME);
}

#[test]
fn alphabet_cursor_wraps_around() {
    fresh();
    let mut entered_name = [0u8; 17];
    let mut cursor = 0;
    let (mut left, mut top) = (32, 240);
    unsafe { input_up = true };
    let ret = regist_on_input(&mut left, &mut top, &mut entered_name, &mut cursor);
    assert_eq!((ret, left, top), (RI_REGULAR, 32, 360));
}
