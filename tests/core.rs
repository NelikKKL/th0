//! Headless tests for th01/core, the resident structure, the text layer and
//! the sound stub.

use std::panic::{catch_unwind, AssertUnwindSafe};
use th01_web::host;
use th01_web::libs::master_lib::resdata::*;
use th01_web::pc98::*;
use th01_web::platform::x86real::pc98::machine::*;
use th01_web::shiftjis::sjis;
use th01_web::th01::core::initexit::*;
use th01_web::th01::core::resstuff::*;
use th01_web::th01::hardware::graph::*;
use th01_web::th01::hardware::text::*;
use th01_web::th01::hardware::vsync::vsync_initialized;
use th01_web::th01::hardware::ztext::*;
use th01_web::th01::resident::*;
use th01_web::th01::snd::mdrv2::*;

fn reboot() {
    host::resdata_clear();
    machine_reset();
    unsafe {
        resident = resident_t::new();
        resident_exists = false;
    }
}

/// A new process: the resident structure of the previous one is gone, only
/// the host's resident data remains.
fn new_process() {
    unsafe {
        resident = resident_t::new();
        resident_exists = false;
    }
    machine_reset();
}

fn sample() -> resident_t {
    let mut r = resident_t::new();
    r.rank = 2;
    r.bgm_mode = BGM_MODE_MDRV2;
    r.rem_bombs = 3;
    r.credit_lives_extra = 1;
    r.end_flag = ES_JIGOKU;
    r.route = 1;
    r.rem_lives = 4;
    r.snd_need_init = 1;
    r.debug_mode = 3;
    r.pellet_speed = -15;
    r.rand = 0xDEADBEEF;
    r.score = -5;
    r.continues_total = 7;
    r.continues_per_scene = [1, 2, 3, 4];
    r.bonus_per_stage = [100, 200, 300, 400];
    r.stage_id = 12;
    r.hiscore = 123456;
    r.score_highest = 98765;
    r.point_value = 4321;
    r
}

#[test]
fn resident_structure_roundtrips() {
    let r = sample();
    assert_eq!(resident_t::from_bytes(&r.to_bytes()), Some(r));
    assert_eq!(resident_t::from_bytes(&r.to_bytes()[..10]), None);
}

#[test]
fn resident_data_survives_a_new_process() {
    reboot();
    let (mut rank_, mut bgm, mut bombs, mut lives, mut rand_, mut conts, mut stage) = (0i8, 0i16, 0i8, 0i8, 0u32, 0i32, 0i16);
    assert_eq!(resident_stuff_get(&mut rank_, &mut bgm, &mut bombs, &mut lives, &mut rand_, &mut conts, &mut stage), 1);

    resident_create_and_stuff_set(2, BGM_MODE_MDRV2, 3, 1, 0x1234);
    unsafe {
        resident.score = 555;
        resident.stage_id = 7;
        resident.continues_total = 2;
    }
    resident_save();

    new_process();
    assert_eq!(resident_stuff_get(&mut rank_, &mut bgm, &mut bombs, &mut lives, &mut rand_, &mut conts, &mut stage), 0);
    assert_eq!((rank_, bgm, bombs, lives, rand_, conts, stage), (2, BGM_MODE_MDRV2, 3, 1, 0x1234, 2, 7));
    unsafe {
        assert_eq!(resident.score, 555);
    }

    // Creating it again keeps stage_id and continues_total, resets the score
    resident_create_and_stuff_set(1, BGM_MODE_OFF, 5, 0, 99);
    unsafe {
        assert_eq!((resident.stage_id, resident.continues_total, resident.score), (7, 2, 0));
        assert_eq!(resident.rank, 1);
    }

    resident_free();
    new_process();
    assert_eq!(resident_stuff_get(&mut rank_, &mut bgm, &mut bombs, &mut lives, &mut rand_, &mut conts, &mut stage), 1);
}

#[test]
fn execl_saves_the_resident_structure_and_unwinds() {
    reboot();
    unsafe {
        resident = sample();
        resident_exists = true;
    }
    let r = catch_unwind(AssertUnwindSafe(|| execl("op")));
    let payload = r.err().expect("execl() never returns");
    assert_eq!(payload.downcast_ref::<host::ExecRequest>().map(|e| e.0.as_str()), Some("op"));
    assert_eq!(host::last_exec().as_deref(), Some("op"));

    new_process();
    assert!(resident_load());
    unsafe {
        assert_eq!(resident, sample());
    }
}

#[test]
fn game_init_and_exit() {
    reboot();
    game_init();
    let m = machine();
    assert!(m.graph_shown && m.text_shown);
    assert!(unsafe { vsync_initialized });
    assert!(resdata_exist(RESPAL_ID).is_some(), "resident palette created");
    assert_eq!(m.pal_hw[7], [15, 15, 15]);

    game_init(); // second call does nothing
    game_exit();
    let m = machine();
    assert!(!unsafe { vsync_initialized });
    assert!(resdata_exist(RESPAL_ID).is_none(), "resident palette freed");
    for c in 0..COLOR_COUNT {
        assert_eq!(m.pal_hw[c], [0, 0, 0], "faded out");
    }

    // game_switch_binary() keeps the resident palette and structure
    reboot();
    game_init();
    unsafe {
        resident = sample();
        resident_exists = true;
    }
    game_switch_binary();
    assert!(resdata_exist(RESPAL_ID).is_some());
    new_process();
    assert!(resident_load());
    game_exit(); // already switched: nothing happens
}

