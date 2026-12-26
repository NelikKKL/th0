//! Port of th01/main/stage/item.hpp + item.cpp: bomb and point items.

use super::stageobj::cards;
use crate::pc98::*;
use crate::th01::common::BOMBS_MAX;
use crate::th01::formats::ptn::ptn_sloppy_unput_16;
use crate::th01::formats::ptn_main::{ptn_put_8, ptn_unput_8};
use crate::th01::hardware::egcrect::{
    egc_copy_rect_1_to_0_16, egc_copy_rect_1_to_0_16_word_w,
};
use crate::th01::hardware::graph::graph_putsa_fx;
use crate::th01::main::hud::hud::{hud_bombs_put, hud_score_and_cardcombo_render};
use crate::th01::main::player::player::*;
use crate::th01::main::playfld::*;
use crate::th01::main::shape::{shape_circle_put, shape_circle_sloppy_unput};
use crate::th01::math::str_val::str_right_aligned_from_uint16;
use crate::th01::resident::{rem_bombs, resident, score};
use crate::th01::snd::mdrv2::mdrv2_se_play;
use crate::th01::sprites::main_ptn::{PTN_ITEM_BOMB, PTN_ITEM_POINT};
use crate::th01::v_colors::V_WHITE;

const ITEM_W: pixel_t = 32; // PTN_W
const ITEM_H: pixel_t = 32; // PTN_H
const GLYPH_H: pixel_t = 16;

const POINT_CAP: u16 = 65530;
const POINT_CAP_DIGITS: u16 = 5;

// Shift-JIS, NUL-terminated
const BOMB_COLLECT_1: &[u8] = b"Bomb\0";
const BOMB_COLLECT_2: &[u8] = b"Extend!!\0";
const BOMB_COLLECT_CAP: &[u8] = &[0x82, 0x50, 0xE4, 0xDD, 0x00]; // "１萬"

const BOMB_COLLECT_1_W: pixel_t = 4 * 8;
const BOMB_COLLECT_2_W: pixel_t = 8 * 8;
const POINT_COLLECT_W: pixel_t = POINT_CAP_DIGITS as pixel_t * 8;

pub const IF_FREE: u8 = 0;
pub const IF_SPLASH: u8 = 1;
pub const IF_FALL: u8 = 2;
pub const IF_BOUNCE: u8 = 3;
pub const IF_COLLECTED: u8 = 99;
pub const IF_COLLECTED_OVER_CAP: u8 = 100;

#[derive(Clone, Copy)]
pub struct item_t {
    // Also overloaded for the text popup shown when the item is collected.
    pub left: screen_x_t,
    pub top: screen_y_t,
    pub velocity_y: pixel_t,
    pub flag: u8,
    /// `splash_radius` during IF_SPLASH, `collect_time` during ≥IF_COLLECTED
    pub flag_state: u8,
}

const ITEM_NONE: item_t = item_t { left: 0, top: 0, velocity_y: 0, flag: IF_FREE, flag_state: 0 };

pub const ITEM_BOMB_COUNT: usize = 4;
pub const ITEM_POINT_COUNT: usize = 10;

pub static mut items_bomb: [item_t; ITEM_BOMB_COUNT] = [ITEM_NONE; ITEM_BOMB_COUNT];
pub static mut items_point: [item_t; ITEM_POINT_COUNT] = [ITEM_NONE; ITEM_POINT_COUNT];

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Bomb,
    Point,
}

fn item_add(items: &mut [item_t], from_card_slot: usize) {
    let Some(item) = items.iter_mut().find(|item| item.flag == IF_FREE) else { return };
    unsafe {
        item.left = cards.left[from_card_slot];
        item.top = cards.top[from_card_slot];
    }
    item.flag = IF_SPLASH;
    item.velocity_y = 2;
    item.flag_state = 4;
}

/// Spawns a new bomb item from the position of the card in the given slot.
pub fn items_bomb_add(from_card_slot: usize) {
    unsafe { item_add(&mut items_bomb, from_card_slot) };
}

/// Spawns a new point item from the position of the card in the given slot.
pub fn items_point_add(from_card_slot: usize) {
    unsafe { item_add(&mut items_point, from_card_slot) };
}

impl item_t {
    fn is_visible(&self) -> bool {
        self.flag > IF_SPLASH && self.flag < IF_COLLECTED
    }

    fn hits_player(&self) -> bool {
        let player = unsafe { player_left };
        self.left > (player - (PLAYER_W - (ITEM_W / 4)))
            && self.left < (player + (PLAYER_W - (ITEM_W / 4)))
            && self.top > (player_top - (PLAYER_H - (ITEM_H / 4)))
            && self.is_visible()
    }

    fn collect_init(&mut self) {
        ptn_sloppy_unput_16(self.left, self.top);
        self.velocity_y = -2;
        self.flag_state = 16;
        self.top = self.top.min(PLAYFIELD_BOTTOM - ITEM_H);
    }

    fn bomb_hittest(&mut self) {
        if !self.hits_player() {
            return;
        }
        self.collect_init();
        unsafe {
            if (rem_bombs as i16) < BOMBS_MAX {
                rem_bombs += 1;
                hud_bombs_put(rem_bombs as i16 - 1);
                self.flag = IF_COLLECTED;
            } else {
                score = score.wrapping_add(10000);
                hud_score_and_cardcombo_render();
                self.flag = IF_COLLECTED_OVER_CAP;
            }
        }
        mdrv2_se_play(15);
    }

