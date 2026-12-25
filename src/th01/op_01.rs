//! Port of th01/op_01.cpp: code segment #1 of TH01's OP.EXE (title screen,
//! main menu, option menu and music test).
//!
//! Command line arguments of the original: `s`, `t`, `d` select a debug mode
//! (see `start_game()`). In the browser, `op_main()` runs without arguments.

use crate::libs::borlandc::dos::delay;
use crate::libs::master_lib::file::*;
use crate::libs::master_lib::key::*;
use crate::libs::master_lib::random::*;
use crate::pc98::*;
use crate::planar::*;
use crate::platform::x86real::pc98::keyboard::*;
use crate::platform::x86real::pc98::machine::{peek, peekb, poke, pokeb};
use crate::shiftjis::sjis;
use crate::th01::common::*;
use crate::th01::core::initexit::*;
use crate::th01::core::resstuff::*;
use crate::th01::formats::cfg::*;
use crate::th01::formats::grp::*;
use crate::th01::hardware::egcrect::*;
use crate::th01::hardware::frmdelay::frame_delay;
use crate::th01::hardware::graph::*;
use crate::th01::hardware::grp_text::graph_printf_fx;
use crate::th01::hardware::grppsafx::*;
use crate::th01::hardware::ztext::z_text_print;
use crate::th01::main::bullet::pellet_s::to_pellet_speed;
use crate::th01::rank::*;
use crate::th01::resident::*;
use crate::th01::shiftjis::fns::*;
use crate::th01::snd::mdrv2::*;

// Shift-JIS text of th01/shiftjis/op.hpp and debug.hpp (UTF-8 here)
// ------------------------------------------------------------------

pub const HIT_KEY: &str = " ＨＩＴ　ＫＥＹ";

pub const MAIN_CHOICES: [&str; 4] = ["   ＳＴＡＲＴ   ", "ＣＯＮＴＩＮＵＥ", "　ＯＰＴＩＯＮ　", "　　ＱＵＩＴ　　"];

pub const MAIN_CHOICE_W: pixel_t = 9 * GLYPH_FULL_W;

pub const OPTION_CHOICES: [&str; 5] = [
    "　ＲＡＮＫ　 ",
    " ＭＵＳＩＣ  ",
    "ＰＬＡＹＥＲ ",
    "Ｍ．ＴＥＳＴ ",
    "　ＱＵＩＴ　 ",
];

pub const MUSIC_CHOICES: [&str; 2] = ["ＭＵＳＩＣ　Ｎｏ．", "　　Ｑｕｉｔ      "];

pub const MUSIC_TITLES: [&str; 15] = [
    "    A Sacret Lot",
    "      風の神社     ",
    "     永遠の巫女    ",
    "  Highly Responsive",
    "     東方怪奇談    ",
    "  Oriental Magician",
    "　  破邪の小太刀　 ",
    " The Legend of KAGE",
    "Positive and Negative",
    "　　  天使伝説　　 ",
    "　　　  魔鏡　　　 ",
    "いざ倒れ逝くその時まで",
    "　　死なばもろとも　　",
    "　　  星幽剣士",
    "　　　アイリス",
];

pub const GOODBYE: &str = "おつかれさまでした！！\n";
pub const ERROR_RESIDENT_INVALID: &str = "バッチファイルから起動してよ";

// Redundant copies of resident structure fields to static data
// ------------------------------------------------------------
// (`frame_rand` is in resident.rs)

// Unused. The only thing on the main menu with this color is the "1996 ZUN"
// text at the bottom... probably part of an effect that we never got to see.
pub fn snap_col_4() {
    let mut columns: Vec<Vec<dots8_t>> = (0..ROW_SIZE).map(|_| vec![0; RES_Y as usize]).collect();

    grcg_setcolor_tcr(4);
    graph_accesspage_func(1);

    for x in 0..ROW_SIZE {
        let mut y: usize = 0;
        let mut vram_offset: vram_offset_t = x as vram_offset_t;
        while y < RES_Y as usize {
            columns[x][y] = vram_chunk::<u8>(PL_B, vram_offset);
            y += 1;
            vram_offset = vram_offset.wrapping_add(ROW_SIZE as i16);
        }
    }

    grcg_off_func();
    graph_accesspage_func(0);
}

