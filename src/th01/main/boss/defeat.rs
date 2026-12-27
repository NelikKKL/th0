//! Port of th01/main/boss/defeat.hpp + defeat.cpp

use super::boss::SINGYOKU_H;
use super::entity_a::boss_entity_0;
use super::palette::boss_post_defeat_palette;
use crate::pc98::*;
use crate::planar::*;
use crate::th01::formats::ptn_main::ptn_put_8;
use crate::th01::hardware::egcrect::egc_copy_rect_1_to_0_16;
use crate::th01::hardware::frmdelay::frame_delay;
use crate::th01::hardware::graph::*;
use crate::th01::hardware::grp2xscs::{graph_glyphrow_2xscale_1_to_0, graph_glyphrow_put};
use crate::th01::hardware::input::*;
use crate::th01::hardware::input_mf::*;
use crate::th01::hardware::scrollup::z_vsync_wait_and_scrollup;
use crate::th01::main::player::orb::*;
use crate::th01::main::player::player::player_put_default;
use crate::th01::main::stage::stageobj::scene_init_and_load;
use crate::th01::main_01::{input_reset_sense, input_sense, stage_cleared};
use crate::th01::resident::route;
use crate::th01::shiftjis::routesel::*;
use crate::th01::snd::mdrv2::mdrv2_se_play;
use crate::th01::sprites::main_ptn::PTN_ORB;
use crate::th01::v_colors::V_WHITE;

pub const COL_MAKAI: vc2 = 1;
pub const COL_JIGOKU: vc2 = 3;

fn grcg_whiteline(y: screen_y_t) {
    let mut vo = vram_offset_muldiv(0, y);
    grcg_setcolor_rmw(V_WHITE);
    for _x in 0..(ROW_SIZE / 2) {
        grcg_put(vo, 0xFFFFu16);
        vo = vo.wrapping_add(2);
    }
    grcg_off_func();
}

fn z_palette_show_current() {
    let pal = unsafe { z_Palettes };
    z_palette_set_all_show(&pal);
}

/// Grows white lines from [start_y], then fades from white to
/// [boss_post_defeat_palette].
fn defeat_animate(start_y: screen_y_t, line_distance: pixel_t, out_interval: i16, in_interval: i16) {
    let mut frame: i16 = 0;

    z_vsync_wait_and_scrollup(0);

    let mut top = start_y;
    let mut bottom = start_y;
    loop {
        if top >= 0 {
            grcg_whiteline(top);
        }
        if bottom <= (RES_Y - 1) {
            grcg_whiteline(bottom);
        }
        top -= line_distance;
        bottom += line_distance;
        frame += 1;
        if top < 0 && bottom > (RES_Y - 1) {
            break;
        }
        if (frame % out_interval) == 0 {
            unsafe {
                for col in z_Palettes.colors.iter_mut() {
                    for comp in 0..3 {
                        let c = col.v(comp);
                        if c < 0xF {
                            col.set_v(comp, c + 1);
                        }
                    }
                }
            }
            z_palette_show_current();
        }
        frame_delay(1);
    }

    frame = 0;
    let white = RGB4 { r: 0xF, g: 0xF, b: 0xF };
    z_palette_set_all_show(&Palette4 { colors: [white; COLOR_COUNT] });

    // Unblit all white lines and return to the regular stage background
    graph_accesspage_func(1);
    graph_copy_accessed_page_to_other();
    graph_accesspage_func(0);

    // Reimu might not have been standing still, after all.
    player_put_default();

    loop {
        frame += 1;
        let mut components_done = 0;
        if (frame % in_interval) == 0 {
            unsafe {
                let target = boss_post_defeat_palette;
                for (i, col) in z_Palettes.colors.iter_mut().enumerate() {
                    for comp in 0..3 {
                        let c = col.v(comp);
                        if c > target.colors[i].v(comp) {
                            col.set_v(comp, c - 1);
                        } else {
                            components_done += 1;
                        }
                    }
                }
            }
            z_palette_show_current();
        }
        if components_done >= (COLOR_COUNT * 3) {
            break;
        }
        frame_delay(1);
    }
}

