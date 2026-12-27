//! Port of th01/main/bonus.hpp + bonus.cpp: the end-of-stage bonus screen, and
//! the end-of-scene "TOTLE" screen.
//!
//! The original waits for the Shot/OK key in a loop without any vsync. Here,
//! that loop calls `vsync_tick()`, as the screen would otherwise never be
//! presented.

use crate::libs::borlandc::dos::delay;
use crate::pc98::*;
use crate::planar::*;
use crate::platform::x86real::pc98::egc::{egc_off, egc_on};
use crate::shiftjis::sjis;
use crate::th01::common::STAGES_PER_SCENE;
use crate::th01::formats::grp::grp_put;
use crate::th01::formats::img_data::grp_palette;
use crate::th01::formats::ptn::{ptn_free, ptn_load};
use crate::th01::formats::ptn_data::PTN_W;
use crate::th01::formats::ptn_main::{ptn_put_8, ptn_put_quarter_8, ptn_sloppy_unput_before_alpha_put};
use crate::th01::hardware::egc_impl::egc_setup_copy;
use crate::th01::hardware::frmdelay::frame_delay;
use crate::th01::hardware::graph::*;
use crate::th01::hardware::grppsafx::*;
use crate::th01::hardware::input_mf::{input_ok, input_shot};
use crate::th01::hardware::vsync::vsync_tick;
use crate::th01::main::bullet::pellet::Pellets;
use crate::th01::main::extend::score_extend_update_and_render;
use crate::th01::main::hud::hud::hud_score_and_cardcombo_render;
use crate::th01::main::player::shot::Shots;
use crate::th01::main::stage::palette::stage_palette;
use crate::th01::main::stage::timer::stage_timer;
use crate::th01::main_01::{cardcombo_max, input_reset_sense, input_sense};
use crate::th01::resident::{continues_total, rem_bombs, rem_lives, resident, score};
use crate::th01::score::{score_t, uscore_t};
use crate::th01::shiftjis::bonus::*;
use crate::th01::shiftjis::fwnum::FULLWIDTH_NUMERALS_WITH_SPACE;
use crate::th01::snd::mdrv2::mdrv2_se_play;
use crate::th01::sprites::bonusbox::sSTAGEBONUS_BOX;
use crate::th01::sprites::main_ptn::*;
use crate::th01::v_colors::{V_BLACK, V_RED, V_WHITE};

// Coordinates
// -----------

// Stage bonus
const STAGEBONUS_PADDED_LEFT: screen_x_t = 32;
const STAGEBONUS_PADDED_TOP: screen_y_t = 40;
const STAGEBONUS_ROWS: i16 = 14;
const STAGEBONUS_PADDING_TOP: pixel_t = 40;
const STAGEBONUS_PADDED_H: pixel_t =
    STAGEBONUS_PADDING_TOP + (STAGEBONUS_ROWS * GLYPH_H) + GLYPH_H;

// TOTLE
const TOTLE_STAGE_LEFT: screen_x_t = 224;
const TOTLE_STAGE_TOP: screen_y_t = 14;

const TOTLE_METRIC_VRAM_WORD_LEFT: i16 = 224 / 16;
const TOTLE_METRIC_DIGIT_W: pixel_t = 16; // PTN_QUARTER_W

const TOTLE_METRIC_TIME_TOP: screen_y_t = 86;
const TOTLE_METRIC_CARDCOMBO_MAX_TOP: screen_y_t = 107;
const TOTLE_METRIC_RESOURCES_TOP: screen_y_t = 128;
const TOTLE_METRIC_STAGE_NUMBER_TOP: screen_y_t = 149;
const TOTLE_TOTLE_TOP: screen_y_t = 196;
// -----------

// State
// -----

pub static mut score_bonus: uscore_t = 0; // Should be local to each function.
// -----