#[test]
fn resident_palette_roundtrip() {
    reboot();
    assert_eq!(z_respal_get_show(), 1);
    assert_eq!(z_respal_set(), 1);
    z_palette_set_show(3, 1, 2, 3);
    respal_create();
    z_palette_set_show(3, 9, 9, 9);
    assert_eq!(z_respal_get_show(), 0);
    unsafe {
        assert_eq!(z_Palettes[3], RGB4 { r: 1, g: 2, b: 3 });
    }
    z_palette_set_show(3, 4, 5, 6);
    assert_eq!(z_respal_set(), 0);
    z_palette_set_show(3, 0, 0, 0);
    assert_eq!(z_respal_get_show(), 0);
    assert_eq!(machine().pal_hw[3], [4, 5, 6]);
    z_palette_set_show(3, 0, 15, 15); // restore the default (cyan)
    respal_free();
}

fn cell(x: usize, y: usize) -> (u8, u8, u8) {
    let m = machine();
    let i = (y * TRAM_W + x) * 2;
    (m.tram_jis[i], m.tram_jis[i + 1], m.tram_atrb[i])
}

#[test]
fn text_ram_writes_and_the_console() {
    reboot();
    z_text_putsa(0, 0, Z_ATRB_WHITE, b"AB");
    assert_eq!(cell(0, 0), (b'A', 0, 0xE1));
    assert_eq!(cell(1, 0), (b'B', 0, 0xE1));

    z_text_putsa(2, 0, Z_ATRB_RED, &sjis("あ"));
    assert_eq!(cell(2, 0), (0x04, 0x22, 0x41));
    assert_eq!(cell(3, 0), (0x84, 0x22, 0x41));

    z_text_vputsa(5, 1, Z_ATRB_GREEN | Z_ATRB_UNDERLINE, &format!("{:02}", 7));
    assert_eq!(cell(5, 1), (b'0', 0, 0x01 + 0x80 + 0x08));
    assert_eq!(cell(6, 1).0, b'7');

    z_text_clear();
    assert_eq!(cell(0, 0), (0x20, 0, 0xE1));

    z_text_print(b"\x1B[5;10Hhi");
    assert_eq!(cell(9, 4).0, b'h');
    assert_eq!(cell(10, 4).0, b'i');
    z_text_print(b"\x1B[31mX\x1B[0mY\r\nZ");
    assert_eq!(cell(11, 4), (b'X', 0, 0x41));
    assert_eq!(cell(12, 4), (b'Y', 0, 0xE1));
    assert_eq!(cell(0, 5).0, b'Z');

    z_text_print(&sjis("漢"));
    let (b0, b1, _) = cell(1, 5);
    assert_eq!((b0 & 0x80, b1 != 0), (0, true));
    assert_eq!(cell(2, 5).0, b0 | 0x80);

    text_fill_black();
    assert_eq!(cell(79, 24).2, 0x05, "opaque black = reverse video in black");
    text_clear_sloppy();
    assert_eq!(cell(0, 0), (0x20, 0, 0xE1));
    assert_eq!(cell(79, 24), (0x20, 0, 0xE1));
    assert_eq!(cell(10, 4), (0x20, 0, 0xE1));
}

#[test]
fn text_layer_is_drawn_over_the_graphics() {
    reboot();
    z_text_show();
    z_text_putsa(0, 0, Z_ATRB_WHITE, b"A");
    z_text_putsa(1, 0, Z_ATRB_WHITE | Z_ATRB_REVERSE, b" ");
    let m = machine();
    m.render();
    let white = 0xFFFF_FFFFu32;
    let black = 0xFF00_0000u32;
    let cell0 = (0..16).flat_map(|y| (0..8).map(move |x| (x, y))).filter(|&(x, y)| m.fb[y * 640 + x] == white).count();
    assert!(cell0 > 10 && cell0 < 100, "{cell0}");
    assert_eq!(m.fb[0], black, "the transparent part of the cell shows the graphics");
    let cell1 = (0..16).flat_map(|y| (8..16).map(move |x| (x, y))).filter(|&(x, y)| m.fb[y * 640 + x] == white).count();
    assert_eq!(cell1, 128, "reverse space is a solid block");
    assert_eq!(m.fb[16], black);

    z_text_hide();
    machine().render();
    assert_eq!(machine().fb[8], black);
}

#[test]
fn mdrv2_stub_keeps_the_game_running() {
    assert!(mdrv2_resident());
    assert_eq!(mdrv2_enable_if_board_installed(), 1);
    mdrv2_bgm_load("missing.mdt");
    mdrv2_se_load("missing.mde");
    mdrv2_bgm_play();
    mdrv2_se_play(3);
    mdrv2_bgm_fade_out_nonblock();
    mdrv2_bgm_stop();
}
