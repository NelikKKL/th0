//! Headless end-to-end tests of OP.EXE (th01/op_01.cpp): the original's
//! main loop runs with scripted key presses, without any game files.

use th01_web::host;
use th01_web::libs::master_lib::resdata::*;
use th01_web::platform::x86real::pc98::keyboard::*;
use th01_web::platform::x86real::pc98::machine::*;
use th01_web::th01::formats::cfg::*;
use th01_web::th01::op_01::*;
use th01_web::th01::resident::*;

/// (tick, key group, held mask); group 255 types a key instead.
static mut SCRIPT: Vec<(u32, usize, u8)> = Vec::new();

fn hook(tick: u32) {
    unsafe {
        for &(t, group, mask) in SCRIPT.iter() {
            if t == tick {
                if group == 255 {
                    host::test_press_key();
                } else {
                    host::test_set_keys(group, mask);
                }
            }
        }
    }
}

const ESC: (usize, u8) = (0, K0_ESC as u8);
const ENTER: (usize, u8) = (3, K3_RETURN as u8);
const DOWN: (usize, u8) = (7, K7_ARROW_DOWN as u8);
const RIGHT: (usize, u8) = (7, K7_ARROW_RIGHT as u8);

/// A key held for 3 ticks, starting at `tick`
fn tap(script: &mut Vec<(u32, usize, u8)>, tick: u32, key: (usize, u8)) {
    script.push((tick, key.0, key.1));
    script.push((tick + 3, key.0, 0));
}

fn run_op(script: Vec<(u32, usize, u8)>) {
    host::resdata_clear();
    host::test_clear_saved_files();
    machine_reset();
    unsafe {
        SCRIPT = script;
        quit = false;
        menu_id = MID_MAIN;
        menu_sel = 0;
        input_ok = false;
        input_shot = false;
        input_cancel = false;
        input_left = 0;
        input_right = 0;
        free_resident_structure_on_title_exit = 0;
        resident_exists = false;
    }
    for g in 0..15 {
        host::test_set_keys(g, 0);
    }
    host::test_set_tick_hook(Some(hook));
    th01_web::th01::op_01::main(); // (not `main()`: that would be the test harness)
    host::test_set_tick_hook(None);
    for g in 0..15 {
        host::test_set_keys(g, 0);
    }
}

fn saved_cfg() -> Vec<u8> {
    host::test_saved_file(CFG_FN).expect("REIIDEN.CFG was saved")
}

#[test]
fn cfg_defaults_and_roundtrip() {
    host::test_clear_saved_files();
    cfg_load();
    unsafe {
        assert_eq!(opts, cfg_options_t { rank: 1, bgm_mode: 1, credit_bombs: 1, credit_lives_extra: 2 });
        opts.rank = 3;
        opts.bgm_mode = 0;
        opts.credit_bombs = 4;
        opts.credit_lives_extra = 4;
    }
    cfg_save();
    assert_eq!(saved_cfg(), b"REIIDEN\x03\x00\x04\x04");

    unsafe {
        opts.rank = 0;
        opts.credit_lives_extra = 0;
    }
    cfg_load();
    unsafe {
        assert_eq!(opts, cfg_options_t { rank: 3, bgm_mode: 0, credit_bombs: 4, credit_lives_extra: 4 });
    }

    // A file with the wrong ID is ignored
    host::file_save(CFG_FN, b"NOTREII\x03\x00\x04\x04");
    cfg_load();
    unsafe {
        assert_eq!(opts.rank, 1);
    }
    // ...and so is a missing one
    host::test_clear_saved_files();
    unsafe { opts.rank = 2 };
    cfg_load();
    unsafe {
        assert_eq!(opts.rank, 1);
    }
}

#[test]
fn op_quits_with_escape_after_the_title_screen() {
    // The title screen takes ~220 ticks; a key press ends the "HIT KEY" wait.
    run_op(vec![(300, 255, 0), (301, ESC.0, ESC.1)]);

    assert_eq!(saved_cfg(), b"REIIDEN\x01\x01\x01\x02", "defaults are saved on exit");
    assert!(resdata_exist(RESPAL_ID).is_none(), "game_exit() frees the resident palette");

    // The goodbye message is printed to the text layer
    let m = machine();
    assert_ne!(m.tram_jis[0], 0x20);
    assert!(m.text_shown);
    unsafe {
        assert_eq!(menu_id, MID_MAIN);
    }
}

#[test]
fn op_menu_navigation_selects_quit() {
    let mut s = vec![(300, 255, 0)];
    tap(&mut s, 310, DOWN);
    tap(&mut s, 320, DOWN);
    tap(&mut s, 330, DOWN);
    tap(&mut s, 340, ENTER);
    run_op(s);

    unsafe {
        assert_eq!(menu_sel, 3, "QUIT was selected");
    }
    assert_eq!(saved_cfg(), b"REIIDEN\x01\x01\x01\x02");
}

#[test]
fn op_option_menu_changes_are_saved() {
    let mut s = vec![(300, 255, 0)];
    tap(&mut s, 310, DOWN);
    tap(&mut s, 320, DOWN); // OPTION
    tap(&mut s, 330, ENTER);
    tap(&mut s, 345, RIGHT); // RANK: NORMAL -> HARD
    s.push((365, ESC.0, ESC.1)); // back to the main menu, then quit
    run_op(s);

    assert_eq!(saved_cfg(), b"REIIDEN\x02\x01\x01\x02", "rank = HARD");
    unsafe {
        assert_eq!(opts.rank, 2);
    }
}

#[test]
fn op_start_game_switches_to_reiiden_with_the_resident_structure() {
    let mut s = vec![(300, 255, 0)];
    tap(&mut s, 310, ENTER); // START
    host::resdata_clear();

    let r = std::panic::catch_unwind(|| run_op(s));
    let payload = r.err().expect("start_game() ends in execl()");
    assert_eq!(payload.downcast_ref::<host::ExecRequest>().map(|e| e.0.as_str()), Some("reiiden"));

    // The next executable finds the structure through the host
    unsafe {
        resident = resident_t::new();
        resident_exists = false;
    }
    assert!(resident_load());
    unsafe {
        assert_eq!(resident.rank, 1);
        assert_eq!(resident.rem_lives, 4); // 2 extra + 2
        assert_eq!(resident.stage_id, 0);
        assert_eq!(resident.pellet_speed, -4);
        assert_eq!(resident.snd_need_init, 1);
        assert_eq!(resident.end_flag, ES_NONE);
    }
    assert_eq!(saved_cfg(), b"REIIDEN\x01\x01\x01\x02");
}