/// REIIDEN.CFG loading and saving
/// ------------------------------

pub static mut opts: cfg_options_t = cfg_options_t {
    rank: CFG_RANK_DEFAULT as i8,
    bgm_mode: CFG_BGM_MODE_DEFAULT as i8,
    credit_bombs: CFG_CREDIT_BOMBS_DEFAULT,
    credit_lives_extra: CFG_CREDIT_LIVES_EXTRA_DEFAULT,
};
pub static mut debug_mode: i8 = 0;

pub fn cfg_load() {
    let mut read_failure = false;
    let mut cfg_in = [0u8; CFG_SIZE];

    if !file_ropen(CFG_FN) {
        read_failure = true;
    }
    if !read_failure {
        file_read(&mut cfg_in);
        file_close();
        if &cfg_in[0..7] != CFG_ID {
            read_failure = true;
        }
    }
    unsafe {
        if !read_failure {
            opts.rank = cfg_in[7] as i8;
            opts.bgm_mode = cfg_in[8] as i8;
            opts.credit_bombs = cfg_in[9] as i8;
            opts.credit_lives_extra = cfg_in[10] as i8;
        } else {
            opts.rank = CFG_RANK_DEFAULT as i8;
            opts.bgm_mode = CFG_BGM_MODE_DEFAULT as i8;
            opts.credit_bombs = CFG_CREDIT_BOMBS_DEFAULT;
            opts.credit_lives_extra = CFG_CREDIT_LIVES_EXTRA_DEFAULT;
        }
    }
}

pub fn cfg_save() {
    let write_failure = !file_create(CFG_FN);
    if !write_failure {
        unsafe {
            file_write(CFG_ID);
            file_write(&[opts.rank as u8]);
            file_write(&[opts.bgm_mode as u8]);
            file_write(&[opts.credit_bombs as u8]);
            file_write(&[opts.credit_lives_extra as u8]);
        }
        file_close();
    }
}

/// Input
/// -----

pub const MID_MAIN: i8 = 0;
pub const MID_OPTION: i8 = 1;
pub const MID_MUSIC: i8 = 2;
pub const MID_UPDATE_BGM_MODE__DELAY__SWITCH_TO_MAIN: i8 = 3;
pub const MID_DELAY__SWITCH_TO_OPTION: i8 = 4;

const MAIN_CHOICE_COUNT: i16 = 4;
const OPTION_CHOICE_COUNT: i16 = 5;
const MUSIC_CHOICE_COUNT: i16 = 2;

// ZUN bloat: Worse versions of the same macros in `clamp.hpp`, replacing `++`
// and `--` with `+= 1` and `-= 1`.
fn ring_inc_one(val: &mut i8, ring_end: i16) {
    *val += 1;
    if (*val as i16) > ring_end {
        *val = 0;
    }
}

fn ring_dec_one(val: &mut i8, ring_end: i16) {
    *val -= 1;
    if *val < 0 {
        *val = ring_end as i8;
    }
}

/// `input_onchange_ring()`
fn input_onchange_ring(prev: &mut bool, cur_sensed: bool, ring_func: impl FnOnce()) {
    if cur_sensed {
        if !*prev {
            ring_func();
            *prev = true;
        }
    } else {
        *prev = false;
    }
}

pub static mut menu_sel: i8 = 0;
pub static mut input_left: i8 = 0; // ACTUAL TYPE: bool
pub static mut input_ok: bool = false;
pub static mut input_shot: bool = false;
pub static mut input_cancel: bool = false;

pub static mut menu_id: i8 = MID_MAIN; // ACTUAL TYPE: menu_id_t

pub static mut input_right: i8 = 0; // ACTUAL TYPE: bool
pub static mut quit: bool = false;
pub static mut unused_con_arg_0: i8 = 0;
pub static mut unused_con_arg_2: i8 = 0;

