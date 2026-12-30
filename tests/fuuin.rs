//! Headless tests for FUUIN.EXE, without any game files.

use std::panic::catch_unwind;
use th01_web::host;
use th01_web::pc98::RGB4;
use th01_web::platform::x86real::pc98::keyboard::*;
use th01_web::platform::x86real::pc98::machine::*;
use th01_web::th01::end::end::verdict_skill;
use th01_web::th01::formats::img_data::grp_palette;
use th01_web::th01::fuuin_01;
use th01_web::th01::fuuin_04::grp_palette_settone;
use th01_web::th01::hardware::graph::z_Palettes;
use th01_web::th01::rank::RANK_NORMAL;
use th01_web::th01::resident::{
    continues_total, credit_lives_extra, end_flag, rank, resident, resident_exists, resident_load,
    resident_save, resident_t, score, score_highest, ES_JIGOKU, ES_NONE,
};

fn fresh() {
    std::env::set_var("TH01_ASSETS", "no-such-directory");
    host::test_clear_saved_files();
    host::test_set_tick_hook(None);
    for g in 0..15 {
        host::test_set_keys(g, 0);
    }
    machine_reset();
}

/// Taps Return every 40 ticks.
fn hook(tick: u32) {
    assert!(tick < 100000, "FUUIN.EXE never exited");
    host::test_set_keys(3, if (tick % 40) < 5 { K3_RETURN as u8 } else { 0 });
}

#[test]
fn settone_scales_the_grp_palette() {
    fresh();
    unsafe { grp_palette.colors[1] = RGB4 { r: 10, g: 5, b: 0 } };
    let at = |tone: i16| {
        grp_palette_settone(tone);
        let c = unsafe { z_Palettes.colors[1] };
        (c.r, c.g, c.b)
    };
    assert_eq!(at(0), (0, 0, 0));
    assert_eq!(at(100), (10, 5, 0));
    assert_eq!(at(150), (12, 10, 7));
    assert_eq!(at(200), (15, 15, 15));
}

#[test]
fn verdict_skill_adds_up_all_factors() {
    unsafe {
        score = 2500000;
        score_highest = 3000000;
        continues_total = 0;
        rank = RANK_NORMAL as i8;
        end_flag = ES_JIGOKU;
        credit_lives_extra = 0;
    }
    assert_eq!(verdict_skill(), 10 + 10 + 30 + 10 + 5 + 10);
}

/// The whole program: bad ending (one continue), verdict screen, name entry.
#[test]
fn clearing_jigoku_with_a_continue_saves_the_score() {
    fresh();
    unsafe {
        resident = resident_t::new();
        resident_exists = true;
        resident.end_flag = ES_JIGOKU;
        resident.rank = RANK_NORMAL as i8;
        resident.route = 1;
        resident.score = 500000;
        resident.score_highest = 500000;
        resident.continues_per_scene[0] = 1;
    }
    resident_save();

    host::test_set_tick_hook(Some(hook));
    let ended = catch_unwind(fuuin_01::main);
    host::test_set_tick_hook(None);

    let payload = ended.expect_err("FUUIN.EXE should exec() OP.EXE");
    let exec = payload.downcast_ref::<host::ExecRequest>().expect("panicked instead");
    assert_eq!(exec.0, "op");

    let f = host::test_saved_file("REYHINO.DAT").expect("score file was saved");
    let score_0 = i32::from_le_bytes([f[167], f[168], f[169], f[170]]);
    let stage_0 = i16::from_le_bytes([f[207], f[208]]);
    assert_eq!((score_0, stage_0), (500000, 60));
    assert_eq!([f[227], f[228]], [0x8A, 0xAE]); // 完

    assert!(resident_load());
    assert_eq!(unsafe { resident.end_flag }, ES_NONE);
}
