//! Port of th01/main/player/bomb.hpp + bomb.cpp. The globals of the header are
//! defined in main_01.rs.
//!
//! TODO(port): `bomb_deals_damage()` comes with the bosses.

use super::player::*;
use crate::pc98::*;
use crate::planar::PL_B;
use crate::th01::formats::grc::{grc_load, grc_put_8, grc_sloppy_unput, GRC_IMAGES_PER_SLOT};
use crate::th01::formats::ptn_main::ptn_put_8;
use crate::th01::hardware::graph::*;
use crate::th01::hardware::grpinv32::graph_invert_32x32_8;
use crate::th01::hardware::scrollup::z_vsync_wait_and_scrollup;
use crate::th01::main::bullet::pellet::Pellets;
use crate::th01::main::stage::palette::stage_palette;
use crate::th01::main_01::bomb_damaging;
use crate::th01::math::polar::{polar_x, polar_y};
use crate::th01::snd::mdrv2::mdrv2_se_play;
use crate::th01::sprites::main_grc::{GRC_SLOT_BOMB_KUJI_1, GRC_SLOT_BOMB_KUJI_2};
use crate::th01::sprites::main_ptn::PTN_MIKO_L_CAST;
use crate::th01::v_colors::V_WHITE;

const KUJI_W: pixel_t = 32;
const KUJI_H: pixel_t = 32;

const KUJI_CENTER_X: screen_x_t = (RES_X / 2) - (KUJI_W / 2);
const KUJI_CENTER_Y: screen_y_t = (RES_Y / 2) - (KUJI_H / 2);
const SQUARE_CENTER_X: screen_x_t = (RES_X / 2) - (32 / 2);
const SQUARE_CENTER_Y: screen_y_t = (RES_Y / 2) - (32 / 2);

const KUJI_COUNT: usize = 9;
const KUJI_RINGS: usize = 2;
const SQUARE_RING: u8 = 16;

const KEYFRAME_ACTIVE: i16 = 50;
const KEYFRAME_DONE: i16 = 140;

pub fn bomb_kuji_load() {
    grc_load(GRC_SLOT_BOMB_KUJI_1, "kuzi1.grc");
    grc_load(GRC_SLOT_BOMB_KUJI_2, "kuzi2.grc");
}

const fn rgb(r: i8, g: i8, b: i8) -> RGB4 {
    RGB4 { r, g, b }
}

fn palette_flash_peak() -> Palette4 {
    let mut pal = Palette4 { colors: [rgb(0xD, 0xD, 0xF); COLOR_COUNT] };
    pal.colors[0] = rgb(0xF, 0xF, 0xF);
    pal.colors[7] = rgb(0xF, 0xF, 0xF); // V_WHITE
    pal.colors[15] = rgb(0x6, 0x6, 0xF);
    pal
}

const BLACK: Palette4 = Palette4 { colors: [rgb(0, 0, 0); COLOR_COUNT] };

// `static` variables of the original function
static mut palette_white: Palette4 = BLACK;
static mut palette_flash_bright: Palette4 = BLACK;
static mut white_to_blue_speed: svc_comp_t = 0;
static mut kuji_left: [screen_x_t; (KUJI_COUNT * KUJI_RINGS) + 9] = [0; 27];
static mut kuji_top: [screen_y_t; (KUJI_COUNT * KUJI_RINGS) + 9] = [0; 27];

fn kuji_radius(frame: i16, ring_offset: usize) -> pixel_t {
    // Yup, this becomes negative near KEYFRAME_ACTIVE.
    500 - (ring_offset as i16 * 10) - ((frame + 60) * 4)
}

unsafe fn square_invert(frame: i16, factor: i16, angle: u8) {
    let radius = (frame - KEYFRAME_ACTIVE) * factor;
    kuji_left[0] = polar_x(SQUARE_CENTER_X, radius, angle as i32);
    kuji_top[0] = polar_y(SQUARE_CENTER_Y, radius, angle as i32);
    graph_invert_32x32_8(kuji_left[0], kuji_top[0], PL_B);
}

