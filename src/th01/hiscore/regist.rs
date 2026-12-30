//! Port of th01/hiscore/regist.hpp + regist.cpp: the high score table and name
//! entry screen. The original compiles this file into both REIIDEN.EXE
//! (`BINARY == 'M'`, with the macros of main_19.cpp) and FUUIN.EXE
//! (`BINARY == 'E'`, with those of fuuin_02.cpp). Here, the FUUIN.EXE branches
//! are selected by [regist_in_fuuin].
//!
//! The original spins without waiting for vsync while there's no input. Here,
//! those loops call `vsync_tick()`, as the screen would otherwise never be
//! presented.

use crate::libs::master_lib::file::*;
use crate::pc98::*;
use crate::shiftjis::sjis;
use crate::th01::formats::grp::{grp_put, grp_put_palette_show};
use crate::th01::formats::scoredat::*;
use crate::th01::hardware::egcrect::egc_copy_rect_1_to_0_16;
use crate::th01::hardware::frmdelay::frame_delay;
use crate::th01::hardware::graph::*;
use crate::th01::hardware::grp2xscs::graph_2xscale_byterect_1_to_0_slow;
use crate::th01::hardware::grppfnfx::graph_putfwnum_fx;
use crate::th01::hardware::grppsafx::*;
use crate::th01::hardware::input::{INPUT_LEFT, INPUT_RIGHT};
use crate::th01::hardware::input_mf::*;
use crate::th01::hardware::vsync::vsync_tick;
use crate::th01::hiscore::score_nm::scoredat_name_get;
use crate::th01::hiscore::scorelod::*;
use crate::th01::main_01::{input_reset_sense, input_sense};
use crate::th01::resident::rank;
use crate::th01::score::{score_t, SCORE_DIGITS};
use crate::th01::shiftjis::fns::REGIST_BG_CLEARED;
use crate::th01::shiftjis::regist::*;
use crate::th01::v_colors::V_WHITE;

/// Set by FUUIN.EXE.
pub static mut regist_in_fuuin: bool = false;

fn regist_input_sense() {
    if unsafe { regist_in_fuuin } {
        crate::th01::fuuin_02::input_sense(false);
    } else {
        input_sense(false);
    }
}

fn regist_input_reset_sense() {
    if unsafe { regist_in_fuuin } {
        crate::th01::fuuin_02::input_reset_sense();
    } else {
        input_reset_sense();
    }
}

/// Each binary has its own frame_delay().
fn regist_frame_delay(frames: u16) {
    if unsafe { regist_in_fuuin } {
        crate::th01::fuuin_04::frame_delay(frames);
    } else {
        frame_delay(frames);
    }
}

pub const COL_REGIST_SELECTED: i16 = 3; // V_GREEN
pub const COL_REGIST_REGULAR: i16 = V_WHITE as i16;

pub fn regist_colors_set() {
    unsafe {
        z_Palettes[COL_REGIST_SELECTED as usize] = RGB4 { r: 0x7, g: 0xF, b: 0x7 };
        z_Palettes[COL_REGIST_REGULAR as usize] = RGB4 { r: 0xF, g: 0xF, b: 0xF };
        let pal = z_Palettes;
        z_palette_set_all_show(&pal);
    }
}

/// Null-terminated version of scoredat_name_t, used internally.
pub type scoredat_name_z_t = [u8; SCOREDAT_NAME_BYTES + 1];

const TITLE_LEFT: screen_x_t = 48;
const TITLE_TOP: screen_y_t = 0;
const TITLE_BACK_LEFT: screen_x_t = 0;
const TITLE_BACK_TOP: screen_y_t = RES_Y - GLYPH_H;
const TITLE_BACK_W: pixel_t = 288;
const TITLE_BACK_H: pixel_t = GLYPH_H;
const TITLE_BACK_RIGHT: screen_x_t = TITLE_BACK_LEFT + TITLE_BACK_W;
const TITLE_BACK_BOTTOM: screen_y_t = TITLE_BACK_TOP + TITLE_BACK_H;