/// Returns the clamped value, and adds it to [score_bonus] 10 times.
fn clamp_and_add_x10_to_score_bonus(val: i32, max: i32) -> i32 {
    let val = if val > max { max } else { val };
    for _ in 0..10 {
        unsafe { score_bonus = score_bonus.wrapping_add(val as uscore_t) };
    }
    val
}

/// ZUN quirk: No ([digit] % 10) for the quarter calculation? As a result, we
/// get scrambled numerals if [digit % 20] is between 10 and 19 inclusive.
fn totle_metric_digit_scramble_if_ge_10_and_put_8(left: screen_x_t, top: screen_y_t, digit: i32) {
    ptn_put_quarter_8(
        left,
        top,
        PTN_TOTLE_NUMERAL_16 + ((digit % 10) / 4) as i16,
        (digit % 4) as i16,
    );
}

/// [digit] must be a value from 0 to 9, but [place] can be negative.
fn totle_metric_digit_animate(digit: i32, place: i16, top: screen_y_t) {
    const DIGIT_LOOPS: i32 = 2; // Number of full loops from 0 to 9

    let mut loops_done = 0;
    let left: screen_x_t = (TOTLE_METRIC_VRAM_WORD_LEFT * 16) + (place * TOTLE_METRIC_DIGIT_W);

    // The only place in the game where this hack is appropriate… but even
    // here, that's only because the left coordinate is always word-aligned.
    unsafe { ptn_sloppy_unput_before_alpha_put = true };

    for i in 0..(DIGIT_LOOPS * 10) {
        totle_metric_digit_scramble_if_ge_10_and_put_8(left, top, i);
        if (i % 10) == (digit % 10) {
            loops_done += 1;
        }
        if loops_done >= DIGIT_LOOPS {
            break;
        }
        delay(4);
        mdrv2_se_play(2);
    }

    // Only necessary because the last numeral rendered in the loop is
    // guaranteed to be a scrambled one.
    totle_metric_digit_scramble_if_ge_10_and_put_8(left, top, digit);

    unsafe { ptn_sloppy_unput_before_alpha_put = false };
}

const ROWSHIFT_CHUNK_DOTS: i16 = EGC_REGISTER_DOTS * 2;
const ROWSHIFT_CHUNK_SIZE: i16 = EGC_REGISTER_SIZE * 2;

/// Shifts [ROWSHIFT_CHUNK_DOTS] pixels of the given row on VRAM page 0 from
/// either the right edge of VRAM to the left or vice versa depending on whether
/// [y] is even or odd, then fills the freed-up chunk with a chunk of pixels
/// from VRAM page 1 that start [transferred_offset] bytes away from the shifted
/// edge. Assumes that VRAM page 0 is accessed, and that the EGC is active and
/// initialized for a copy.
fn egc_pagetrans_rowshift_alternating(y: vram_y_t, transferred_offset: i16) {
    const CHUNK_OFFSET_LEFT: i16 = 0;
    const CHUNK_OFFSET_RIGHT: i16 = EGC_REGISTER_SIZE;

    let (mut vo_p0, negative_chunk_delta): (vram_offset_t, i16) = if (y & 1) != 0 {
        (vram_offset_muldiv(RES_X - ROWSHIFT_CHUNK_DOTS, y), -ROWSHIFT_CHUNK_SIZE)
    } else {
        (vram_offset_muldiv(0, y), ROWSHIFT_CHUNK_SIZE)
    };

    // Shift
    for _ in 0..((ROW_SIZE as i16 / ROWSHIFT_CHUNK_SIZE) - 1) {
        vo_p0 += negative_chunk_delta;

        let dots = egc_chunk_get(vo_p0 + CHUNK_OFFSET_LEFT);
        egc_chunk_put(vo_p0 - negative_chunk_delta + CHUNK_OFFSET_LEFT, dots);
        let dots = egc_chunk_get(vo_p0 + CHUNK_OFFSET_RIGHT);
        egc_chunk_put(vo_p0 - negative_chunk_delta + CHUNK_OFFSET_RIGHT, dots);
    }

    // Transfer new pixels
    let row_start = y * ROW_SIZE as i16;
    let vo_p1: vram_offset_t = if negative_chunk_delta > 0 {
        row_start + transferred_offset
    } else {
        row_start + ROW_SIZE as i16 - ROWSHIFT_CHUNK_SIZE - transferred_offset
    };
    for chunk_offset in [CHUNK_OFFSET_LEFT, CHUNK_OFFSET_RIGHT] {
        graph_accesspage_func(1);
        let dots = egc_chunk_get(vo_p1 + chunk_offset);
        graph_accesspage_func(0);
        egc_chunk_put(vo_p0 + chunk_offset, dots);
    }
}

