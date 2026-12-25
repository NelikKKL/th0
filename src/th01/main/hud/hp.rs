//! Port of th01/main/hud/hp.cpp + hp.hpp: the boss HP bar.

use crate::pc98::*;
use crate::planar::*;
use crate::platform::x86real::pc98::machine::outportb;
use crate::th01::formats::ptn::ptn_put_quarter_noalpha_8;
use crate::th01::formats::ptn_snap::ptn_snap_quarter_8;
use crate::th01::hardware::graph::{graph_accesspage_func, grcg_off_func, grcg_setcolor_rmw};
use crate::th01::hardware::grcg::grcg_setmode;
use crate::th01::sprites::main_ptn::{HP_H, HP_POINT_W, PTN_BG_HP, PTN_BG_HP_last};
use crate::th01::v_colors::{V_RED, V_WHITE};

/// First HP point in the respective color section. Assumes
/// `hud_hp_first_redwhite` < `hud_hp_first_white`.
pub static mut hud_hp_first_white: u16 = 0;
pub static mut hud_hp_first_redwhite: u16 = 0;

const HUD_HP_FUNC_DECREMENT: i16 = 999;
const HUD_HP_FUNC_RERENDER: i16 = -1;

const HP_LEFT: screen_x_t = 128;
const HP_TOP: vram_y_t = 48;
const HP_2POINT_W: pixel_t = 16; // PTN_QUARTER_W

// Foreground
// ----------

// Yup, numbered right-to-left :zunpet:
#[derive(Clone, Copy)]
enum hp_section_t {
    HP_SECTION_WHITE,
    HP_SECTION_REDWHITE,
    HP_SECTION_RED,
}

fn grcg_set_redwhite() {
    grcg_setmode(GC_RMW as u8); // Final color: (A7A7A7A7)
    outportb(0x7E, 0x55); //           B: ( * * * *)
    outportb(0x7E, 0xFF); //           R: (********)
    outportb(0x7E, 0x55); //           G: ( * * * *)
    outportb(0x7E, 0xAA); //           E: (* * * * )
}

fn hp_put_with_section_pattern(point: i16, section: hp_section_t) {
    let dots: dots8_t = 0xFE; // (******* )
    let mut vo: vram_offset_t =
        vram_offset_shift(HP_LEFT, HP_TOP).wrapping_add(point * (HP_POINT_W / BYTE_DOTS));

    match section {
        hp_section_t::HP_SECTION_RED => grcg_setcolor_rmw(V_RED),
        hp_section_t::HP_SECTION_WHITE => grcg_setcolor_rmw(V_WHITE),
        hp_section_t::HP_SECTION_REDWHITE => grcg_set_redwhite(),
    }

    for _y in 0..HP_H {
        graph_accesspage_func(1);
        grcg_put(vo, dots);
        graph_accesspage_func(0);
        grcg_put(vo, dots);
        vo = vo.wrapping_add(ROW_SIZE as i16);
    }
    grcg_off_func();
}

fn hp_put(point_to_put: i16, point_in_hopefully_same_section: i16) {
    // `int` vs. `unsigned int` compares as unsigned
    let point = point_in_hopefully_same_section as u16;
    let section = unsafe {
        if point < hud_hp_first_redwhite {
            hp_section_t::HP_SECTION_RED
        } else if point < hud_hp_first_white {
            hp_section_t::HP_SECTION_REDWHITE
        } else {
            hp_section_t::HP_SECTION_WHITE
        }
    };
    hp_put_with_section_pattern(point_to_put, section);
}

// Background
// ----------

fn hp_bg_left(point_divided_by_2: i16) -> screen_x_t {
    (point_divided_by_2 * HP_2POINT_W) + HP_LEFT
}

// As a result, this one ends up always being called twice as often (i.e., for
// each hit point) as it needs to be (i.e., once for every 2 HP).
// ZUN bug: This further limits HP_MAX to half of its value.
fn hp_bg_snap_nth_doublepoint(point_divided_by_2: i16) {
    let ptn_id = (point_divided_by_2 / 4) + PTN_BG_HP;
    // The original writes past the .PTN slot here (heap corruption). We can
    // only skip that write.
    if ptn_id > PTN_BG_HP_last {
        return;
    }
    ptn_snap_quarter_8(
        hp_bg_left(point_divided_by_2),
        HP_TOP,
        ptn_id,
        point_divided_by_2 % 4,
    );
}

fn hp_bg_put_doublepoint_containing(point: i16) {
    let ptn_id = (point / 8) + PTN_BG_HP;
    if ptn_id > PTN_BG_HP_last {
        return;
    }
    ptn_put_quarter_noalpha_8(hp_bg_left(point / 2), HP_TOP, ptn_id, (point / 2) % 4);
}

/// Actually does three different things, indicated by `func`. Use the concrete
/// wrappers below instead.
pub fn hud_hp_render(hp_total: i16, func: i16) -> bool {
    if func == HUD_HP_FUNC_DECREMENT {
        graph_accesspage_func(1);
        hp_bg_put_doublepoint_containing(hp_total);
        graph_accesspage_func(0);
        hp_bg_put_doublepoint_containing(hp_total);
        // Since a .PTN quarter stores the background of two hit points, the
        // calls above will unblit two hit points if [hp_total] is odd. So...
        if (hp_total % 2) == 1 {
            // ZUN landmine: Yes, this will use the wrong section pattern when
            // the section boundaries are odd.
            hp_put(hp_total - 1, hp_total);
        }
    } else if func == HUD_HP_FUNC_RERENDER {
        for i in 0..hp_total {
            hp_bg_snap_nth_doublepoint(i);
            hp_put(i, i);
        }
    } else {
        // Increment
        let hp_cur = func;

        // ZUN bug: [hp_cur] should be limited to (HP_MAX / 2) here to prevent
        // heap corruption.
        hp_bg_snap_nth_doublepoint(hp_cur);
        hp_put(hp_cur, hp_cur);

        // ZUN bug: Should be <= to ensure that the incrementing process always
        // completes.
        if (hp_total - 1) == hp_cur {
            return true;
        }
    }
    false
}

/// Unblits the displayed hit point at (`hp_total_new` + 1). Always returns
/// false.
pub fn hud_hp_decrement(hp_total_new: i16) -> bool {
    hud_hp_render(hp_total_new, HUD_HP_FUNC_DECREMENT)
}

/// Reinitializes the background and re-renders the bar. Always returns false.
pub fn hud_hp_rerender(hp_total: i16) -> bool {
    hud_hp_render(hp_total, HUD_HP_FUNC_RERENDER)
}

/// Renders the hit point at `hp_cur` (0-based). Returns true if it was the
/// last one.
pub fn hud_hp_increment(hp_total: i16, hp_cur: i16) -> bool {
    hud_hp_render(hp_total, hp_cur)
}

/// `hud_hp_increment_render(done, hp_total, frame)`
pub fn hud_hp_increment_render(done: &mut bool, hp_total: i16, frame: i16) {
    if !*done {
        *done = hud_hp_increment(hp_total, frame);
    }
}