// ZUN bloat: Just call resident_free() in the one case it's actually needed.
pub static mut free_resident_structure_on_title_exit: i8 = 0; // ACTUAL TYPE: bool

pub static mut unused_con_arg_1: i32 = 0;

fn ok_shot_cancel_sense() {
    unsafe {
        input_ok = key_sense(3) & K3_RETURN != 0;
        input_shot = key_sense(5) & K5_Z != 0;
        input_cancel = key_sense(0) & K0_ESC != 0;
    }
}

pub fn main_input_sense() {
    static mut INPUT_PREV: [bool; 2] = [false; 2];
    unsafe {
        let out1 = key_sense(7);
        let mut out2 = key_sense(8);

        input_onchange_ring(
            &mut INPUT_PREV[0],
            (out1 & K7_ARROW_UP != 0) || (out2 & K8_NUM_8 != 0),
            || ring_dec_one(&mut menu_sel, MAIN_CHOICE_COUNT - 1),
        );

        out2 = key_sense(9);

        input_onchange_ring(
            &mut INPUT_PREV[1],
            (out1 & K7_ARROW_DOWN != 0) || (out2 & K9_NUM_2 != 0),
            || ring_inc_one(&mut menu_sel, MAIN_CHOICE_COUNT - 1),
        );

        ok_shot_cancel_sense();
    }
}

pub static mut option_choice_max: u8 = 3;

pub fn option_input_sense() {
    static mut INPUT_PREV: [bool; 2] = [false; 2];
    unsafe {
        let out1 = key_sense(7);
        let mut out2 = key_sense(8);

        input_onchange_ring(
            &mut INPUT_PREV[0],
            (out1 & K7_ARROW_UP != 0) || (out2 & K8_NUM_8 != 0),
            || ring_dec_one(&mut menu_sel, option_choice_max as i16),
        );
        input_left = ((out1 & K7_ARROW_LEFT != 0) || (out2 & K8_NUM_4 != 0)) as i8;

        out2 = key_sense(9);

        input_onchange_ring(
            &mut INPUT_PREV[1],
            (out1 & K7_ARROW_DOWN != 0) || (out2 & K9_NUM_2 != 0),
            || ring_inc_one(&mut menu_sel, option_choice_max as i16),
        );
        input_right = ((out1 & K7_ARROW_RIGHT != 0) || (out2 & K9_NUM_6 != 0)) as i8;

        ok_shot_cancel_sense();
    }
}
/// -----

pub fn whiteline_put(y: screen_y_t) {
    let mut vram_offset: vram_offset_t = vram_offset_shift(0, y);

    grcg_setcolor_rmw(15);
    let mut x: i16 = 0;
    while x < (ROW_SIZE / 4) as i16 {
        grcg_put::<u32>(vram_offset, 0xFFFF_FFFF);
        x += 1;
        vram_offset = vram_offset.wrapping_add(4);
    }
    grcg_off_func();
}

pub fn whitelines_animate() {
    let mut i: u16 = 0;
    let mut y1: screen_y_t = 0;
    let mut y2: screen_y_t = 0;
    let mut drawn_at = [false; RES_Y as usize];

    loop {
        let go_on = i < (RES_Y / 4) as u16;
        i += 1;
        if !go_on {
            break;
        }
        egc_copy_rect_1_to_0_16(0, y1, RES_X, 1);
        egc_copy_rect_1_to_0_16(0, y2, RES_X, 1);

        loop {
            y1 = irand() % RES_Y;
            if !drawn_at[y1 as usize] {
                break;
            }
        }
        drawn_at[y1 as usize] = true;

        loop {
            y2 = irand() % RES_Y;
            if !drawn_at[y2 as usize] {
                break;
            }
        }
        drawn_at[y2 as usize] = true;

        whiteline_put(y1);
        whiteline_put(y2);
        frame_delay(1);
    }
    graph_accesspage_func(1);
    graph_copy_accessed_page_to_other();
    graph_accesspage_func(0);
}