/// `z_palette_step_to(col, comp, grp_palette)`
fn z_palette_step_to_grp_palette() {
    unsafe {
        for col in 0..COLOR_COUNT {
            for comp in 0..COMPONENT_COUNT {
                let cur = z_Palettes[col].v(comp);
                let target = grp_palette[col].v(comp);
                if cur != target {
                    z_Palettes[col].set_v(comp, cur + if cur < target { 1 } else { -1 });
                }
            }
        }
        let pal = z_Palettes;
        z_palette_set_all_show(&pal);
    }
}

fn totle_pagetrans_animate() {
    let mut rows_active: u16 = 0;
    let mut rows_done: u16 = 0;
    let mut rows_done_prev: u16 = 1;
    let mut row_transfer_offset = [0i16; RES_Y as usize];
    let mut row_active = [false; RES_Y as usize];

    egc_on();
    egc_setup_copy();

    loop {
        for y in 0..RES_Y {
            let i = y as usize;
            if !row_active[i] {
                continue;
            }
            egc_pagetrans_rowshift_alternating(y, row_transfer_offset[i]);
            row_transfer_offset[i] += ROWSHIFT_CHUNK_SIZE;
            if row_transfer_offset[i] >= ROW_SIZE as i16 {
                row_active[i] = false;
                rows_done += 1;
            }
        }
        frame_delay(2);

        if rows_done >= RES_Y as u16 {
            break;
        }
        if rows_active < RES_Y as u16 {
            for i in 0..8 {
                row_active[rows_active as usize + i] = true;
            }
        }
        rows_active += 8;

        if (rows_done != rows_done_prev) && ((rows_active & 0xF) == 0) {
            z_palette_step_to_grp_palette();
        }
        rows_done_prev = rows_done;
    }

    egc_off();
}

fn totle_load_and_pagetrans_animate() {
    graph_accesspage_func(1);
    grp_put("CLEAR3.grp");
    ptn_load(PTN_SLOT_NUMB, "numb.ptn");
    graph_accesspage_func(0);
    totle_pagetrans_animate();
}

fn totle_free() {
    ptn_free(PTN_SLOT_NUMB);
}

fn stagebonus_box_open_animate() {
    let padded_w: pixel_t = (2 * GLYPH_FULL_W) + stagebonus_w();
    let mut vo_upper_row: vram_offset_t = vram_offset_shift(
        STAGEBONUS_PADDED_LEFT,
        STAGEBONUS_PADDED_TOP + (STAGEBONUS_PADDED_H / 2),
    );
    let mut vo_lower_row = vo_upper_row;
    let sprite = &sSTAGEBONUS_BOX[0];

    grcg_setcolor_rmw(V_BLACK);

    for row in 0..(STAGEBONUS_PADDED_H / 2) {
        let dots = sprite[row as usize % sprite.len()];
        for x in 0..(padded_w / BYTE_DOTS) {
            grcg_put8(vo_upper_row + x, dots);
            grcg_put8(vo_lower_row + x, dots);
        }
        vo_upper_row -= ROW_SIZE as i16;
        vo_lower_row += ROW_SIZE as i16;
        if (row % 6) == 0 {
            frame_delay(1);
        }
    }
    grcg_off_func();
}

