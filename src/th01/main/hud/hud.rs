//! Port of th01/main/hud/hud.hpp + hud.cpp

use crate::libs::master_lib::file::{file_close, file_read, file_ropen};
use crate::pc98::*;
use crate::planar::*;
use crate::th01::common::STAGE_DIGITS;
use crate::th01::formats::grf::GRF_HEADER_SIZE;
use crate::th01::formats::ptn::ptn_put_quarter_noalpha_8;
use crate::th01::formats::ptn_main::ptn_put_quarter_8;
use crate::th01::formats::ptn_snap::ptn_snap_quarter_8;
use crate::th01::hardware::graph::*;
use crate::th01::hardware::grppfnfx::graph_putfwnum_fx;
use crate::th01::hardware::grppsafx::{FX_WEIGHT_BLACK, FX_WEIGHT_BOLD};
use crate::th01::main::stage::timer::{timer_bg_snap_and_put, timer_init_for, timer_put};
use crate::th01::main_01::{cardcombo_cur, first_stage_in_scene, stage_num, timer_initialized};
use crate::th01::math::str_val::str_right_aligned_from_uint16;
use crate::th01::rank::RANKS_CAPS;
use crate::th01::resident::{rank, rem_bombs, rem_lives, resident, route, score};
use crate::th01::score::SCORE_DIGITS;
use crate::th01::sprites::main_ptn::*;
use crate::th01::v_colors::{V_RED, V_WHITE};

const LIVES_LEFT: screen_x_t = 128;
const LIVES_TOP: screen_y_t = 0;
const LIVES_PER_ROW: i16 = 6;

const BOMBS_LEFT: screen_x_t = 128;
const BOMBS_TOP: screen_y_t = 16;

const SCORE_LEFT: screen_x_t = 256;
const MAX_TOP: screen_y_t = 0;
const CUR_TOP: screen_y_t = 16;

const STAGE_LEFT: screen_x_t = 608;
const STAGE_TOP: screen_y_t = 32;

const RANK_CENTER_X: screen_x_t = 600;
const RANK_TOP: screen_y_t = 48;

const PTN_LIFE_QUARTER: i16 = 0;
const PTN_BOMB_QUARTER: i16 = 1;

const MAX_FX: i16 = V_WHITE as i16 | FX_WEIGHT_BOLD;
const CUR_FX: i16 = V_WHITE as i16 | FX_WEIGHT_BLACK;

const COL_W: pixel_t = 16; // PTN_QUARTER_W
const ROW_H: pixel_t = 16; // PTN_QUARTER_H

const CARDCOMBO_LEFT: screen_x_t = SCORE_LEFT + ((SCORE_DIGITS + 2) * COL_W);
const SCORE_AND_CARDCOMBO_W: pixel_t = (CARDCOMBO_LEFT + (CARDCOMBO_DIGITS * COL_W)) - SCORE_LEFT;

/// Size of the HUD area covered by MASK.GRF
const HUD_BG_PLANE_SIZE: vram_offset_t = 66 * ROW_SIZE as i16;

/// Forces re-rendering of all full-width numbers on the HUD.
static mut fwnum_force_rerender: bool = false;

pub static mut hud_bg: Vec<u8> = Vec::new();
pub static mut hud_bg_rle_run_byte: u8 = 0;
static mut hud_cardcombo_max: u8 = 0; // Why a separate variable???

fn col_left(first_left: screen_x_t, col: i16) -> screen_x_t {
    first_left + (col * COL_W)
}

fn bg_put(first_left: screen_x_t, col: i16, top: screen_y_t, ptn_id: i16, quarter: i16) {
    ptn_put_quarter_noalpha_8(col_left(first_left, col), top, ptn_id, quarter);
}

fn bg_snap(first_left: screen_x_t, col: i16, top: screen_y_t, ptn_id: i16, quarter: i16) {
    ptn_snap_quarter_8(col_left(first_left, col), top, ptn_id, quarter);
}

fn digit_changed(var: i32, var_prev: i32, divisor: i32) -> bool {
    ((var_prev / divisor) % 10) != ((var / divisor) % 10) || unsafe { fwnum_force_rerender }
}

fn fwnum_put(left: screen_x_t, top: screen_y_t, fx: i16, digits: i16, val: i32, val_prev: i32) {
    let prev = if unsafe { fwnum_force_rerender } { 0 } else { val_prev };
    graph_putfwnum_fx(left, top, fx, digits, val, prev, true);
}