pub fn title_init() {
    mdrv2_bgm_load("reimu.mdt");
    mdrv2_bgm_play();
    graph_accesspage_func(1);
    grp_put_palette_show("REIIDEN2.grp");
    z_palette_black();
    graph_copy_accessed_page_to_other();
    grp_put("REIIDEN3.grp");
    graph_accesspage_func(0);
    z_palette_black_in();
    frame_delay(100);

    whitelines_animate();
}

pub fn title_window_put() {
    graph_accesspage_func(1);
    graph_copy_accessed_page_to_other();
    graph_accesspage_func(0);
    grp_put_colorkey("op_win.grp");
    graph_copy_accessed_page_to_other();
}

pub fn title_exit() {
    unsafe {
        if free_resident_structure_on_title_exit == 1 {
            resident_free();
        }
    }
    key_end();
}

// Starting the game
// -----------------

fn pellet_speed_default() -> pellet_speed_t {
    to_pellet_speed(-0.1)
}

pub fn start_game() {
    unsafe {
        cfg_save();
        resident_create_and_stuff_set(opts.rank, opts.bgm_mode as bgm_mode_t, opts.credit_bombs, opts.credit_lives_extra, frame_rand as i32);
        title_exit();
        mdrv2_bgm_fade_out_nonblock();
        game_switch_binary();

        // ZUN bug: Does not initialize [resident->debug_mode] if [debug_mode] is
        // 1, which happens when starting the game with `game s`. This mode is
        // supposed to just show the stage selection screen at the beginning of
        // REIIDEN.EXE, without enabling other debug features.
        // (See the original for the full story of why `game s` still works on
        // some systems.)
        if debug_mode == 2 {
            resident.debug_mode = DM_TEST as i8;
        } else if debug_mode == 3 {
            resident.debug_mode = DM_FULL as i8;
        } else if debug_mode == 0 {
            resident.debug_mode = DM_OFF as i8;
        }

        resident.route = ROUTE_MAKAI as i8;
        resident.stage_id = 0;
        resident.rem_lives = opts.credit_lives_extra + 2;
        resident.point_value = 0;

        for i in 0..(SCENE_COUNT as usize) {
            resident.continues_per_scene[i] = 0;
            resident.bonus_per_stage[i] = 0;
        }

        resident.score_highest = 0;
        resident.continues_total = 0;
        resident.end_flag = ES_NONE;
        resident.unused_1 = 0;
        resident.snd_need_init = 1;
        resident.pellet_speed = pellet_speed_default();

        execl(BINARY_MAIN);
    }
}

pub fn start_continue() {
    unsafe {
        cfg_save();
        resident_create_and_stuff_set(opts.rank, opts.bgm_mode as bgm_mode_t, opts.credit_bombs, opts.credit_lives_extra, frame_rand as i32);

        title_exit();
        mdrv2_bgm_fade_out_nonblock();
        game_switch_binary();

        resident.debug_mode = DM_OFF as i8;
        resident.snd_need_init = 1;
        resident.rem_lives = opts.credit_lives_extra + 2;
        resident.unused_1 = 0;
        resident.pellet_speed = pellet_speed_default();
        resident.point_value = 0;

        execl(BINARY_MAIN_CAPS);
    }
}
// -----------------

/// Main menu
/// ---------
/// Terminology: "Choice" = Top-level menu selection (not amount of values)

const COL_ACTIVE: vc2 = 15;
const COL_INACTIVE: vc2 = 5;
const FX: i16 = FX_WEIGHT_BLACK;

// Coordinates
// -----------

const MENU_LEFT: screen_x_t = 220;
const MENU_CENTER_X: screen_x_t = 316;
const MENU_CENTER_Y: screen_y_t = 316;
const MENU_W: pixel_t = 176;

const CHOICE_PADDED_H: pixel_t = 20;
const CHOICE_COUNT_MAX: i16 = 5;

const TRACK_COUNT: i16 = 15;

// ZUN bloat: Needed to circumvent 16-bit promotion in a single comparison.
fn track_count() -> i8 {
    TRACK_COUNT as i8
}