const FULLWIDTH_NUMERAL_SPACE: i16 = 10;

/// Writes the given [digit] to the [pos]th kanji of [buf].
fn fullwidth_numeral(buf: &mut [u8], pos: usize, digit: i16) {
    // Negative digits are out-of-bounds reads in the original.
    let numeral = FULLWIDTH_NUMERALS_WITH_SPACE
        .get(digit as usize)
        .copied()
        .unwrap_or(FULLWIDTH_NUMERALS_WITH_SPACE[FULLWIDTH_NUMERAL_SPACE as usize]);
    buf[(pos * 2)..((pos * 2) + 2)].copy_from_slice(&sjis(numeral));
}

fn fullwidth_str_from_4_digit_value(buf: &mut [u8], val: i16) {
    let mut val = val;
    fullwidth_numeral(buf, 0, val / 1000);
    val %= 1000;
    fullwidth_numeral(buf, 1, val / 100);
    val %= 100;
    fullwidth_numeral(buf, 2, val / 10);
    val %= 10;
    fullwidth_numeral(buf, 3, val);
}

fn stagebonus_str_put(relative_left: pixel_t, row: i16, col: i16, str_: &[u8]) {
    graph_putsa_fx(
        STAGEBONUS_PADDED_LEFT + GLYPH_FULL_W + relative_left,
        STAGEBONUS_PADDED_TOP + STAGEBONUS_PADDING_TOP + (row * GLYPH_H),
        col | FX_WEIGHT_BOLD,
        str_,
    );
}

/// Waits until a Shot/OK key has been released.
fn wait_for_shot_or_ok() {
    unsafe {
        input_shot = true;
        input_ok = true;
    }
    while unsafe { input_shot && input_ok } {
        vsync_tick(); // web-only, see the module comment
        input_sense(false);
    }
}