    fn point_hittest(&mut self) {
        if !self.hits_player() {
            return;
        }
        self.collect_init();
        unsafe {
            // Well… that's one way to prevent an unsigned 16-bit overflow.
            if resident.point_value < 59999 {
                resident.point_value +=
                    if resident.point_value < 10000 { 1000 } else { 10000 };
            }
            if resident.point_value >= 60000 {
                resident.point_value = POINT_CAP;
            }
            score = score.wrapping_add(resident.point_value as u32);
        }
        hud_score_and_cardcombo_render();
        self.flag = IF_COLLECTED_OVER_CAP;
        mdrv2_se_play(15);
    }

    fn bomb_collect_2_left(&self) -> screen_x_t {
        // Line 2 is centered relative to line 1.
        (self.left - ((BOMB_COLLECT_2_W - BOMB_COLLECT_1_W) / 2))
            .max(PLAYFIELD_LEFT)
            .min(PLAYFIELD_RIGHT - BOMB_COLLECT_2_W)
    }

    fn bomb_collect_update_and_render(&mut self) {
        egc_copy_rect_1_to_0_16(self.left, self.top, BOMB_COLLECT_1_W, GLYPH_H);
        if self.flag == IF_COLLECTED {
            egc_copy_rect_1_to_0_16(
                self.bomb_collect_2_left(), self.top + GLYPH_H, BOMB_COLLECT_2_W, GLYPH_H,
            );
        }
        self.top += self.velocity_y;
        self.flag_state -= 1;
        if self.flag_state == 0 {
            self.flag = IF_FREE;
            return;
        }
        let col = V_WHITE as i16;
        if self.flag == IF_COLLECTED {
            graph_putsa_fx(self.left, self.top, col, BOMB_COLLECT_1);
            graph_putsa_fx(
                self.bomb_collect_2_left(), self.top + GLYPH_H, col, BOMB_COLLECT_2,
            );
        } else {
            graph_putsa_fx(self.left, self.top, col, BOMB_COLLECT_CAP);
        }
    }

    fn point_collect_update_and_render(&mut self) {
        let left = self.left.min(PLAYFIELD_RIGHT - POINT_COLLECT_W);

        egc_copy_rect_1_to_0_16_word_w(left, self.top, POINT_COLLECT_W, GLYPH_H);
        self.top += self.velocity_y;
        self.flag_state -= 1;
        if self.flag_state == 0 {
            self.flag = IF_FREE;
            return;
        }
        let mut str_ = [0u8; POINT_CAP_DIGITS as usize + 1];
        let value = unsafe { resident.point_value };
        str_right_aligned_from_uint16(&mut str_, value, POINT_CAP_DIGITS);
        graph_putsa_fx(left, self.top, V_WHITE as i16, &str_);
    }

    fn bounce_update(&mut self, kind: Kind, ptn_id: i16) {
        self.top += self.velocity_y;
        self.velocity_y += 1;
        if self.top >= PLAYFIELD_BOTTOM {
            self.flag = IF_FREE;
            if kind == Kind::Point {
                unsafe { resident.point_value = 0 };
            }
            return;
        }
        ptn_put_8(self.left, self.top, ptn_id);
    }

    fn unput_update_render(&mut self, kind: Kind) {
        let ptn_id = match kind {
            Kind::Bomb => {
                self.bomb_hittest();
                PTN_ITEM_BOMB
            }
            Kind::Point => {
                self.point_hittest();
                PTN_ITEM_POINT
            }
        };

        match self.flag {
            IF_SPLASH => {
                let x = self.left + (ITEM_W / 2);
                let y = self.top + (ITEM_H / 2);

                shape_circle_sloppy_unput(x, y, self.flag_state as pixel_t, 0x08);
                self.flag_state += 4;
                if self.flag_state >= 48 {
                    self.flag = IF_FALL;
                    return;
                }
                shape_circle_put(x, y, self.flag_state as pixel_t, V_WHITE, 0x08);
            }
            IF_FALL => {
                ptn_unput_8(self.left, self.top, ptn_id);
                self.top += self.velocity_y;
                if self.top >= (PLAYFIELD_BOTTOM - ITEM_H) {
                    self.velocity_y = -8;
                    self.flag = IF_BOUNCE;
                    self.bounce_update(kind, ptn_id);
                    return;
                }
                ptn_put_8(self.left, self.top, ptn_id);
            }
            IF_BOUNCE => {
                ptn_unput_8(self.left, self.top, ptn_id);
                self.bounce_update(kind, ptn_id);
            }
            IF_COLLECTED | IF_COLLECTED_OVER_CAP => match kind {
                Kind::Bomb => self.bomb_collect_update_and_render(),
                Kind::Point => self.point_collect_update_and_render(),
            },
            _ => {}
        }
    }
}

pub fn items_render() {
    unsafe {
        for item in items_bomb.iter().filter(|item| item.is_visible()) {
            ptn_put_8(item.left, item.top, PTN_ITEM_BOMB);
        }
        for item in items_point.iter().filter(|item| item.is_visible()) {
            ptn_put_8(item.left, item.top, PTN_ITEM_POINT);
        }
    }
}

pub fn items_reset() {
    unsafe {
        for item in items_bomb.iter_mut().chain(items_point.iter_mut()) {
            item.flag = IF_FREE;
        }
    }
}

pub fn items_unput_update_render() {
    unsafe {
        for item in items_bomb.iter_mut().filter(|item| item.flag != IF_FREE) {
            item.unput_update_render(Kind::Bomb);
        }
        for item in items_point.iter_mut().filter(|item| item.flag != IF_FREE) {
            item.unput_update_render(Kind::Point);
        }
    }
}