fn choice_top_0(choice_count: i16) -> i16 {
    MENU_CENTER_Y - ((choice_count * CHOICE_PADDED_H) / 2)
}

fn choice_top(choice: i16, choice_count: i16) -> i16 {
    choice_top_0(choice_count) + (choice * CHOICE_PADDED_H)
}

fn music_choice_top(choice: i16, choice_count: i16) -> i16 {
    choice_top_0(choice_count + 1) + (choice * (CHOICE_PADDED_H * 2))
}
// -----------

fn menu_unput(choice_count: i16) {
    egc_copy_rect_1_to_0_16(MENU_LEFT, choice_top_0(choice_count), MENU_W, choice_count * CHOICE_PADDED_H);
}

fn choice_put(left: screen_x_t, top: vram_y_t, col: vc2, str_: &str) {
    graph_printf_fx(left, top, (col as i16) | FX, str_);
}

fn choice_put_value(left: screen_x_t, top: vram_y_t, col: vc2, str_: &str, val: &str) {
    graph_printf_fx(left, top, (col as i16) | FX, &format!("{str_}{val}"));
}

pub fn title_hit_key_put(frame: i16) {
    let left: i16 = ((RES_X / 2) - GLYPH_FULL_W) - (shiftjis_w(HIT_KEY) / 2);
    let top: i16 = choice_top(0, 1);
    if (frame % 70) < 50 {
        graph_putsa_fx(left, top, FX_WEIGHT_BOLD | COL_ACTIVE as i16, &sjis(HIT_KEY));
    } else {
        egc_copy_rect_1_to_0_16_word_w(left, top, shiftjis_w(HIT_KEY), GLYPH_H);
    }
}

pub fn main_choice_unput_and_put(choice: i16, col: vc2) {
    let left: screen_x_t = MENU_CENTER_X - (MAIN_CHOICE_W / 2);
    let top: screen_y_t = choice_top(choice, MAIN_CHOICE_COUNT);

    // No unblitting necessary here, as only the colors change.
    graph_putsa_fx(left, top, (col as i16) | FX, &sjis(MAIN_CHOICES[choice as usize]));
}

pub fn option_choice_unput_and_put(choice: i16, col: vc2) {
    const START_LIVES: [&str; CFG_CREDIT_LIVES_EXTRA_MAX as usize] = ["   3  ", "   4  ", "   5  ", "   6  ", "   7  "];

    let left: screen_x_t = MENU_CENTER_X - (MENU_W / 2);
    let top: screen_y_t = choice_top(choice, OPTION_CHOICE_COUNT);

    egc_copy_rect_1_to_0_16(left, top, MENU_W, GLYPH_H);

    let c = OPTION_CHOICES[choice as usize];
    unsafe {
        if choice == 0 {
            choice_put_value(left, top, col, c, RANKS_CAPS_CENTERED[opts.rank as usize]);
        } else if choice == 1 {
            choice_put_value(left, top, col, c, BGM_MODES_CENTERED[opts.bgm_mode as usize]);
        } else if choice == 2 {
            choice_put_value(left, top, col, c, START_LIVES[opts.credit_lives_extra as usize]);
        } else if choice == 3 {
            choice_put(left, top, col, c);
        } else if choice == 4 {
            choice_put(left, top, col, c);
        }
    }
}

pub static mut music_sel: i8 = 0;

pub fn music_choice_unput_and_put(choice: i16, col: vc2) {
    let left: screen_x_t = MENU_CENTER_X - (MENU_W / 2);
    let top: screen_y_t = music_choice_top(choice, MUSIC_CHOICE_COUNT);

    egc_copy_rect_1_to_0_16(left, top, MENU_W, GLYPH_H);

    unsafe {
        if choice == 0 {
            // ZUN landmine: That's larger than the menu?
            egc_copy_rect_1_to_0_16(left, top + CHOICE_PADDED_H, MENU_W + GLYPH_FULL_W, GLYPH_H);
            graph_printf_fx(left, top, (col as i16) | FX, &format!("{}{:02}", MUSIC_CHOICES[choice as usize], music_sel));
            choice_put(left, top + CHOICE_PADDED_H, col, MUSIC_TITLES[music_sel as usize]);
        } else if choice == 1 {
            choice_put(left, top, col, MUSIC_CHOICES[choice as usize]);
        }
    }
}