/// Resets the hardware palette to the [stage_palette], grants the end-of-stage
/// bonus calculated from the current gameplay metrics and [stage_num],
/// animates the box, shows the numbers, and waits until a Shot/OK key press
/// before returning.
pub fn stagebonus_animate(stage_num: i16) {
    let white = V_WHITE as i16;
    let red = V_RED as i16;

    // Right-aligned?
    let title_left = stagebonus_w() - shiftjis_w(STAGEBONUS_TITLE);
    let label_left = 0;
    let metric_w = shiftjis_w(STAGEBONUS_DIGIT_BUF);
    // Technically reaching into the right padding.
    let metric_left = stagebonus_w() + GLYPH_FULL_W - metric_w;
    let total_left = stagebonus_w() - metric_w;
    let hit_key_left = stagebonus_w() - (2 * GLYPH_FULL_W) - shiftjis_w(STAGEBONUS_HIT_KEY);

    let mut title = sjis(STAGEBONUS_TITLE);
    let stage_pos = sjis(STAGEBONUS_TITLE_PREFIX).len() / 2;
    fullwidth_numeral(&mut title, stage_pos + 0, stage_num / 10);
    fullwidth_numeral(&mut title, stage_pos + 1, stage_num % 10);
    let mut digit_buf = sjis(STAGEBONUS_DIGIT_BUF);

    unsafe {
        let pal = stage_palette;
        z_palette_set_all_show(&pal);
    }
    stagebonus_box_open_animate();

    stagebonus_str_put(title_left, 0, red, &title);
    stagebonus_str_put(label_left, 2, white, &sjis(STAGEBONUS_SUBTITLE));
    stagebonus_str_put(label_left, 3, white, &sjis(STAGEBONUS_TIME));
    stagebonus_str_put(label_left, 5, white, &sjis(STAGEBONUS_CARDCOMBO_MAX));
    stagebonus_str_put(label_left, 7, white, &sjis(STAGEBONUS_RESOURCES));
    stagebonus_str_put(label_left, 9, white, &sjis(STAGEBONUS_STAGE_NUMBER));
    stagebonus_str_put(label_left, 11, white, &sjis(STAGEBONUS_TOTAL));
    stagebonus_str_put(hit_key_left, 13, red, &sjis(STAGEBONUS_HIT_KEY));

    // Time
    let val = unsafe { stage_timer }.wrapping_mul(3) as i16;
    let val = clamp_and_add_x10_to_score_bonus(val as i32, 6553) as i16;
    fullwidth_numeral(&mut digit_buf, 4, 0);
    fullwidth_numeral(&mut digit_buf, 5, FULLWIDTH_NUMERAL_SPACE);
    fullwidth_str_from_4_digit_value(&mut digit_buf, val);
    stagebonus_str_put(metric_left, 3, white, &digit_buf);

    let mut metric_add_and_put = |row: i16, val: i16| {
        let val = clamp_and_add_x10_to_score_bonus(val as i32, 6553) as i16;
        fullwidth_str_from_4_digit_value(&mut digit_buf, val);
        stagebonus_str_put(metric_left, row, white, &digit_buf);
    };

    // Card combo ("Continuous")
    metric_add_and_put(5, unsafe { cardcombo_max }.wrapping_mul(100));

    // Bomb & Player
    let resources = unsafe {
        rem_lives.wrapping_mul(200).wrapping_add((rem_bombs as i16).wrapping_mul(100))
    };
    metric_add_and_put(7, resources);

    // Stage number
    metric_add_and_put(9, (stage_num - 1).wrapping_mul(200));

    // Commit
    let bonus = unsafe { score_bonus };
    unsafe { score = score.wrapping_add(bonus) };

    // Sum
    let bonus_div_10000 = (bonus / 10000) as i16;
    let mut bonus_remainder =
        bonus.wrapping_sub((bonus_div_10000 as uscore_t).wrapping_mul(10000)) as i16;

    unsafe {
        resident.bonus_per_stage[((stage_num - 1) % STAGES_PER_SCENE) as usize] = bonus as score_t;
    }

    fullwidth_numeral(&mut digit_buf, 0, bonus_div_10000 / 10);
    fullwidth_numeral(&mut digit_buf, 1, bonus_div_10000 % 10);
    fullwidth_numeral(&mut digit_buf, 2, bonus_remainder / 1000);
    bonus_remainder %= 1000;
    fullwidth_numeral(&mut digit_buf, 3, bonus_remainder / 100);
    bonus_remainder %= 100;
    fullwidth_numeral(&mut digit_buf, 4, bonus_remainder / 10);
    fullwidth_numeral(&mut digit_buf, 5, 0);
    stagebonus_str_put(total_left, 11, white, &digit_buf);

    // Remember when we added to the [score] above?
    hud_score_and_cardcombo_render();

    // Don't you love explicitly spelling out everything that can happen?
    score_extend_update_and_render();

    input_reset_sense();
    wait_for_shot_or_ok();

    unsafe { score_bonus = 0 };
}

fn totle_metric_4_digit_animate(val: i32, top: screen_y_t) {
    let mut val = val;
    totle_metric_digit_animate(val / 1000, 0, top);
    val %= 1000;
    totle_metric_digit_animate(val / 100, 1, top);
    val %= 100;
    totle_metric_digit_animate(val / 10, 2, top);
    val %= 10;
    totle_metric_digit_animate(val, 3, top);
    totle_metric_digit_animate(0, 4, top);
    frame_delay(5);
}

fn totle_metric_5_digit_animate(val: i32, top: screen_y_t) {
    let mut val = val;
    totle_metric_digit_animate(val / 10000, -1, top);
    val %= 10000;
    totle_metric_digit_animate(val / 1000, 0, top);
    val %= 1000;
    totle_metric_digit_animate(val / 100, 1, top);
    val %= 100;
    totle_metric_digit_animate(val / 10, 2, top);

    // MODDERS: Don't assume this one to be 0.
    totle_metric_digit_animate(0, 3, top);

    totle_metric_digit_animate(0, 4, top);
    frame_delay(5);
}