// Table
// -----

const TABLE_TOP: screen_y_t = 48;
const TABLE_ROW_H: pixel_t = GLYPH_H;
const TABLE_BODY_TOP: screen_y_t = TABLE_TOP + TABLE_ROW_H;

fn table_row_top(place: usize) -> screen_y_t {
    TABLE_BODY_TOP + (place as i16 * TABLE_ROW_H)
}

// Recursively defining column positions \o/
fn table_left(x_kanji: i16) -> screen_x_t {
    32 + (x_kanji * GLYPH_FULL_W)
}

fn table_place_left(x_kanji: i16) -> screen_x_t {
    table_left(x_kanji)
}

fn table_name_left(x_kanji: i16) -> screen_x_t {
    table_place_left(7 + x_kanji)
}

fn table_score_left(x_kanji: i16) -> screen_x_t {
    table_name_left(SCOREDAT_NAME_KANJI as i16 + 5 + x_kanji)
}

fn table_stage_route_left(x_kanji: i16) -> screen_x_t {
    table_score_left(SCORE_DIGITS + 3 + x_kanji)
}

fn table_stage_left(x_kanji: i16) -> screen_x_t {
    table_stage_route_left(1 + x_kanji)
}

static mut entered_name_left: screen_x_t = 0;
static mut entered_name_top: screen_y_t = 0;
// -----

// Alphabet
// --------

const ALPHABET_TOP: screen_y_t = 240;
const MARGIN_W: pixel_t = 32;
const KANJI_PADDING_X: pixel_t = 16;
const KANJI_PADDING_Y: pixel_t = 8;

const KANJI_PADDED_W: pixel_t = GLYPH_FULL_W + KANJI_PADDING_X;
const KANJI_PADDED_H: pixel_t = GLYPH_H + KANJI_PADDING_Y;

const KANJI_PER_ROW: i16 = (RES_X - (MARGIN_W * 2)) / KANJI_PADDED_W;

const fn relative_top(row: i16) -> pixel_t {
    row * KANJI_PADDED_H
}

const fn relative_top_for(kanji_id: i16) -> pixel_t {
    relative_top(kanji_id / KANJI_PER_ROW)
}

const fn row_ceil(count: i16) -> i16 {
    (count + (KANJI_PER_ROW - 1)) / KANJI_PER_ROW
}

const fn left_for(kanji_id: i16) -> screen_x_t {
    ((kanji_id % KANJI_PER_ROW) * KANJI_PADDED_W) + MARGIN_W
}

const A_TO_Z_COUNT: i16 = 26;
const NUM_COUNT: i16 = 10;
const SYM_COUNT: i16 = ALPHABET_SYMS.len() as i16;

// Rows
const LOWER_TOP: screen_y_t = ALPHABET_TOP;
const LOWER2_TOP: screen_y_t = LOWER_TOP + relative_top(1);
const UPPER_TOP: screen_y_t = LOWER_TOP + relative_top(row_ceil(A_TO_Z_COUNT));
const UPPER2_TOP: screen_y_t = UPPER_TOP + relative_top(1);
const SYM_TOP: screen_y_t = UPPER_TOP + relative_top(row_ceil(A_TO_Z_COUNT));
const NUM_TOP: screen_y_t = SYM_TOP + relative_top(row_ceil(SYM_COUNT));

// Columns
const A_TO_Z_2_END_LEFT: screen_x_t = left_for(A_TO_Z_COUNT - KANJI_PER_ROW);
const SPACE_LEFT: screen_x_t = left_for(NUM_COUNT);
const LEFT_COLUMN: i16 = KANJI_PER_ROW - 3;
const LEFT_LEFT: screen_x_t = left_for(LEFT_COLUMN + 0);
const RIGHT_LEFT: screen_x_t = left_for(LEFT_COLUMN + 1);
const ENTER_LEFT: screen_x_t = left_for(LEFT_COLUMN + 2);
// --------