/// `choice_render_if_changed()`
fn choice_render_if_changed(prev: &mut i16, cur: i16, unput_and_put_func: fn(i16, vc2)) {
    if cur != *prev {
        unput_and_put_func(*prev, COL_INACTIVE);
        unput_and_put_func(cur, COL_ACTIVE);
        *prev = cur;
    }
}

pub fn main_update_and_render() {
    static mut SEL_PREV: i16 = 99;
    static mut IN_THIS_MENU: bool = false;

    unsafe {
        if !IN_THIS_MENU {
            menu_unput(CHOICE_COUNT_MAX);
            main_choice_unput_and_put(0, COL_INACTIVE);
            main_choice_unput_and_put(1, COL_INACTIVE);
            main_choice_unput_and_put(2, COL_INACTIVE);
            main_choice_unput_and_put(3, COL_INACTIVE);

            main_choice_unput_and_put(menu_sel as i16, COL_ACTIVE);
            IN_THIS_MENU = true;
            SEL_PREV = menu_sel as i16;
        }
        choice_render_if_changed(&mut SEL_PREV, menu_sel as i16, main_choice_unput_and_put);

        if input_ok || input_shot {
            match menu_sel {
                0 => start_game(),
                1 => start_continue(),
                2 => {
                    menu_id = MID_OPTION;
                    IN_THIS_MENU = false;
                }
                3 => quit = true,
                _ => {}
            }
        }
        if input_cancel {
            quit = true;
        }
    }
}

/// `on_condition_if_not_locked_2()`
fn on_condition_if_not_locked_2(condition: bool, lock: &mut bool, func: impl FnOnce()) {
    if condition {
        if !*lock {
            func();
            *lock = true;
        }
    } else {
        *lock = false;
    }
}

pub fn option_update_and_render() {
    static mut IN_THIS_MENU: bool = false;
    static mut SEL_PREV: i16 = 0;
    static mut LEFT_LOCKED: bool = false;
    static mut RIGHT_LOCKED: bool = false;

    unsafe {
        if !IN_THIS_MENU {
            menu_sel = 0;
            SEL_PREV = 0;
            IN_THIS_MENU = true;
            option_choice_max = (OPTION_CHOICE_COUNT - 1) as u8;

            menu_unput(MAIN_CHOICE_COUNT.max(MUSIC_CHOICE_COUNT));
            option_choice_unput_and_put(0, COL_ACTIVE);

            option_choice_unput_and_put(1, COL_INACTIVE);
            option_choice_unput_and_put(2, COL_INACTIVE);
            option_choice_unput_and_put(3, COL_INACTIVE);
            option_choice_unput_and_put(4, COL_INACTIVE);
        }
        choice_render_if_changed(&mut SEL_PREV, menu_sel as i16, option_choice_unput_and_put);

        on_condition_if_not_locked_2(input_left == 1, &mut LEFT_LOCKED, || {
            match menu_sel {
                0 => {
                    // ring_dec_16
                    opts.rank -= 1;
                    if opts.rank < 0 {
                        opts.rank = RANK_LUNATIC as i8;
                    }
                }
                1 => {
                    opts.bgm_mode -= 1;
                    if opts.bgm_mode < 0 {
                        opts.bgm_mode = (BGM_MODE_COUNT - 1) as i8;
                    }
                }
                2 => {
                    opts.credit_lives_extra -= 1;
                    if opts.credit_lives_extra < 0 {
                        opts.credit_lives_extra = CFG_CREDIT_LIVES_EXTRA_MAX - 1;
                    }
                }
                _ => {}
            }
            option_choice_unput_and_put(menu_sel as i16, COL_ACTIVE);
        });

        on_condition_if_not_locked_2(input_right == 1, &mut RIGHT_LOCKED, || {
            match menu_sel {
                0 => {
                    // ring_inc
                    opts.rank += 1;
                    if opts.rank > RANK_LUNATIC as i8 {
                        opts.rank = 0;
                    }
                }
                1 => {
                    opts.bgm_mode += 1;
                    if opts.bgm_mode > (BGM_MODE_COUNT - 1) as i8 {
                        opts.bgm_mode = 0;
                    }
                }
                2 => {
                    opts.credit_lives_extra += 1;
                    if opts.credit_lives_extra > CFG_CREDIT_LIVES_EXTRA_MAX - 1 {
                        opts.credit_lives_extra = 0;
                    }
                }
                _ => {}
            }
            option_choice_unput_and_put(menu_sel as i16, COL_ACTIVE);
        });

        if ((input_ok || input_shot) && (menu_sel == 4)) || input_cancel {
            menu_id = MID_UPDATE_BGM_MODE__DELAY__SWITCH_TO_MAIN;
            IN_THIS_MENU = false;
            menu_sel = 2; // Option in the main menu
        }
        if (input_ok || input_shot) && (menu_sel == 3) {
            menu_id = MID_MUSIC;
            IN_THIS_MENU = false;
            menu_sel = 0; // Track selection in the Music Test
        }
    }
}

