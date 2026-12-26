//! Port of th01/main/stage/card.hpp + card.cpp
//!
//! TODO(port): items and the score HUD are stubs at the end of this file.

use super::stageobj::*;
use crate::libs::master_lib::random::irand;
use crate::pc98::*;
use crate::th01::common::STAGES_PER_SCENE;
use crate::th01::hardware::egcrect::egc_copy_rect_1_to_0_16_word_w;
use crate::th01::hardware::graph::{graph_accesspage_func, graph_putsa_fx};
use crate::th01::hardware::grppsafx::FX_WEIGHT_BOLD;
use crate::th01::hardware::input_mf::player_is_hit;
use crate::th01::main::bullet::pellet::*;
use crate::th01::main::player::orb::*;
use crate::th01::main_01::*;
use crate::th01::math::str_val::str_from_positive_int16;
use crate::th01::math::subpixel::to_sp;
use crate::th01::rank::*;
use crate::th01::resident::rank;
use crate::th01::snd::mdrv2::mdrv2_se_play;
use crate::th01::sprites::pellet::{PELLET_H, PELLET_W};
use crate::th01::v_colors::V_WHITE;

pub const CARD_FLIP_CYCLE_INITIAL_MAX: u8 = 60;
pub const CARD_FLIP_CYCLE_MAX: u8 = 140;
pub const CARD_SCORE_CAP: u32 = 25600;

pub static mut card_flip_cycle: u8 = 0;

/// Processes any collision between a card and the Orb. Score points are
/// granted in relation to the [stage_id].
pub fn cards_hittest(stage_id: i16) {
    unsafe {
        for i in 0..cards.count as usize {
            let delta_x = (cards.left[i] - orb_cur_left).unsigned_abs();
            let delta_y = (cards.top[i] - orb_cur_top).unsigned_abs();
            let alive = cards.flag[i] == CARD_ALIVE;

            let hit = (delta_x < STAGEOBJ_ORB_DISTANCE_X as u16
                && delta_y < STAGEOBJ_ORB_DISTANCE_Y as u16
                && alive)
                || (test_damage && alive)
                || (bomb_damaging
                    && (bomb_frame % cards.count as u32) == i as u32
                    && (irand() % 4) != 0
                    && alive);
            if !hit {
                continue;
            }

            cards.flag[i] = CARD_FLIPPING;
            let combo_squared = cardcombo_cur.wrapping_mul(cardcombo_cur) as i32 as u32;
            let factor: u32 = if rank as rank_t == RANK_LUNATIC { 35 } else { 20 };
            let base = (((stage_id / 5) * 100) + 100) as u32;
            cards.score[i] = base
                .wrapping_add(combo_squared.wrapping_mul(factor))
                .min(CARD_SCORE_CAP);
            score += cards.score[i] as i32;
            cardcombo_cur += 1;
            if cardcombo_max < cardcombo_cur {
                cardcombo_max = cardcombo_cur;
            }
            hud_score_and_cardcombo_render();

            let cycle = card_flip_cycle;
            card_flip_cycle = card_flip_cycle.wrapping_add(1);
            if (cycle % 10) == 0 {
                if card_flip_cycle >= CARD_FLIP_CYCLE_MAX {
                    card_flip_cycle = 1;
                    if bomb_damaging {
                        items_point_add(i);
                    } else {
                        items_bomb_add(i);
                    }
                } else {
                    items_point_add(i);
                }
            }
            mdrv2_se_play(2);
        }
    }
}

const CARD_SCORE_CAP_DIGITS: usize = 5;
const CARD_SCORE_W: pixel_t = CARD_SCORE_CAP_DIGITS as pixel_t * 8; // GLYPH_HALF_W

// The score animation lags behind the card-flipping animation
const SCORE_CEL_DELAY_FRAMES: i16 = CARD_FRAMES_PER_CEL / 2;
const KEYFRAME_SCORE_FIRST: i16 = card_first_frame_of(CARD_CEL_EDGE) + SCORE_CEL_DELAY_FRAMES;
const KEYFRAME_SCORE_MOVE_UP: i16 =
    card_first_frame_of(CARD_CEL_BACK_HALF) + SCORE_CEL_DELAY_FRAMES;
const KEYFRAME_FLIP_DONE: i16 = card_first_frame_of(CARD_CEL_FLIPPED) + 1;
const KEYFRAME_SCORE_DONE: i16 = KEYFRAME_FLIP_DONE + SCORE_CEL_DELAY_FRAMES;