/// `graph_putkanji_fx()`
fn graph_putkanji_fx(left: screen_x_t, top: vram_y_t, col_and_fx: i16, kanji: u16) {
    graph_putsa_fx(left, top, col_and_fx, &kanji.to_be_bytes());
}

fn str_put(left: screen_x_t, top: vram_y_t, col_and_fx: i16, str_: &str) {
    graph_putsa_fx(left, top, col_and_fx, &sjis(str_));
}

fn alphabet_putca_fx(top_for_0: screen_y_t, i: i16, col_and_fx: i16, kanji: u16) {
    graph_putkanji_fx(left_for(i), top_for_0 + relative_top_for(i), col_and_fx, kanji);
}

fn alphabet_putsa_fx(top_for_0: screen_y_t, i: i16, col_and_fx: i16, str_: &str) {
    str_put(left_for(i), top_for_0 + relative_top_for(i), col_and_fx, str_);
}

pub fn alphabet_put_initial() {
    let col_and_fx = COL_REGIST_REGULAR | FX_WEIGHT_BOLD;

    let mut kanji = KANJI_b;
    for i in 1..A_TO_Z_COUNT {
        alphabet_putca_fx(LOWER_TOP, i, col_and_fx, kanji);
        kanji += 1;
    }
    str_put(
        MARGIN_W,
        LOWER_TOP,
        COL_REGIST_SELECTED | FX_WEIGHT_BOLD | FX_REVERSE,
        ALPHABET_A,
    );

    kanji = KANJI_A;
    for i in 0..A_TO_Z_COUNT {
        alphabet_putca_fx(UPPER_TOP, i, col_and_fx, kanji);
        kanji += 1;
    }

    for i in 0..SYM_COUNT {
        alphabet_putca_fx(SYM_TOP, i, col_and_fx, ALPHABET_SYMS[i as usize]);
    }

    kanji = KANJI_0;
    for i in 0..NUM_COUNT {
        alphabet_putca_fx(NUM_TOP, i, col_and_fx, kanji);
        kanji += 1;
    }
    alphabet_putsa_fx(NUM_TOP, NUM_COUNT, col_and_fx, ALPHABET_SPACE);
    alphabet_putsa_fx(NUM_TOP, LEFT_COLUMN + 0, col_and_fx, ALPHABET_LEFT);
    alphabet_putsa_fx(NUM_TOP, LEFT_COLUMN + 1, col_and_fx, ALPHABET_RIGHT);
    alphabet_putsa_fx(NUM_TOP, LEFT_COLUMN + 2, col_and_fx, ALPHABET_ENTER);
}

fn regist_route_put(left: screen_x_t, top: vram_y_t, col_and_fx: i16, char_1: u8, char_2: u8) {
    graph_putsa_fx(left, top, col_and_fx, &[char_1, char_2]);
}

fn header_cell_put(left: screen_x_t, str_: &str) {
    str_put(left, TABLE_TOP, COL_REGIST_SELECTED | FX_WEIGHT_BLACK, str_);
}