/// Highlights the selected route.
fn route_render(col_sel: vc2, col_other: vc2) {
    let max = RGB4::max() as svc_comp2;
    z_palette_set_show(col_sel, max, max, max);
    z_palette_set_show(col_other, 0x9, 0x9, 0x9);
}

const fn w(str_: &[u8]) -> pixel_t {
    (str_.len() - 1) as pixel_t * 8
}

/// SinGyoku's version of the defeat animation, followed by the route selection
/// and marking the stage as cleared.
pub fn singyoku_defeat_animate_and_select_route() {
    const MAKAI_TOP: screen_y_t = 250;
    const JIGOKU_TOP: screen_y_t = 300;
    const CURSOR_LEFT: screen_x_t = 128;

    let start_y = unsafe { boss_entity_0.cur_top } + (SINGYOKU_H / 2);
    defeat_animate(start_y, 1, 15, 15);

    unsafe {
        for col in z_Palettes.colors.iter_mut() {
            for comp in 0..3 {
                let c = col.v(comp);
                if c > 0 {
                    col.set_v(comp, (c - 0x4).max(0));
                }
            }
        }
        let max = RGB4::max() as svc_comp2;
        z_palette_set_show(V_WHITE, max, max, max);
    }
    z_palette_show_current();

    graph_accesspage_func(1);
    z_graph_clear();
    graph_glyphrow_put(0, V_WHITE as i16, ROUTE_SEL_1);
    graph_glyphrow_put(2, V_WHITE as i16, ROUTE_SEL_2);
    graph_glyphrow_put(4, V_WHITE as i16, ROUTE_SEL_3);
    graph_glyphrow_put(6, COL_MAKAI as i16, ROUTE_SEL_4);
    graph_glyphrow_put(8, COL_JIGOKU as i16, ROUTE_SEL_5);
    graph_accesspage_func(0);
    route_render(COL_MAKAI, COL_JIGOKU);

    graph_glyphrow_2xscale_1_to_0(64, 64, 0, w(ROUTE_SEL_1));
    graph_glyphrow_2xscale_1_to_0(32, 96, 2, w(ROUTE_SEL_2));
    graph_glyphrow_2xscale_1_to_0(32, 180, 4, w(ROUTE_SEL_3));
    graph_glyphrow_2xscale_1_to_0(256, MAKAI_TOP, 6, w(ROUTE_SEL_4));
    graph_glyphrow_2xscale_1_to_0(256, JIGOKU_TOP, 8, w(ROUTE_SEL_5));
    graph_copy_accessed_page_to_other();
    ptn_put_8(CURSOR_LEFT, MAKAI_TOP, PTN_ORB);

    let mut jigoku = false;
    unsafe {
        input_shot = false;
        input_ok = false;
    }
    input_reset_sense();
    let mut holding_up = false;
    let mut holding_down = false;

    frame_delay(50);

    loop {
        input_sense(false);
        let (up, down, confirm) = unsafe { (input_up, input_down, input_shot || input_ok) };
        if (up && !holding_up) || (down && !holding_down) {
            let (old_top, new_top) = if jigoku {
                (JIGOKU_TOP, MAKAI_TOP)
            } else {
                (MAKAI_TOP, JIGOKU_TOP)
            };
            egc_copy_rect_1_to_0_16(CURSOR_LEFT, old_top, ORB_W, ORB_H);
            ptn_put_8(CURSOR_LEFT, new_top, PTN_ORB);
            jigoku = !jigoku;
            if jigoku {
                route_render(COL_JIGOKU, COL_MAKAI);
            } else {
                route_render(COL_MAKAI, COL_JIGOKU);
            }
        }
        holding_up = up;
        holding_down = down;
        if confirm {
            mdrv2_se_play(4);
            break;
        }
        frame_delay(5);
    }

    scene_init_and_load(if jigoku { 2 } else { 1 });

    unsafe {
        route = jigoku as i8;
        stage_cleared = true;
        player_is_hit = true;
    }
}

/// The regular boss defeat animation; also marks the stage as cleared.
pub fn boss_defeat_animate() {
    let start_y = unsafe { orb_cur_top } + (ORB_H / 2);
    defeat_animate(start_y, 2, 7, 5);
    unsafe {
        stage_cleared = true;
        player_is_hit = true;
    }
}
