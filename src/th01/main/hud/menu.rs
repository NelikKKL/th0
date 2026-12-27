//! Port of th01/main/hud/menu.hpp + menu.cpp: the Pause and Continue menus.
//! (`pellet_s.cpp`, textually included here in the original, is in
//! main/bullet/pellet_s.rs.)

use crate::pc98::*;
use crate::th01::core::initexit::{execl, game_switch_binary};
use crate::th01::hardware::egcrect::egc_copy_rect_1_to_0_16;
use crate::th01::hardware::frmdelay::frame_delay;
use crate::th01::hardware::graph::*;
use crate::th01::hardware::grp2xscs::graph_2xscale_byterect_1_to_0_slow;
use crate::th01::hardware::grppsafx::{FX_CLEAR_BG, FX_WEIGHT_BLACK, FX_WEIGHT_BOLD};
use crate::th01::hardware::input::*;
use crate::th01::hardware::input_mf::*;
use crate::th01::main::bullet::pellet_s::pellet_speed_lower;
use crate::th01::main::playfld::*;
use crate::th01::main::stage::palette::stage_palette;
use crate::th01::main_01::{input_reset_sense, input_sense};
use crate::th01::resident::{continues_total, resident, resident_continue_use, score};
use crate::th01::shiftjis::fns::BINARY_MAIN_CAPS;
use crate::th01::shiftjis::hud::*;
use crate::th01::snd::mdrv2::mdrv2_bgm_stop;
use crate::th01::v_colors::{V_GRAY, V_WHITE};

const GLYPH_H: pixel_t = 16;

/// `shiftjis_w()` of a NUL-terminated string.
const fn w(str_: &[u8]) -> pixel_t {
    (str_.len() - 1) as pixel_t * 8 // GLYPH_HALF_W
}

// Pause menu
// ----------

// Not quite the center.
const PAUSE_CENTER_X: screen_x_t = PLAYFIELD_CENTER_X - 8;

fn pause_top(line: i16) -> screen_y_t {
    PLAYFIELD_TOP + ((PLAYFIELD_H / 21) * 4) + (line * GLYPH_H)
}

fn z_palette_settone_but_keep_white(tone: i16) {
    unsafe {
        let mut pal = z_Palettes;
        for col in 0..COLOR_COUNT {
            if col == V_WHITE as usize {
                continue;
            }
            for comp in 0..3 {
                let v = ((pal.colors[col].v(comp) as i16 * tone) / 100).clamp(0x0, 0xF);
                pal.colors[col].set_v(comp, v as svc_comp_t);
            }
        }
        z_palette_set_all_show(&pal);
    }
}

fn pause_cursor_unput(left: screen_x_t) {
    egc_copy_rect_1_to_0_16(left, pause_top(1), w(PAUSE_CURSOR), GLYPH_H);
}

fn pause_cursor_put(left: screen_x_t, str_: &[u8]) {
    graph_putsa_fx(left, pause_top(1), V_WHITE as i16, str_);
}

fn pause_str_put(left: screen_x_t, line: i16, str_: &[u8]) {
    graph_putsa_fx(left, pause_top(line), V_WHITE as i16 | FX_WEIGHT_BLACK, str_);
}

/// `pause_select_loop()`. Returns true if the whole menu has to return true.
fn pause_select_loop(sel: &mut i8, sel_0_left: screen_x_t, sel_1_left: screen_x_t) -> bool {
    unsafe {
        while paused {
            input_sense(false);
            // ZUN bloat: A second way of confirming.
            if player_is_hit {
                return true;
            }
            if input_lr == INPUT_LEFT {
                pause_cursor_unput(sel_1_left);
                pause_cursor_put(sel_0_left, PAUSE_CURSOR);
                *sel = 0;
            }
            if input_lr == INPUT_RIGHT {
                pause_cursor_unput(sel_0_left);
                pause_cursor_put(sel_1_left, PAUSE_CURSOR);
                *sel = 1;
            }
            if input_shot || input_ok {
                break;
            }
            frame_delay(1);
        }
    }
    false
}