pub fn regist_put_initial(
    entered_place: usize,
    entered_score: score_t,
    entered_stage: i16,
    entered_route: &[u8; SCOREDAT_ROUTE_LEN],
    names_z: &[scoredat_name_z_t; SCOREDAT_PLACES],
) {
    let name_blank = sjis(REGIST_NAME_BLANK);

    graph_accesspage_func(0);

    header_cell_put(table_place_left(0), REGIST_HEADER_PLACE);
    header_cell_put(table_name_left(0), REGIST_HEADER_NAME);
    header_cell_put(table_score_left(0), REGIST_HEADER_SCORE);
    header_cell_put(table_stage_route_left(0), REGIST_HEADER_STAGE_ROUTE);

    for i in 0..SCOREDAT_PLACES {
        let entered = i == entered_place;
        let place_col = if entered { COL_REGIST_SELECTED } else { COL_REGIST_REGULAR };
        let col_and_fx_text = place_col | FX_WEIGHT_BOLD;
        let top = table_row_top(i);

        let (place_score, stage, route_1, route_2) = unsafe {
            if entered {
                (entered_score, entered_stage, entered_route[0], entered_route[1])
            } else {
                (
                    scoredat_score[i],
                    scoredat_stages[i],
                    scoredat_routes[(i * SCOREDAT_ROUTE_LEN) + 0],
                    scoredat_routes[(i * SCOREDAT_ROUTE_LEN) + 1],
                )
            }
        };

        str_put(table_place_left(0), top, col_and_fx_text, REGIST_PLACES[i]);
        graph_putsa_fx(
            table_name_left(0),
            top,
            col_and_fx_text,
            if entered { &name_blank[..] } else { &names_z[i][..] },
        );
        graph_putfwnum_fx(
            table_score_left(0),
            top,
            place_col | FX_WEIGHT_BLACK,
            SCORE_DIGITS,
            place_score,
            0,
            false,
        );
        if stage < SCOREDAT_CLEARED {
            graph_putfwnum_fx(table_stage_left(0), top, col_and_fx_text, 2, stage as i32, 0, false);
        } else if stage == SCOREDAT_CLEARED_MAKAI {
            str_put(table_stage_left(0), top, col_and_fx_text, REGIST_STAGE_MAKAI);
        } else if stage == SCOREDAT_CLEARED_JIGOKU {
            str_put(table_stage_left(0), top, col_and_fx_text, REGIST_STAGE_JIGOKU);
        }
        str_put(table_stage_left(2), top, col_and_fx_text, REGIST_STAGE_ROUTE_DASH);
        regist_route_put(table_stage_left(3), top, col_and_fx_text, route_1, route_2);
        if entered {
            unsafe {
                entered_name_left = table_name_left(0);
                entered_name_top = table_row_top(i);
            }
        }
    }
}

/// What the `alphabet_if()` macro finds at a cursor position.
enum alphabet_cell_t {
    Kanji(u16),
    Space,
    Left,
    Right,
    Enter,
    Nothing,
}

fn alphabet_at(left: screen_x_t, top: screen_y_t) -> alphabet_cell_t {
    use alphabet_cell_t::*;

    let column = (left - left_for(0)) / KANJI_PADDED_W;
    if top == LOWER_TOP {
        Kanji(KANJI_a + column as u16)
    } else if top == LOWER2_TOP {
        Kanji(KANJI_a + (column + KANJI_PER_ROW) as u16)
    } else if top == UPPER_TOP {
        Kanji(KANJI_A + column as u16)
    } else if top == UPPER2_TOP {
        Kanji(KANJI_A + (column + KANJI_PER_ROW) as u16)
    } else if top == SYM_TOP {
        Kanji(ALPHABET_SYMS[column as usize])
    } else if top == NUM_TOP && left < SPACE_LEFT {
        Kanji(KANJI_0 + column as u16)
    } else if top == NUM_TOP && left == SPACE_LEFT {
        Space
    } else if top == NUM_TOP && left == LEFT_LEFT {
        Left
    } else if top == NUM_TOP && left == RIGHT_LEFT {
        Right
    } else if top == NUM_TOP && left == ENTER_LEFT {
        Enter
    } else {
        Nothing
    }
}

pub fn alphabet_put_at(left: screen_x_t, top: screen_y_t, is_selected: bool) {
    egc_copy_rect_1_to_0_16(left, top, KANJI_PADDED_W, GLYPH_H);

    let col_and_fx = FX_WEIGHT_BOLD
        | if !is_selected { COL_REGIST_REGULAR } else { FX_REVERSE | COL_REGIST_SELECTED };

    match alphabet_at(left, top) {
        alphabet_cell_t::Kanji(kanji) => graph_putkanji_fx(left, top, col_and_fx, kanji),
        alphabet_cell_t::Space => str_put(left, top, col_and_fx, ALPHABET_SPACE),
        alphabet_cell_t::Left => str_put(left, top, col_and_fx, ALPHABET_LEFT),
        alphabet_cell_t::Right => str_put(left, top, col_and_fx, ALPHABET_RIGHT),
        alphabet_cell_t::Enter => str_put(left, top, col_and_fx, ALPHABET_ENTER),
        alphabet_cell_t::Nothing => {}
    }
}