fn score_digits(mut f: impl FnMut(i16, i32)) {
    let mut divisor: i32 = 1000000; // Must match SCORE_DIGITS!
    for digit in 0..SCORE_DIGITS {
        f(digit, divisor);
        divisor /= 10;
    }
}

fn cardcombo_digits(mut f: impl FnMut(i16, i32)) {
    let mut divisor: i32 = 10; // Must match CARDCOMBO_DIGITS!
    for digit in 0..CARDCOMBO_DIGITS {
        f(digit, divisor);
        divisor /= 10;
    }
}

/// Updates [hiscore] and re-renders it if the current [score] is higher.
pub fn hiscore_update_and_render() {
    static mut prev: i32 = 0;

    unsafe {
        if resident.hiscore >= score {
            return;
        }
        let cur = score as i32;
        score_digits(|i, divisor| {
            if digit_changed(cur, prev, divisor) {
                for page in [1, 0] {
                    graph_accesspage_func(page);
                    bg_put(SCORE_LEFT, i, MAX_TOP, PTN_BG_MAX_SCORE + (i / 4), i % 4);
                }
            }
        });
        for page in [1, 0] {
            graph_accesspage_func(page);
            fwnum_put(SCORE_LEFT, MAX_TOP, MAX_FX, SCORE_DIGITS, cur, prev);
        }
        prev = cur;
        resident.hiscore = score;
    }
}

fn cardcombo_max_render() {
    static mut prev: i32 = 0;

    unsafe {
        let cur = cardcombo_cur as i32;
        cardcombo_digits(|i, divisor| {
            if digit_changed(cur, prev, divisor) {
                for page in [1, 0] {
                    graph_accesspage_func(page);
                    bg_put(CARDCOMBO_LEFT, i, MAX_TOP, PTN_BG_MAX_CARDCOMBO, i);
                }
            }
        });
        for page in [1, 0] {
            graph_accesspage_func(page);
            fwnum_put(CARDCOMBO_LEFT, MAX_TOP, MAX_FX, CARDCOMBO_DIGITS, cur, prev);
        }
        prev = cur;
    }
}

pub fn hud_score_and_cardcombo_render() {
    static mut score_prev: i32 = 0;
    static mut cardcombo_prev: i32 = 0;

    unsafe {
        let cur = score as i32;
        let combo = cardcombo_cur as i32;
        for page in [1, 0] {
            graph_accesspage_func(page);
            score_digits(|digit, divisor| {
                if digit_changed(cur, score_prev, divisor) {
                    let ptn_id = PTN_BG_CUR_SCORE + (digit / 4);
                    bg_put(SCORE_LEFT, digit, CUR_TOP, ptn_id, digit % 4);
                }
            });
            fwnum_put(SCORE_LEFT, CUR_TOP, CUR_FX, SCORE_DIGITS, cur, score_prev);

            cardcombo_digits(|digit, divisor| {
                if digit_changed(combo, cardcombo_prev, divisor) {
                    bg_put(CARDCOMBO_LEFT, digit, CUR_TOP, PTN_BG_CUR_CARDCOMBO, digit);
                }
            });
            fwnum_put(CARDCOMBO_LEFT, CUR_TOP, CUR_FX, CARDCOMBO_DIGITS, combo, cardcombo_prev);
        }
        score_prev = cur;
        cardcombo_prev = combo;
        hiscore_update_and_render();
        if (hud_cardcombo_max as i16) < cardcombo_cur {
            hud_cardcombo_max = cardcombo_cur as u8;
            cardcombo_max_render();
        }
    }
}