pub fn music_play_selected() {
    unsafe {
        mdrv2_bgm_stop();
        mdrv2_bgm_load(MUSIC_FILES[music_sel as usize]);
        mdrv2_bgm_play();
    }
}

pub fn music_update_and_render() {
    static mut IN_THIS_MENU: bool = false;
    static mut SEL_PREV: i16 = 0;
    static mut LEFT_LOCKED: bool = false;
    static mut RIGHT_LOCKED: bool = false;

    unsafe {
        if !IN_THIS_MENU {
            menu_sel = 0;
            SEL_PREV = 0;
            IN_THIS_MENU = true;

            // This is not a functional way of locking these keys...
            input_ok = false;
            input_shot = false;

            option_choice_max = (MUSIC_CHOICE_COUNT - 1) as u8;

            menu_unput(CHOICE_COUNT_MAX);
            music_choice_unput_and_put(0, COL_ACTIVE);
            music_choice_unput_and_put(1, COL_INACTIVE);
        }
        choice_render_if_changed(&mut SEL_PREV, menu_sel as i16, music_choice_unput_and_put);

        on_condition_if_not_locked_2(input_left == 1, &mut LEFT_LOCKED, || {
            if menu_sel == 0 {
                // ring_dec
                music_sel -= 1;
                if music_sel < 0 {
                    music_sel = (TRACK_COUNT - 1) as i8;
                }
            }
            music_choice_unput_and_put(menu_sel as i16, COL_ACTIVE);
        });

        on_condition_if_not_locked_2(input_right == 1, &mut RIGHT_LOCKED, || {
            if menu_sel == 0 {
                // ring_inc_ge
                music_sel += 1;
                if music_sel >= track_count() {
                    music_sel = 0;
                }
            }
            music_choice_unput_and_put(menu_sel as i16, COL_ACTIVE);
        });

        if ((input_ok || input_shot) && (menu_sel == 1)) || input_cancel {
            menu_id = MID_DELAY__SWITCH_TO_OPTION;
            IN_THIS_MENU = false;
            menu_sel = 3; // Music Test in the option menu
        }
        if (input_ok || input_shot) && (menu_sel == 0) {
            music_play_selected();
        }
    }
}

/// `main()` without command line arguments
pub fn main() {
    main_with_args(&[]);
}