pub static mut regist_jump_to_enter: bool = false;

/// `set_kanji_at()`
fn set_kanji_at(name: &mut [u8], pos: i16, kanji: u16) {
    let pos = pos as usize;
    name[(pos * 2) + 0] = (kanji >> 8) as u8;
    name[(pos * 2) + 1] = (kanji & 0xFF) as u8;
}

/// Returns 1 if the Enter key on the alphabet was selected.
pub fn regist_on_shot(
    left: screen_x_t,
    top: screen_y_t,
    entered_name: &mut scoredat_name_z_t,
    entered_name_cursor: &mut i16,
) -> i16 {
    const CURSOR_MAX: i16 = SCOREDAT_NAME_KANJI as i16 - 1;

    let mut kanji: u16 = 0;
    let mut cursor_str: scoredat_name_z_t = [0; SCOREDAT_NAME_BYTES + 1];
    cursor_str[..SCOREDAT_NAME_BYTES].copy_from_slice(&sjis(REGIST_NAME_SPACES));

    match alphabet_at(left, top) {
        alphabet_cell_t::Kanji(k) => kanji = k,
        alphabet_cell_t::Space => kanji = KANJI_SP,
        alphabet_cell_t::Left => *entered_name_cursor = (*entered_name_cursor - 1).max(0),
        alphabet_cell_t::Right => {
            *entered_name_cursor = (*entered_name_cursor + 1).min(CURSOR_MAX)
        }
        alphabet_cell_t::Enter => return 1,
        alphabet_cell_t::Nothing => {}
    }

    if kanji != 0 {
        set_kanji_at(entered_name, *entered_name_cursor, kanji);
        if *entered_name_cursor == CURSOR_MAX && !unsafe { regist_in_fuuin } {
            unsafe { regist_jump_to_enter = true };
        }
        if *entered_name_cursor < CURSOR_MAX {
            *entered_name_cursor += 1;
        }
    }

    let (name_left, name_top) = unsafe { (entered_name_left, entered_name_top) };
    egc_copy_rect_1_to_0_16(
        name_left,
        name_top,
        SCOREDAT_NAME_KANJI as i16 * GLYPH_FULL_W,
        GLYPH_H,
    );
    graph_putsa_fx(name_left, name_top, COL_REGIST_SELECTED | FX_WEIGHT_BOLD, &entered_name[..]);

    set_kanji_at(&mut cursor_str, *entered_name_cursor, KANJI_UNDERSCORE);
    graph_putsa_fx(name_left, name_top, COL_REGIST_SELECTED, &cursor_str);
    0
}

pub type regist_input_ret_t = i16;
pub const RI_REGULAR: regist_input_ret_t = 0;
pub const RI_ENTER: regist_input_ret_t = 1;
pub const RI_NONE: regist_input_ret_t = 2;