/// Setting [first_run] to false will only reset the card combo display.
fn score_and_cardcombo_bg_snap_and_put(first_run: bool) {
    let (cur, hiscore) = unsafe { (score as i32, resident.hiscore as i32) };
    let rows = [
        (CUR_TOP, PTN_BG_CUR_SCORE, PTN_BG_CUR_CARDCOMBO, CUR_FX, cur),
        (MAX_TOP, PTN_BG_MAX_SCORE, PTN_BG_MAX_CARDCOMBO, MAX_FX, hiscore),
    ];

    // Spot the difference… :(
    for (top, ptn_score, ptn_cardcombo, fx, value) in rows {
        if first_run {
            graph_accesspage_func(1);
            for i in 0..SCORE_DIGITS {
                bg_snap(SCORE_LEFT, i, top, ptn_score + (i / 4), i % 4);
            }
            graph_accesspage_func(0);
            graph_putfwnum_fx(SCORE_LEFT, top, fx, SCORE_DIGITS, value, 0, true);
            graph_accesspage_func(1);
            for i in 0..CARDCOMBO_DIGITS {
                bg_snap(CARDCOMBO_LEFT, i, top, ptn_cardcombo, i);
            }
        } else {
            for i in 0..CARDCOMBO_DIGITS {
                bg_put(CARDCOMBO_LEFT, i, top, ptn_cardcombo, i);
            }
        }
        graph_accesspage_func(0);
        graph_putfwnum_fx(CARDCOMBO_LEFT, top, fx, CARDCOMBO_DIGITS, 0, 99, true);
    }

    graph_copy_hud_row_0_to_1_8(SCORE_LEFT, MAX_TOP, SCORE_AND_CARDCOMBO_W);
    graph_copy_hud_row_0_to_1_8(SCORE_LEFT, CUR_TOP, SCORE_AND_CARDCOMBO_W);
    unsafe { hud_cardcombo_max = 0 };
}

// Background
// ----------

pub fn hud_bg_put() {
    let data: &[u8] = unsafe { &hud_bg };
    let rle_run_byte = unsafe { hud_bg_rle_run_byte };
    let mut src = data.iter().copied();
    let mut vram_offset: vram_offset_t = 0;

    grcg_setcolor_rmw(V_RED);
    while vram_offset < HUD_BG_PLANE_SIZE {
        let Some(mut byte) = src.next() else { break };
        if byte == rle_run_byte {
            let runs = src.next().unwrap_or(0);
            if runs != 0 {
                byte = src.next().unwrap_or(0);
                for _ in 0..runs {
                    if byte != 0 {
                        grcg_put(vram_offset, byte);
                    }
                    vram_offset += 1;
                }
            }
        }
        // Yes, after a run, one more byte is put!
        if byte != 0 {
            grcg_put(vram_offset, byte);
        }
        vram_offset += 1;
    }
    grcg_off_func();
}

/// Loads the first plane from the .GRF file [fn_] into [hud_bg].
pub fn hud_bg_load(fn_: &str) {
    if !file_ropen(fn_) {
        crate::host::log("hud_bg_load: MASK.GRF not found");
        return;
    }
    let mut header = [0u8; GRF_HEADER_SIZE];
    file_read(&mut header);
    let mut data = vec![0u8; u16::from_le_bytes([header[8], header[9]]) as usize];
    file_read(&mut data);
    file_close();
    unsafe {
        hud_bg_rle_run_byte = header[5];
        hud_bg = data;
    }
}

/// Copies the (⌊w/16⌋*16)×16 pixels at (⌊left/8⌋*8, top) from VRAM page 0 to
/// VRAM page 1.
fn graph_copy_hud_row_0_to_1_8(left: screen_x_t, top: vram_y_t, w: pixel_t) {
    let mut vram_offset_row = vram_offset_shift(left, top);

    for _y in 0..ROW_H {
        let mut vram_offset = vram_offset_row;
        for _x in 0..(w / 16) {
            for plane in [PL_B, PL_R, PL_G, PL_E] {
                graph_accesspage_func(0);
                let dots = vram_chunk::<dots16_t>(plane, vram_offset);
                graph_accesspage_func(1);
                vram_put(plane, vram_offset, dots);
            }
            vram_offset += 2;
        }
        vram_offset_row += ROW_SIZE as i16;
    }
    graph_accesspage_func(0);
}

// Lives and bombs
// ---------------

/// Where the [i]th life is displayed, and its background .PTN ID and quarter.
fn life_bg(i: i16) -> (i16, screen_y_t, i16, i16) {
    let top = LIVES_TOP + ((i / LIVES_PER_ROW) * ROW_H);
    (i % LIVES_PER_ROW, top, PTN_BG_LIVES + (i / 4), i % 4)
}

fn bomb_bg(i: i16) -> (i16, screen_y_t, i16, i16) {
    (i, BOMBS_TOP, PTN_BG_BOMBS + (i / 4), i % 4)
}