fn cards_score_render() {
    const OFFSET_TOP: pixel_t = (STAGEOBJ_H / 2) - (16 / 2); // GLYPH_H

    unsafe {
        for i in 0..cards.count as usize {
            let points = cards.score[i];
            let frame = cards.flip_frame[i];
            if points == 0 || frame <= (KEYFRAME_SCORE_FIRST - 1) {
                continue;
            }
            let popup_y: pixel_t = if frame > (KEYFRAME_SCORE_MOVE_UP - 1) {
                frame - (KEYFRAME_SCORE_MOVE_UP - 1)
            } else {
                0
            };
            // ZUN bug: Should be >=.
            let offset_left: pixel_t = if points > 10000 {
                -8
            } else if points > 1000 {
                0
            } else {
                8
            };
            let left = cards.left[i] + offset_left;
            let top = cards.top[i] + OFFSET_TOP;

            if popup_y != 0 {
                egc_copy_rect_1_to_0_16_word_w(left, top - (popup_y - 1), CARD_SCORE_W, 16);
            }
            if frame >= KEYFRAME_SCORE_DONE {
                cards.score[i] = 0;
            } else {
                let mut str_ = [0u8; CARD_SCORE_CAP_DIGITS + 1];
                str_from_positive_int16(&mut str_, points as i16);
                graph_putsa_fx(left, top - popup_y, V_WHITE as i16 | FX_WEIGHT_BOLD, &str_);
            }
        }
    }
}

unsafe fn card_put_8(i: usize) {
    let cel = (cards.flip_frame[i] / CARD_FRAMES_PER_CEL) as usize;
    stageobj_put_bg_and_obj_8(
        cards.left[i],
        cards.top[i],
        CARD_ANIM[cards.hp[i] as usize][cel],
        i as i16,
    );
}

/// Also sets the [stage_cleared] flag if all cards were cleared, and fires
/// revenge pellets on Lunatic.
pub fn cards_update_and_render() {
    let mut cards_removed = 0;

    // ZUN bug: Called first, so the card sprites overlap the score popup.
    cards_score_render();

    unsafe {
        for i in 0..cards.count as usize {
            if cards.flag[i] == CARD_FLIPPING {
                if cards.flip_frame[i] < KEYFRAME_FLIP_DONE
                    && (cards.flip_frame[i] % CARD_FRAMES_PER_CEL) == 0
                {
                    graph_accesspage_func(1);
                    card_put_8(i);
                    graph_accesspage_func(0);
                    card_put_8(i);
                }
                cards.flip_frame[i] += 1;
                if cards.flip_frame[i] >= card_first_frame_of(CARD_CEL_FLIPPED) {
                    if rank as rank_t == RANK_LUNATIC && cards.flip_frame[i] == KEYFRAME_FLIP_DONE {
                        let group = if (stage_num as i16) < (STAGES_PER_SCENE * 2) {
                            PG_1_AIMED
                        } else {
                            PG_1_RANDOM_NARROW_AIMED
                        };
                        Pellets.add_group(
                            cards.left[i] + (STAGEOBJ_W / 2) - (PELLET_W / 2),
                            cards.top[i] + (STAGEOBJ_H / 2) - (PELLET_H / 2),
                            group,
                            to_sp(3.5),
                        );
                    }
                    if cards.flip_frame[i] >= card_first_frame_of(CARD_CELS) {
                        if cards.hp[i] == 0 {
                            cards.flag[i] = CARD_REMOVED;
                        } else {
                            cards.flag[i] = CARD_ALIVE;
                            cards.hp[i] -= 1;
                        }
                        cards.flip_frame[i] = 0;
                    }
                }
            }
            if cards.flag[i] == CARD_REMOVED {
                cards_removed += 1;
            }
        }
        if cards_removed == cards.count {
            stage_cleared = true;
            player_is_hit = true;
        }
    }
}

// Not ported yet
// --------------

/// hud.cpp
fn hud_score_and_cardcombo_render() {
    crate::todo_stub!("hud_score_and_cardcombo_render (hud.cpp)");
}

/// item.cpp
fn items_point_add(card: usize) {
    crate::todo_stub!("items_point_add (item.cpp)");
}

/// item.cpp
fn items_bomb_add(card: usize) {
    crate::todo_stub!("items_bomb_add (item.cpp)");
}