pub fn regist_on_input(
    left: &mut screen_x_t,
    top: &mut screen_y_t,
    entered_name: &mut scoredat_name_z_t,
    entered_name_cursor: &mut i16,
) -> regist_input_ret_t {
    unsafe {
        if input_up {
            alphabet_put_at(*left, *top, false);

            *top -= KANJI_PADDED_H;
            if *top < LOWER_TOP {
                *top = NUM_TOP;
            }
            if *top == LOWER2_TOP && *left >= A_TO_Z_2_END_LEFT {
                *top = LOWER_TOP;
            }
            if *top == UPPER2_TOP && *left >= A_TO_Z_2_END_LEFT {
                *top = UPPER_TOP;
            }
            if *top == NUM_TOP && *left > SPACE_LEFT && *left < LEFT_LEFT {
                *top = SYM_TOP;
            }

            alphabet_put_at(*left, *top, true);
            input_up = false;
        } else if input_down {
            alphabet_put_at(*left, *top, false);

            *top += KANJI_PADDED_H;
            if *top > NUM_TOP {
                *top = LOWER_TOP;
            }
            if *top == LOWER2_TOP && *left >= A_TO_Z_2_END_LEFT {
                *top = UPPER_TOP;
            }
            if *top == UPPER2_TOP && *left >= A_TO_Z_2_END_LEFT {
                *top = SYM_TOP;
            }
            if *top == NUM_TOP && *left > SPACE_LEFT && *left < LEFT_LEFT {
                *top = LOWER_TOP;
            }

            alphabet_put_at(*left, *top, true);
            input_down = false;
        } else if input_lr == INPUT_LEFT {
            alphabet_put_at(*left, *top, false);

            *left -= KANJI_PADDED_W;
            if *left < left_for(0) {
                *left = left_for(KANJI_PER_ROW - 1);
            }
            if *top == LOWER2_TOP && *left >= A_TO_Z_2_END_LEFT {
                *left = left_for(A_TO_Z_COUNT - 1);
            }
            if *top == UPPER2_TOP && *left >= A_TO_Z_2_END_LEFT {
                *left = left_for(A_TO_Z_COUNT - 1);
            }
            if *top == NUM_TOP && *left > SPACE_LEFT && *left < LEFT_LEFT {
                *left = SPACE_LEFT;
            }

            alphabet_put_at(*left, *top, true);
            input_lr = 0;
        } else if input_lr == INPUT_RIGHT {
            alphabet_put_at(*left, *top, false);

            *left += KANJI_PADDED_W;
            if *left > left_for(KANJI_PER_ROW - 1) {
                *left = left_for(0);
            }
            if *top == LOWER2_TOP && *left >= A_TO_Z_2_END_LEFT {
                *left = left_for(0);
            }
            if *top == UPPER2_TOP && *left >= A_TO_Z_2_END_LEFT {
                *left = left_for(0);
            }
            if *top == NUM_TOP && *left > SPACE_LEFT && *left < LEFT_LEFT {
                *left = LEFT_LEFT;
            }

            alphabet_put_at(*left, *top, true);
            input_lr = 0;
        } else if input_shot {
            if regist_on_shot(*left, *top, entered_name, entered_name_cursor) != 0 {
                return RI_ENTER;
            }
            if regist_jump_to_enter {
                alphabet_put_at(*left, *top, false);

                *left = ENTER_LEFT;
                *top = NUM_TOP;

                alphabet_put_at(*left, *top, true);
                regist_jump_to_enter = false;
            }
            input_shot = false;
        } else if input_strike {
            regist_on_shot(LEFT_LEFT, NUM_TOP, entered_name, entered_name_cursor);
            input_strike = false;
        } else {
            return RI_NONE;
        }
    }
    RI_REGULAR
}

pub fn scoredat_free() {
    unsafe {
        scoredat_names = Vec::new();
        scoredat_stages = Vec::new();
        scoredat_routes = Vec::new();
        scoredat_score = Vec::new();
    }
}

/// Leaves [scoredat_names] encoded.
pub fn scoredat_save() {
    if !file_create(scoredat_fn()) {
        return;
    }
    file_write(SCOREDAT_MAGIC);
    unsafe {
        for b in scoredat_names.iter_mut() {
            *b = scoredat_name_byte_encode(*b);
        }
        file_write(&scoredat_names);
        for v in scoredat_score.iter() {
            file_write(&v.to_le_bytes());
        }
        for v in scoredat_stages.iter() {
            file_write(&v.to_le_bytes());
        }
        file_write(&scoredat_routes);
    }
    file_close();
}