/// `main()`. `argv` are the arguments after the program name.
pub fn main_with_args(argv: &[&str]) {
    let mut bgm_mode_cur: i16;
    let mut hit_key_frame: i16 = 0;

    if !mdrv2_resident() {
        z_text_print(&sjis(ERROR_RESIDENT_INVALID));
        return;
    }

    unsafe {
        unused_con_arg_0 = 0;
        unused_con_arg_1 = 0;
        unused_con_arg_2 = 0;

        if let Some(arg1) = argv.first() {
            let c = arg1.as_bytes().first().copied().unwrap_or(0);
            if c == b's' {
                debug_mode = 1;
            }
            if c == b't' {
                debug_mode = 2;
            }
            if c == b'd' {
                debug_mode = 3;
            }

            // ZUN landmine: The string could theoretically be less than 3
            // characters long.
            if arg1.as_bytes().starts_with(b"CON") {
                let atol = |s: Option<&&str>| s.and_then(|s| s.trim().parse::<i32>().ok()).unwrap_or(0);
                unused_con_arg_0 = atol(argv.get(1)) as i8;
                unused_con_arg_1 = atol(argv.get(2));
                unused_con_arg_2 = atol(argv.get(3)) as i8;
            }
        }

        // ZUN bug: Should be done conditionally based on resident_t::bgm_mode.
        // This is why you still get music during this binary despite disabling BGM
        // in the options.
        mdrv2_enable_if_board_installed();
        game_init();
        cfg_load();

        bgm_mode_cur = opts.bgm_mode as i16;

        // Initialize the PC-98 keyboard interface and clear the key buffer.
        key_buffer_clear();

        key_start();

        title_init();

        // Set the BIOS_FLAG to not beep when the keyboard buffer overflows, as
        // we're clearing and setting its length to 0 below… I guess?
        pokeb(0, 0x0500 /* BIOS_FLAG */, peekb(0, 0x0500) | 0x20);

        while key_sense_bios() == 0 {
            frame_delay(1);
            title_hit_key_put(hit_key_frame);
            hit_key_frame += 1;
        }

        title_window_put();

        // Since [frame_rand] is always 0 here, the white line animation always
        // looks identical.
        irand_init(frame_rand);

        while !quit {
            if menu_id == MID_MAIN {
                main_input_sense();
                main_update_and_render();
            } else if menu_id == MID_OPTION {
                option_input_sense();
                option_update_and_render();
            } else if menu_id == MID_MUSIC {
                option_input_sense();
                music_update_and_render();
            } else if menu_id == MID_UPDATE_BGM_MODE__DELAY__SWITCH_TO_MAIN {
                if opts.bgm_mode as i16 != bgm_mode_cur {
                    if opts.bgm_mode as i16 == BGM_MODE_OFF {
                        mdrv2_bgm_stop();
                    } else if opts.bgm_mode as i16 == BGM_MODE_MDRV2 {
                        mdrv2_bgm_stop();
                        mdrv2_bgm_load("reimu.mdt");
                        mdrv2_bgm_play();
                    }
                    bgm_mode_cur = opts.bgm_mode as i16;
                }

                // ZUN quirk: These delays are only here to prevent this menu from
                // being immediately entered again if the OK or Shot key isn't
                // immediately released on the next frame. This would need a
                // cross-menu locking approach to be solved properly.
                frame_delay(15);
                menu_id = MID_MAIN;
            } else if menu_id == MID_DELAY__SWITCH_TO_OPTION {
                // ZUN quirk: Same here.
                frame_delay(15);
                menu_id = MID_OPTION;
            }

            // Clear the PC-98 BIOS keyboard buffer… yeah, this is not a proper
            // way to handle cross-menu locking either.
            poke(0, 0x0526 /* KB_BUF_TAIL */, peek(0, 0x0524) /* KB_BUF_HEAD */);
            pokeb(0, 0x0528 /* KB_COUNT */, 0);

            frame_rand = frame_rand.wrapping_add(1);
            frame_delay(1);
        }
        cfg_save();
        free_resident_structure_on_title_exit = 1;
        mdrv2_bgm_stop();
        title_exit();

        graph_accesspage_func(1);
        z_graph_clear();
        graph_accesspage_func(0);
        z_graph_clear();

        game_exit();
        mdrv2_bgm_stop();
        z_text_print(&sjis(GOODBYE));
    }
}
