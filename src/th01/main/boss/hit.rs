//! Port of th01/main/boss/hit.cpp

use super::boss::BOSS_HIT_INVINCIBILITY_FRAMES;
use super::palette::boss_palette_show;
use crate::pc98::*;
use crate::th01::hardware::graph::z_palette_set_show;
use crate::th01::main::hud::hp::hud_hp_decrement;
use crate::th01::main::hud::hud::hud_score_and_cardcombo_render;
use crate::th01::main::player::bomb_d_f::bomb_deals_damage;
use crate::th01::main::player::orb::*;
use crate::th01::main::player::shot::Shots;
use crate::th01::main::playfld::*;
use crate::th01::main_01::test_damage;
use crate::th01::resident::{frame_rand, score};
use crate::th01::snd::mdrv2::mdrv2_se_play;

fn z_palette_flash_colors(colors: &[vc2]) {
    let max = RGB4::max() as svc_comp2;
    for &col in colors {
        z_palette_set_show(col, max, max, max);
    }
}

/// Processes collisions between the Orb and a boss, and the resulting
/// invincibility of the latter. [shot_hitbox] is (left, top, width, height),
/// with the sizes excluding the shot sprite. The caller has to increment
/// [invincibility_frame].
#[allow(clippy::too_many_arguments)]
pub fn boss_hit_update_and_render(
    invincibility_frame: &mut i16,
    is_invincible: &mut bool,
    hp: &mut i16,
    invincibility_flash_colors: &[vc2],
    hit_score: i16,
    hit_callback: fn(),
    colliding_with_orb: bool,
    shot_hitbox: (screen_x_t, screen_y_t, pixel_t, pixel_t),
) {
    unsafe {
        if test_damage {
            *hp -= 1;
            test_damage = false;
            hud_hp_decrement(*hp);
        }

        let (left, top, w, h) = shot_hitbox;
        Shots.hittest_boss(left, top, w, h);

        if (colliding_with_orb && !*is_invincible) || bomb_deals_damage(frame_rand) {
            *invincibility_frame = 0;
            z_palette_flash_colors(invincibility_flash_colors);
            *hp -= 1;
            *is_invincible = true;

            if orb_velocity_x == OVX_4_LEFT || orb_velocity_x == OVX_8_LEFT {
                orb_velocity_x = OVX_4_RIGHT;
            } else if orb_velocity_x == OVX_4_RIGHT || orb_velocity_x == OVX_8_RIGHT {
                orb_velocity_x = OVX_4_LEFT;
            } else if orb_cur_left < (PLAYFIELD_CENTER_X - (ORB_W / 2)) {
                orb_velocity_x = OVX_4_RIGHT;
            } else {
                orb_velocity_x = OVX_4_LEFT;
            }
            score = score.wrapping_add(hit_score as u32);
            hud_score_and_cardcombo_render();
            mdrv2_se_play(3);
            hit_callback();
            hud_hp_decrement(*hp);
        }
    }

    if *is_invincible && *invincibility_frame < BOSS_HIT_INVINCIBILITY_FRAMES {
        if (*invincibility_frame % 4) == 2 {
            z_palette_flash_colors(invincibility_flash_colors);
        } else if (*invincibility_frame % 4) == 0 {
            boss_palette_show();
        }
    } else if *invincibility_frame > BOSS_HIT_INVINCIBILITY_FRAMES {
        // ZUN bug: Done even if the boss wasn't hit.
        boss_palette_show();
        *invincibility_frame = 0;
        *is_invincible = false;
    }
}