pub fn regist_name_enter(entered_place: usize) {
    let mut entered_name: scoredat_name_z_t = [b' '; SCOREDAT_NAME_BYTES + 1];
    entered_name[SCOREDAT_NAME_BYTES] = 0;

    // A completely hidden timeout that force-enters a high score name after
    // 1000... *keyboard inputs*? Not frames? Why.
    let mut timeout: u16 = 0;
    let mut left = left_for(0);
    let mut top = LOWER_TOP;
    let mut entered_name_cursor: i16 = 0;

    regist_input_reset_sense();
    loop {
        regist_input_sense();
        let input_ret =
            regist_on_input(&mut left, &mut top, &mut entered_name, &mut entered_name_cursor);
        if input_ret == RI_ENTER {
            break;
        }
        if unsafe { input_ok } {
            break;
        }
        if timeout > 1000 && !unsafe { regist_in_fuuin } {
            break;
        }
        if input_ret == RI_NONE {
            vsync_tick(); // web-only, see the module comment
            continue;
        }
        regist_frame_delay(4);
        timeout = timeout.wrapping_add(1);
    }
    unsafe {
        input_ok = false;
        for i in 0..SCOREDAT_NAME_BYTES {
            scoredat_names[(entered_place * SCOREDAT_NAME_BYTES) + i] = entered_name[i];
        }
    }
    scoredat_save();
}

const PLACE_NONE: usize = SCOREDAT_PLACES + 20;
const SCOREDAT_NOT_CLEARED: i16 = SCOREDAT_CLEARED - 10;

fn regist_bg_put(stage_num_or_scoredat_constant: i16) {
    // (FUUIN.EXE keeps the background of its verdict screen.)
    if unsafe { regist_in_fuuin } {
        return;
    }

    z_graph_clear_0();
    z_palette_black();
    graph_accesspage_func(1);

    if stage_num_or_scoredat_constant < SCOREDAT_NOT_CLEARED {
        grp_put_palette_show("game_o.grp");
    } else {
        grp_put(REGIST_BG_CLEARED);
    }
    graph_copy_accessed_page_to_other();
    z_palette_black_in();
}

fn regist_title_put(left: screen_x_t, stage_num_or_scoredat_constant: i16, col_and_fx: i16) {
    if unsafe { regist_in_fuuin } {
        let rank_str = REGIST_TITLE_RANKS[unsafe { rank } as usize];
        let title = format!("{}{}", REGIST_TITLE_WITH_SPACE, rank_str);
        str_put(left, TITLE_TOP, col_and_fx, &title);
        return;
    }

    let (title, top) = if stage_num_or_scoredat_constant < SCOREDAT_NOT_CLEARED {
        (REGIST_TITLE_WITH_SPACE, TITLE_BACK_TOP)
    } else {
        (REGIST_TITLE, TITLE_TOP)
    };
    let title_w = shiftjis_w(REGIST_TITLE_WITH_SPACE);
    let rank_str = REGIST_TITLE_RANKS[unsafe { rank } as usize];

    str_put(left, top, col_and_fx, title);
    str_put(left + title_w, top, col_and_fx, rank_str);
}