/// Returns true if the player chose to quit.
pub fn pause_menu() -> bool {
    const TITLE_LEFT: screen_x_t = PAUSE_CENTER_X - (w(PAUSE_TITLE) / 2);
    const CHOICES_LEFT: screen_x_t = PAUSE_CENTER_X - (w(PAUSE_CHOICES) / 2);
    const CHOICE_1_LEFT: screen_x_t = CHOICES_LEFT + w(PAUSE_CHOICE_0);

    const QUIT_TITLE_LEFT: screen_x_t = PAUSE_CENTER_X - (w(QUIT_TITLE) / 2);
    const QUIT_CHOICES_LEFT: screen_x_t = PAUSE_CENTER_X - (w(QUIT_CHOICES) / 2);
    const QUIT_CHOICE_1_LEFT: screen_x_t = QUIT_CHOICES_LEFT + w(QUIT_CHOICE_0);

    let title_w = w(PAUSE_TITLE).max(w(QUIT_TITLE));
    let options_w = w(PAUSE_CHOICES).max(w(QUIT_CHOICES));
    let menu_w = title_w.max(options_w);

    let mut sel: i8 = 0;

    pause_str_put(TITLE_LEFT, 0, PAUSE_TITLE);
    pause_str_put(CHOICES_LEFT, 1, PAUSE_CHOICES);
    pause_cursor_put(CHOICES_LEFT, PAUSE_CURSOR_INITIAL);
    z_palette_settone_but_keep_white(40);

    input_reset_menu_related();
    if pause_select_loop(&mut sel, CHOICES_LEFT, CHOICE_1_LEFT) {
        return true;
    }

    // ZUN landmine: Wrong left coordinate. Thankfully doesn't matter due to
    // that function's word alignment.
    egc_copy_rect_1_to_0_16(TITLE_LEFT + 4, pause_top(0), w(PAUSE_TITLE), GLYPH_H);
    egc_copy_rect_1_to_0_16(CHOICES_LEFT, pause_top(1), w(PAUSE_CHOICES), GLYPH_H);

    frame_delay(20);
    input_reset_menu_related();
    if sel != 0 && unsafe { paused } {
        pause_str_put(QUIT_TITLE_LEFT, 0, QUIT_TITLE);
        pause_str_put(QUIT_CHOICES_LEFT, 1, QUIT_CHOICES);
        pause_cursor_put(QUIT_CHOICES_LEFT, PAUSE_CURSOR);
        sel = 0;
        if pause_select_loop(&mut sel, QUIT_CHOICES_LEFT, QUIT_CHOICE_1_LEFT) {
            return true;
        }
        if sel != 0 {
            resident_continue_use();
            return true;
        }
    }

    let pal = unsafe { stage_palette };
    z_palette_set_all_show(&pal);
    input_reset_sense();

    // ZUN landmine: Same as above.
    egc_copy_rect_1_to_0_16(
        (PAUSE_CENTER_X - (menu_w / 2)) + 8,
        pause_top(0),
        menu_w,
        pause_top(2) - pause_top(0),
    );
    false
}

// Continue menu
// -------------

const TITLE: i16 = 0;
const YES_SELECTED: i16 = 1;
const NO_SELECTED: i16 = 2;
const YES: i16 = 3;
const NO: i16 = 4;

const CONTINUE_TITLE_W: pixel_t = 9 * 16; // GLYPH_FULL_W
const CONTINUE_CHOICE_W: pixel_t = 3 * 16;

fn continue_back_put(line: i16, col: vc2, str_: &[u8]) {
    graph_putsa_fx(0, line * GLYPH_H, FX_CLEAR_BG | FX_WEIGHT_BOLD | col as i16, str_);
}

fn continue_back_2xscale_to_front(left_0: screen_x_t, top_0: screen_y_t, w: pixel_t, line: i16) {
    graph_2xscale_byterect_1_to_0_slow(left_0, top_0, 0, line * GLYPH_H, w, GLYPH_H);
}

fn continue_choice_put(line: i16) {
    continue_back_2xscale_to_front(
        (RES_X / 2) - (16 * 2),
        (RES_Y / 2) + (((line - YES_SELECTED) % 2) * (GLYPH_H * 2)),
        CONTINUE_CHOICE_W,
        line,
    );
}

fn continue_choice_render(yes: bool) {
    continue_choice_put(if yes { YES_SELECTED } else { YES });
    continue_choice_put(if yes { NO } else { NO_SELECTED });
}

/// Restarts REIIDEN.EXE if the player continues. Otherwise returns false.
pub fn continue_menu() -> bool {
    let mut frame: u16 = 0;

    graph_accesspage_func(1);
    graph_copy_accessed_page_to_other();
    continue_back_put(TITLE, V_WHITE, CONTINUE_TITLE);
    continue_back_put(YES_SELECTED, V_WHITE, CONTINUE_YES_1);
    continue_back_put(NO_SELECTED, V_WHITE, CONTINUE_NO_1);
    continue_back_put(YES, V_GRAY, CONTINUE_YES_2);
    continue_back_put(NO, V_GRAY, CONTINUE_NO_2);

    graph_accesspage_func(0);
    continue_back_2xscale_to_front(RES_X / 4, PLAYFIELD_TOP, CONTINUE_TITLE_W, TITLE);

    continue_choice_render(true);
    let mut sel = true;
    unsafe {
        input_ok = false;
        paused = false;
        input_shot = false;
        input_reset_sense();

        // If we don't, we quit back to the main menu anyway.
        resident_continue_use();
        if resident.score_highest < score as i32 {
            resident.score_highest = score as i32;
        }
        resident.score = 0;
        resident.rem_lives = resident.credit_lives_extra + 2;
        pellet_speed_lower(-2, -5);

        loop {
            input_sense(false);
            frame += 1;
            frame_delay(1);

            if input_ok || input_shot {
                if sel {
                    resident.snd_need_init = 0;
                    game_switch_binary();
                    resident.point_value = 0;
                    execl(BINARY_MAIN_CAPS);
                }
                break;
            }
            if frame > 3000 {
                break;
            }
            if paused {
                player_is_hit = false;
                paused = false;
                return false;
            }
            if input_up {
                sel = true;
                continue_choice_render(true);
            }
            if input_down {
                sel = false;
                continue_choice_render(false);
            }
        }

        // no_continue:
        player_is_hit = false;
        paused = false;
        continues_total = 0;
    }
    mdrv2_bgm_stop();
    false
}