unsafe fn kuji_rings_update_and_render(frame: i16) {
    let mut angle = frame as u8;

    for ring in 0..KUJI_RINGS {
        let ring_offset = ring * KUJI_COUNT;
        for i in ring_offset..(ring_offset + KUJI_COUNT) {
            grc_sloppy_unput(kuji_left[i], kuji_top[i]);

            let radius = kuji_radius(frame, ring_offset);
            kuji_left[i] = polar_x(KUJI_CENTER_X, radius, angle as i32);
            kuji_top[i] = polar_y(KUJI_CENTER_Y, radius, angle as i32);

            let (slot, image) = if (ring_offset + GRC_IMAGES_PER_SLOT) != i {
                (GRC_SLOT_BOMB_KUJI_1, (i - ring_offset) as i16)
            } else {
                (GRC_SLOT_BOMB_KUJI_2, 0)
            };
            grc_put_8(kuji_left[i], kuji_top[i], slot, image, V_WHITE);
            angle = angle.wrapping_add((0x100 / KUJI_COUNT) as u8);
        }
        angle = (frame as u8).wrapping_neg();
    }
}

/// Renders the given [frame] of the bomb animation, and applies any
/// frame-specific game state modifications. Returns true once the animation is
/// done.
pub fn bomb_update_and_render(frame: i16) -> bool {
    unsafe {
        player_invincible = true;

        if frame == 0 {
            Pellets.decay();
            ptn_put_8(player_left, player_top, PTN_MIKO_L_CAST);

            for col in 0..COLOR_COUNT {
                for comp in 0..3 {
                    let c = z_Palettes.colors[col].v(comp);
                    let bright = if c > 0x0A {
                        if comp == 2 { 0x0F } else { 0x0D }
                    } else {
                        c + comp as svc_comp_t
                    };
                    palette_white.colors[col].set_v(comp, c);
                    palette_flash_bright.colors[col].set_v(comp, bright);
                }
            }
            white_to_blue_speed = -1;
        } else if frame < KEYFRAME_ACTIVE {
            if (frame % 2) == 0 {
                let white = palette_white.colors[V_WHITE as usize];
                z_palette_set_show(
                    V_WHITE,
                    (white.r + white_to_blue_speed) as svc_comp2,
                    (white.g + white_to_blue_speed) as svc_comp2,
                    white.b as svc_comp2,
                );
            }
            if (frame % 4) == 0 {
                if ((frame % 80) / 40) == 0 {
                    white_to_blue_speed -= 1;
                } else {
                    white_to_blue_speed += 1;
                }
            }
            if (frame % 2) == 0 {
                kuji_rings_update_and_render(frame);
            }
            if (frame % 30) == 0 {
                mdrv2_se_play(8);
            }
            if (frame % 10) == 0 {
                Pellets.decay();
            }
        } else if frame == KEYFRAME_ACTIVE {
            for i in 0..(KUJI_COUNT * KUJI_RINGS) {
                grc_sloppy_unput(kuji_left[i], kuji_top[i]);
            }
            bomb_damaging = true;
        } else if frame < KEYFRAME_DONE {
            if (frame % 10) == 0 {
                mdrv2_se_play(9);
            }
            if (frame % 4) == 0 {
                z_palette_set_all_show(&palette_flash_peak());
            } else if (frame % 4) == 2 {
                let pal = palette_flash_bright;
                z_palette_set_all_show(&pal);
            }

            // The shake
            match frame % 16 {
                0 => z_vsync_wait_and_scrollup(RES_Y - 8),
                4 | 12 => z_vsync_wait_and_scrollup(RES_Y),
                8 => z_vsync_wait_and_scrollup(RES_Y - 16),
                _ => {}
            }

            for i in 0..SQUARE_RING {
                let angle = i.wrapping_mul((0x100 / SQUARE_RING as u16) as u8);
                square_invert(frame, 6, angle);
                square_invert(frame, 7, angle);
                square_invert(frame, 8, angle);
            }

            if (frame % 20) == 0 {
                for col in 0..COLOR_COUNT {
                    for comp in 0..3 {
                        let c = palette_flash_bright.colors[col].v(comp);
                        if c < 0x0F {
                            palette_flash_bright.colors[col].set_v(comp, c + 1);
                        }
                    }
                }
            }
        } else if frame == KEYFRAME_DONE {
            z_vsync_wait_and_scrollup(0);

            graph_accesspage_func(1);
            graph_copy_accessed_page_to_other();
            graph_accesspage_func(0);

            let pal = stage_palette;
            z_palette_set_all_show(&pal);

            player_invincibility_time = 100;
            bomb_damaging = false;
            return true;
        }
    }
    false
}