/// Shows the high score list for the current difficulty. If the given game
/// result is good enough to be on there, the player is asked to enter a name,
/// before the result is inserted and written to the high score file.
pub fn regist_menu(
    entered_score: score_t,
    stage_num_or_scoredat_constant: i16,
    entered_route: &[u8; SCOREDAT_ROUTE_LEN],
) {
    let mut names: [scoredat_name_z_t; SCOREDAT_PLACES] =
        [[0; SCOREDAT_NAME_BYTES + 1]; SCOREDAT_PLACES];

    regist_bg_put(stage_num_or_scoredat_constant);

    graph_accesspage_func(1);

    regist_title_put(
        TITLE_BACK_LEFT,
        stage_num_or_scoredat_constant,
        COL_REGIST_REGULAR | FX_WEIGHT_BOLD | FX_CLEAR_BG,
    );
    // On page 1, the title should now at (TITLE_BACK_LEFT, TITLE_BACK_TOP) if
    // not cleared, or at (TITLE_BACK_LEFT, TITLE_TOP) if cleared.

    graph_accesspage_func(0);
    if stage_num_or_scoredat_constant < SCOREDAT_NOT_CLEARED {
        graph_2xscale_byterect_1_to_0_slow(
            TITLE_LEFT,
            TITLE_TOP,
            TITLE_BACK_LEFT,
            TITLE_BACK_TOP,
            TITLE_BACK_W,
            TITLE_BACK_H,
        );
        graph_move_byterect_interpage(
            TITLE_BACK_LEFT,
            TITLE_BACK_TOP,
            TITLE_BACK_RIGHT,
            TITLE_BACK_BOTTOM,
            TITLE_BACK_LEFT,
            TITLE_BACK_TOP,
            0,
            1,
        );
    } else {
        graph_2xscale_byterect_1_to_0_slow(
            TITLE_LEFT,
            TITLE_TOP,
            TITLE_BACK_LEFT,
            TITLE_TOP,
            TITLE_BACK_W,
            TITLE_BACK_H,
        );
    }

    if scoredat_load() != 0 {
        return;
    }
    for place in 0..SCOREDAT_PLACES {
        scoredat_name_get(place, &mut names[place]);
    }
    let mut place = 0;
    while place < SCOREDAT_PLACES {
        if entered_score >= unsafe { scoredat_score[place] } {
            break;
        }
        place += 1;
    }

    regist_input_reset_sense();

    if place < SCOREDAT_PLACES {
        unsafe {
            for shift in ((place + 1)..SCOREDAT_PLACES).rev() {
                // strcpy()
                let src = names[shift - 1];
                for i in 0..src.len() {
                    names[shift][i] = src[i];
                    if src[i] == 0 {
                        break;
                    }
                }
                scoredat_score[shift] = scoredat_score[shift - 1];
                scoredat_stages[shift] = scoredat_stages[shift - 1];
                let route = shift * SCOREDAT_ROUTE_LEN;
                scoredat_routes[route + 0] = scoredat_routes[route - 2];
                scoredat_routes[route + 1] = scoredat_routes[route - 1];
            }
            let mut p = SCOREDAT_NAMES_SIZE - 1;
            while ((place * SCOREDAT_NAME_BYTES) + SCOREDAT_NAME_BYTES) <= p {
                scoredat_names[p] = scoredat_names[p - SCOREDAT_NAME_BYTES];
                p -= 1;
            }
        }
        regist_put_initial(
            place,
            entered_score,
            stage_num_or_scoredat_constant,
            entered_route,
            &names,
        );
        alphabet_put_initial();

        unsafe {
            scoredat_score[place] = entered_score;
            scoredat_stages[place] = stage_num_or_scoredat_constant;
            scoredat_routes[(place * SCOREDAT_ROUTE_LEN) + 0] = entered_route[0];
            scoredat_routes[(place * SCOREDAT_ROUTE_LEN) + 1] = entered_route[1];
        }

        // Writes the new name to scoredat_names[] and calls scoredat_save()
        regist_name_enter(place);

        scoredat_free();
        return;
    }
    regist_put_initial(
        PLACE_NONE,
        entered_score,
        stage_num_or_scoredat_constant,
        entered_route,
        &names,
    );
    unsafe {
        input_ok = true;
        input_shot = true;
    }
    loop {
        regist_input_sense();
        if unsafe { !input_ok || !input_shot } {
            break;
        }
        vsync_tick(); // web-only, see the module comment
    }
    scoredat_free();
}

// Global state that is defined here for some reason
// -------------------------------------------------

pub static mut scoredat_score: Vec<score_t> = Vec::new();
// -------------------------------------------------