struct Counter {
    left: screen_x_t,
    top: screen_y_t,
    bg: fn(i16) -> (i16, screen_y_t, i16, i16),
    sprite_quarter: i16,
}

const LIVES: Counter =
    Counter { left: LIVES_LEFT, top: LIVES_TOP, bg: life_bg, sprite_quarter: PTN_LIFE_QUARTER };
const BOMBS: Counter =
    Counter { left: BOMBS_LEFT, top: BOMBS_TOP, bg: bomb_bg, sprite_quarter: PTN_BOMB_QUARTER };

impl Counter {
    fn snap_and_sprite_put(&self, i: i16) {
        let (col, top, ptn_id, quarter) = (self.bg)(i);
        bg_snap(self.left, col, top, ptn_id, quarter);
        graph_accesspage_func(0);
        ptn_put_quarter_8(col_left(self.left, col), top, PTN_HUD, self.sprite_quarter);
    }

    fn bg_snap_and_put(&self, count: i16) {
        for i in 0..count {
            self.snap_and_sprite_put(i);
        }
        // Only copies a single row
        graph_copy_hud_row_0_to_1_8(self.left, self.top, count * COL_W);
    }

    fn put_change(&self, prev: i16, new: i16) {
        if prev > new {
            for i in new..prev {
                let (col, top, ptn_id, quarter) = (self.bg)(i);
                for page in [1, 0] {
                    graph_accesspage_func(page);
                    bg_put(self.left, col, top, ptn_id, quarter);
                }
            }
        } else if prev < new {
            for i in prev..new {
                self.snap_and_sprite_put(i);
            }
            graph_copy_hud_row_0_to_1_8(self.left, self.top, new * COL_W);
        }
    }
}

/// Re-renders the life display, which showed [prev] lives before.
pub fn hud_lives_put(prev: i16) {
    LIVES.put_change(prev, unsafe { rem_lives });
}

/// Re-renders the bomb display, which showed [prev] bombs before.
pub fn hud_bombs_put(prev: i16) {
    BOMBS.put_change(prev, unsafe { rem_bombs } as i16);
}

// Stage number and rank
// ---------------------

fn stage_put() {
    let mut str_ = [0u8; STAGE_DIGITS as usize + 1];
    let num = unsafe { stage_num } as u16;
    str_right_aligned_from_uint16(&mut str_, num, STAGE_DIGITS as u16);
    graph_putsa_fx(STAGE_LEFT, STAGE_TOP, MAX_FX, &str_);
}

fn stage_bg_snap_and_put() {
    bg_snap(STAGE_LEFT, 0, STAGE_TOP, PTN_BG_STAGE, 0);
    stage_put();
    graph_copy_hud_row_0_to_1_8(STAGE_LEFT, STAGE_TOP, STAGE_DIGITS * 8);
}

fn rank_put() {
    let mut name = RANKS_CAPS[(unsafe { rank } as usize).min(3)].as_bytes().to_vec();
    name.push(0);
    let left = RANK_CENTER_X - (text_extent_fx(V_WHITE as i16, &name) / 2);
    graph_putsa_fx(left, RANK_TOP, MAX_FX, &name);
}

/// Saves the VRAM contents for all modified HUD elements if
/// [first_stage_in_scene] is true, then redraws the entire HUD.
pub fn hud_bg_snap_and_put() {
    unsafe {
        for page in [1, 0] {
            graph_accesspage_func(page);
            hud_bg_put();
        }
        if !timer_initialized {
            timer_init_for(stage_num as i16 - 1, route as i16);
        }
        if first_stage_in_scene {
            LIVES.bg_snap_and_put(rem_lives);
            BOMBS.bg_snap_and_put(rem_bombs as i16);
            stage_bg_snap_and_put();
            timer_bg_snap_and_put();
        }
        for page in [1, 0] {
            graph_accesspage_func(page);
            rank_put();
            ptn_put_quarter_noalpha_8(STAGE_LEFT, STAGE_TOP, PTN_BG_STAGE, 0);
            stage_put();
        }

        hud_cardcombo_max = 0;
        score_and_cardcombo_bg_snap_and_put(first_stage_in_scene);
        timer_put();

        fwnum_force_rerender = true;
        hud_score_and_cardcombo_render();
        fwnum_force_rerender = false;
    }
}
