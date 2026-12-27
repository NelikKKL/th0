//! Port of th01/main/stage/timer.hpp + timer.cpp

use crate::libs::master_lib::text::text_clear;
use crate::pc98::*;
use crate::th01::common::{STAGES_ON_ROUTE, STAGES_OUTSIDE_ROUTE};
use crate::th01::formats::ptn::ptn_put_quarter_noalpha_8;
use crate::th01::formats::ptn_snap::ptn_snap_quarter_8;
use crate::th01::hardware::frmdelay::frame_delay;
use crate::th01::hardware::graph::{graph_accesspage_func, graph_putsa_fx};
use crate::th01::hardware::grppsafx::FX_WEIGHT_BOLD;
use crate::th01::hardware::tram_x16::{TRAMCursor, TX_BLACK};
use crate::th01::main::bullet::pellet::*;
use crate::th01::main::bullet::pellet_s::*;
use crate::th01::main::playfld::*;
use crate::th01::math::str_val::str_right_aligned_from_uint16;
use crate::th01::math::subpixel::to_sp;
use crate::th01::resident::rank;
use crate::th01::snd::mdrv2::mdrv2_se_play;
use crate::th01::sprites::main_ptn::{PTN_BG_TIMER, TIMER_DIGITS};
use crate::th01::v_colors::{V_RED, V_WHITE};

pub const TIMER_TICK: u16 = 2;

pub static mut stage_timer: u16 = 0;
static mut frame_since_harryup: u16 = 0;

const TIMER_LEFT: screen_x_t = 512;
const TIMER_TOP: screen_y_t = 0;
const TIMER_COL_AND_FX: i16 = FX_WEIGHT_BOLD | V_WHITE as i16;
const TIMER_PTN_QUARTERS: i16 = (TIMER_DIGITS * 8) / 16;

#[rustfmt::skip]
const STAGE_TIMES: [u16; 35] = [
    1000, 1000, 1000, 1000, 2000, // Shrine
    // Makai
    1200, 1200, 1200, 1200, 3000,
    1400, 1400, 1400, 1400, 4000,
    1600, 1600, 1600,  600, 6000,
    // Jigoku
    1200, 1200, 1200, 1200, 2000,
    1400, 1400, 1400, 1400, 4000,
    1600, 1800, 1800, 1600, 8000,
];

/// [stage_id] is 0-based, contrary to [stage_num]!
pub fn timer_init_for(stage_id: i16, route: i16) {
    let i = if stage_id < STAGES_OUTSIDE_ROUTE {
        stage_id
    } else {
        (route * STAGES_ON_ROUTE) + stage_id
    };
    unsafe {
        stage_timer = STAGE_TIMES[i as usize];
        frame_since_harryup = 0;
    }
}

fn unput() {
    ptn_put_quarter_noalpha_8(TIMER_LEFT, TIMER_TOP, PTN_BG_TIMER, 0);
    ptn_put_quarter_noalpha_8(TIMER_LEFT + 16, TIMER_TOP, PTN_BG_TIMER, 1);
}

fn put(col_and_fx: i16) {
    let mut str_ = [0u8; TIMER_DIGITS as usize + 1];
    str_right_aligned_from_uint16(&mut str_, unsafe { stage_timer }, TIMER_DIGITS as u16);
    graph_putsa_fx(TIMER_LEFT, TIMER_TOP, col_and_fx, &str_);
}

pub fn timer_bg_snap_and_put() {
    // ZUN bug: Every quarter is snapped from the same position.
    for i in 0..TIMER_PTN_QUARTERS {
        ptn_snap_quarter_8(TIMER_LEFT, TIMER_TOP, PTN_BG_TIMER, i);
    }
    graph_accesspage_func(1);
    put(TIMER_COL_AND_FX);
    graph_accesspage_func(0);
    put(TIMER_COL_AND_FX);
}

/// Renders the stage timer to both VRAM pages.
pub fn timer_put() {
    let col_and_fx = if unsafe { stage_timer } < 200 {
        FX_WEIGHT_BOLD | V_RED as i16
    } else {
        TIMER_COL_AND_FX
    };
    for page in [1, 0] {
        graph_accesspage_func(page);
        unput();
        put(col_and_fx);
    }
}

pub fn timer_tick_and_put() {
    unsafe {
        if stage_timer > 0 {
            stage_timer = stage_timer.wrapping_sub(TIMER_TICK);
            timer_put();
            if stage_timer == 0 {
                pellet_speed_raise(to_pellet_speed(0.05));
                harryup_animate();
            }
        } else {
            pattern_harryup();
        }
    }
}

/// Adds some more time onto the timer, canceling any active HARRY UP state.
pub fn timer_extend_and_put() {
    unsafe {
        stage_timer += if stage_timer != 0 { 200 } else { 1000 };
        timer_put();
        frame_since_harryup = 0;
    }
}

/// Flashes "HARRY" and "UP" in giant letters.
fn harryup_animate() {
    let mut cursor = TRAMCursor::new();

    mdrv2_se_play(17);

    // 5 halfwidth glyphs scaled by a factor of 16 exactly fit into one TRAM row
    cursor.putkanji_for_5_rows(0x0020, TX_BLACK);
    for line in 0..16 {
        for ank in *b"HARRY" {
            cursor.ank_row_put_red(ank, line);
        }
    }
    frame_delay(27);

    cursor.rewind_to_topleft();
    cursor.putkanji_for_5_rows(0x0020, TX_BLACK);
    for line in 0..16 {
        cursor.put_center_margin(TX_BLACK);
        for ank in *b"UP" {
            cursor.ank_row_put_red(ank, line);
        }
        cursor.put_center_margin(TX_BLACK);
    }
    frame_delay(27);
    text_clear();
}

fn pattern_harryup() {
    static mut harryup_cycle: u8 = 0;

    unsafe {
        frame_since_harryup = frame_since_harryup.wrapping_add(1);
        harryup_cycle = harryup_cycle.wrapping_add(1);

        let interval = match frame_since_harryup {
            0..=199 => 5,
            200..=299 => 4,
            300..=399 => 3,
            400..=499 => 2,
            _ => 1,
        };
        if (harryup_cycle % interval) != 0 {
            return;
        }
        for _ in 0..=rank {
            Pellets.add_group(
                playfield_rand_x(0.0, 1.0),
                PLAYFIELD_TOP,
                PG_1_RANDOM_WIDE,
                to_sp(3.0),
            );
        }
    }
}