/// Resets any active shots and pellets, transitions both VRAM and the hardware
/// palette to the end-of-scene bonus screen with the infamous typo, calculates
/// and animates the bonus points from the current gameplay metrics and
/// [stage_num], and waits until a Shot/OK key press before returning.
pub fn totle_animate(stage_num: i16) {
    unsafe {
        Shots.unput_and_reset();
        Pellets.unput_and_reset_nonclouds();
    }
    frame_delay(50);

    totle_load_and_pagetrans_animate();

    ptn_put_8(
        TOTLE_STAGE_LEFT + (0 * PTN_W),
        TOTLE_STAGE_TOP,
        PTN_TOTLE_NUMERAL_32 + (stage_num / 10),
    );
    ptn_put_8(
        TOTLE_STAGE_LEFT + (1 * PTN_W),
        TOTLE_STAGE_TOP,
        PTN_TOTLE_NUMERAL_32 + (stage_num % 10),
    );
    frame_delay(30);

    // Time
    let val = unsafe { stage_timer }.wrapping_mul(5) as i32;
    let val = clamp_and_add_x10_to_score_bonus(val, 6553);
    totle_metric_4_digit_animate(val, TOTLE_METRIC_TIME_TOP);

    // Card combo ("Continuous")
    // There are no cards to be flipped in boss stages though?
    let val = unsafe { cardcombo_max }.wrapping_mul(200) as i32;
    let val = clamp_and_add_x10_to_score_bonus(val, 6553);
    totle_metric_4_digit_animate(val, TOTLE_METRIC_CARDCOMBO_MAX_TOP);

    // Bomb & Player ("MIKOsan")
    let val = unsafe {
        rem_lives.wrapping_mul(500).wrapping_add((rem_bombs as i16).wrapping_mul(200))
    };
    let val = clamp_and_add_x10_to_score_bonus(val as i32, 6553);
    totle_metric_4_digit_animate(val, TOTLE_METRIC_RESOURCES_TOP);

    // Stage number
    // Obviously requires a higher clamping factor.
    let val = stage_num.wrapping_mul(1000) as i32;
    let val = clamp_and_add_x10_to_score_bonus(val, 65530);
    totle_metric_5_digit_animate(val, TOTLE_METRIC_STAGE_NUMBER_TOP);

    // Commit
    let bonus = unsafe { score_bonus };
    unsafe { score = score.wrapping_add(bonus) };

    // TOTLE
    let mut bonus_div_10000 = (bonus / 10000) as i16 as i32;
    let mut bonus_remainder =
        bonus.wrapping_sub((bonus_div_10000 as uscore_t).wrapping_mul(10000)) as i16 as i32;
    totle_metric_digit_animate(bonus_div_10000 / 10, -1, TOTLE_TOTLE_TOP);
    bonus_div_10000 %= 10;
    totle_metric_digit_animate(bonus_div_10000, 0, TOTLE_TOTLE_TOP);
    totle_metric_digit_animate(bonus_remainder / 1000, 1, TOTLE_TOTLE_TOP);
    bonus_remainder %= 1000;
    totle_metric_digit_animate(bonus_remainder / 100, 2, TOTLE_TOTLE_TOP);
    bonus_remainder %= 100;
    totle_metric_digit_animate(bonus_remainder / 10, 3, TOTLE_TOTLE_TOP);
    bonus_remainder %= 10;
    totle_metric_digit_animate(bonus_remainder, 4, TOTLE_TOTLE_TOP);
    frame_delay(5);

    input_reset_sense();
    unsafe {
        resident.continues_per_scene[((stage_num / STAGES_PER_SCENE) - 1) as usize] =
            continues_total as u16;
    }
    wait_for_shot_or_ok();

    unsafe { score_bonus = 0 };
    totle_free();
}
