//! Port of th01/main/player/player.hpp + player.cpp. The globals of the header
//! are defined in main_01.cpp in the original.
//!
//! TODO(port): the bomb animation, HUD updates and the timer extension are
//! stubs at the end of this file.

use super::super::bullet::pellet::Pellets;
use super::super::bullet::pellet_s::*;
use super::super::playfld::*;
use super::anim::{player_48x32, player_48x48};
use super::orb::*;
use super::r#move::*;
use super::shot::Shots;
use crate::libs::master_lib::random::irand;
use crate::pc98::*;
use crate::th01::common::BOMBS_MAX;
use crate::th01::formats::ptn::ptn_sloppy_unput_16;
use crate::th01::formats::ptn_main::{ptn_put_8, ptn_unput_8};
use crate::th01::hardware::egcrect::egc_copy_rect_1_to_0_16;
use crate::th01::hardware::frmdelay::frame_delay;
use crate::th01::hardware::input::*;
use crate::th01::hardware::input_mf::*;
use crate::th01::hardware::scrollup::z_vsync_wait_and_scrollup;
use crate::th01::main_01::*;
use crate::th01::rank::*;
use crate::th01::resident::rank;
use crate::th01::snd::mdrv2::mdrv2_se_play;
use crate::th01::sprites::main_ptn::*;

pub const PLAYER_W: pixel_t = 32;
pub const PLAYER_H: pixel_t = 32;

pub const PLAYER_LEFT_MIN: screen_x_t = PLAYFIELD_LEFT;
pub const PLAYER_LEFT_MAX: screen_x_t = PLAYFIELD_RIGHT - PLAYER_W;
pub const PLAYER_LEFT_START: screen_x_t = PLAYFIELD_CENTER_X - (PLAYER_W / 2);

pub const PLAYER_MISS_INVINCIBILITY_FRAMES: i16 = 150;

pub const player_top: screen_y_t = PLAYFIELD_BOTTOM - PLAYER_H;
pub static mut player_left: screen_x_t = 0;
pub static mut player_deflecting: bool = false;
pub static mut player_sliding: bool = false;
pub static mut player_invincible: bool = false;
pub static mut player_invincibility_time: i16 = 0;

pub fn player_center_x() -> screen_x_t {
    unsafe { player_left + (PLAYER_W / 2) }
}

pub fn player_center_y() -> screen_y_t {
    player_top + (PLAYER_H / 2)
}

pub fn player_right() -> screen_x_t {
    unsafe { player_left + PLAYER_W }
}

pub fn player_bottom() -> screen_y_t {
    player_top + PLAYER_H
}

// Durations
// ---------

const DASH_FRAMES_PER_CEL: i8 = 4;
const DASH_FRAMES: i8 = DASH_FRAMES_PER_CEL * 2; // DASH_CELS
const SLIDE_FRAMES: i8 = 12;
const SWING_FRAMES_PER_CEL: i8 = 3;
const SWING_FRAMES: i8 = 23;
const SHOTCOMBO_FRAMES_PER_CEL: i8 = 6;
const SHOTCOMBO_FRAMES: i16 = 19;

// .BOS sprite IDs
// ---------------

// miko_ac.bos
const C_SWING: i16 = 0;
const C_SWING_last: i16 = 7;
const C_L_FLIPKICK: i16 = 8;
const C_R_FLIPKICK: i16 = 14;
const C_L_SHOTCOMBO: i16 = 20;
const C_R_SHOTCOMBO: i16 = 24;

// miko_ac2.bos
const SLIDE_CELS: i16 = 2;
const C_L_SLIDE: i16 = 0;
const C_L_SLIDE_last: i16 = 1;
const C_R_SLIDE: i16 = 2;
const C_R_SLIDE_last: i16 = 3;
const C_L_SLIDEKICK: i16 = 4;
const C_R_SLIDEKICK: i16 = 5;

// Types
// -----

// [mode]
/// Standing still or dashing left or right.
const M_REGULAR: i8 = 0;
/// Regular shot while standing still or dashing.
const M_SHOOT: i8 = 1;
/// Stationary swing, or sliding left or right.
const M_SWING_OR_SLIDE: i8 = 2;
// First, second, and third special attacks in a potential combo.
const M_SPECIAL_FIRST: i8 = 3;
const M_SPECIAL_SECOND: i8 = 4;
const M_SPECIAL_THIRD: i8 = 5;

// [submode] as a direction (M_REGULAR, M_SHOOT, M_SWING_OR_SLIDE)
const SD_STATIONARY: i8 = INPUT_NONE as i8;
const SD_LEFT: i8 = INPUT_LEFT as i8;
const SD_RIGHT: i8 = INPUT_RIGHT as i8;
const SD_NO_ORB_REPEL_THEN_STATIONARY_BUG: i8 = INPUT_LEFT_RIGHT as i8;

const X_RIGHT: i8 = 0;
const X_LEFT: i8 = 1;

// [submode] as a special move (M_SPECIAL_*), ORed with X_RIGHT or X_LEFT
const SS_FLIPKICK_MOVING: i8 = 0;
const SS_FLIPKICK_STATIONARY: i8 = 2;
const SS_SLIDEKICK: i8 = 4;
const SS_SHOTCOMBO: i8 = 6;

// [bomb_flag]
const BF_NONE: i8 = 0;
const BF_START: i8 = 2;
const BF_ACTIVE: i8 = 3;

fn submode_special_is_flipkick(submode: i8, dir: i8) -> bool {
    submode == (SS_FLIPKICK_STATIONARY | dir) || submode == (SS_FLIPKICK_MOVING | dir)
}

/// Starts or continues a special combo, based on the currently held direction.
fn special_combo(dir: i8, same: u8, other: u8) -> i8 {
    let lr = unsafe { input_lr };
    if lr == other {
        SS_FLIPKICK_STATIONARY | dir
    } else if lr == same {
        SS_SLIDEKICK | dir
    } else {
        SS_FLIPKICK_MOVING | dir
    }
}

fn to_swing_cel(v: i8, frame_offset: i8) -> i16 {
    let frame = (v + frame_offset) as i16;
    C_SWING
        + (if frame >= SWING_FRAMES as i16 {
            C_SWING_last * SWING_FRAMES_PER_CEL as i16
        } else {
            frame
        }) / SWING_FRAMES_PER_CEL as i16
}

fn to_flipkick_cel(v: i8, frame_offset: i8, base: i16) -> i16 {
    let frame = (v + frame_offset) as i16;
    if frame < 4 {
        base
    } else {
        ((frame - 7) / 4) + base
    }
}

fn to_shotcombo_cel(v: i8, frame_offset: i8, base: i16) -> i16 {
    ((v + frame_offset) as i16 / SHOTCOMBO_FRAMES_PER_CEL as i16) + base
}

// Helper functions
// ----------------

fn player_shots_add_centered(distance_x_from_center: pixel_t) {
    unsafe {
        Shots.add(player_left + (PLAYER_W / 4) + distance_x_from_center, player_top);
    }
}

fn player_48_left_for(regular_left: screen_x_t) -> screen_x_t {
    regular_left - ((48 - PLAYER_W) / 2)
}

const PLAYER_48X48_TOP: screen_y_t = PLAYFIELD_BOTTOM - 48;

fn player_unput(cel: i16) {
    ptn_unput_8(unsafe { player_left }, player_top, cel);
}

pub fn player_put(cel: i16) {
    ptn_put_8(unsafe { player_left }, player_top, cel);
}

/// Blits the default player sprite to its current position.
pub fn player_put_default() {
    player_put(PTN_MIKO_L);
}

fn player_48x48_unput(cel: i16) {
    unsafe { player_48x48.unput_8(player_48_left_for(player_left), PLAYER_48X48_TOP, cel) };
}

fn player_48x48_put(cel: i16) {
    unsafe { player_48x48.put_0_8(player_48_left_for(player_left), PLAYER_48X48_TOP, cel) };
}

fn player_48x48_unput_and_put(prev_left: screen_x_t, prev_cel: i16, cur_cel: i16) {
    unsafe {
        player_48x48.unput_and_put_overlapped_8(
            player_48_left_for(player_left),
            PLAYER_48X48_TOP,
            player_48_left_for(prev_left),
            PLAYER_48X48_TOP,
            cur_cel,
            prev_cel,
        );
    }
}

fn player_48x32_unput(cel: i16) {
    unsafe { player_48x32.unput_8(player_48_left_for(player_left), player_top, cel) };
}

fn player_48x32_put(cel: i16) {
    unsafe { player_48x32.put_0_8(player_48_left_for(player_left), player_top, cel) };
}

fn player_48x32_unput_and_put(prev_left: screen_x_t, prev_cel: i16, cur_cel: i16) {
    unsafe {
        player_48x32.unput_and_put_overlapped_8(
            player_48_left_for(player_left),
            player_top,
            player_48_left_for(prev_left),
            player_top,
            cur_cel,
            prev_cel,
        );
    }
}

/// The function's `static` variables.
struct PlayerState {
    dash_cycle: i8,
    // Garbage in M_REGULAR, valid in all other [mode]s.
    mode_frame: i8,
    mode: i8,
    dash_direction: i8,
    bomb_flag: i8,
    bombing: bool,
    combo_enabled: bool,
    submode: i8,
    ptn_id_prev: i16,
}

static mut state: PlayerState = PlayerState {
    dash_cycle: 0,
    mode_frame: 0,
    mode: M_REGULAR,
    dash_direction: X_LEFT,
    bomb_flag: BF_NONE,
    bombing: false,
    combo_enabled: false,
    submode: 0,
    ptn_id_prev: 0,
};

impl PlayerState {
    fn dash_cel(&self, base: i16) -> i16 {
        if (self.dash_cycle % DASH_FRAMES) < DASH_FRAMES_PER_CEL {
            base
        } else {
            base + 1
        }
    }

    /// `slide_unput_update_render()`
    fn slide_unput_update_render(&mut self, delta: pixel_t, cel_base: i16) {
        let prev_left = unsafe { player_left };
        player_move_and_clamp(delta);
        let phase = self.mode_frame as i16 % SLIDE_CELS;
        player_48x32_unput_and_put(
            prev_left,
            cel_base + ((SLIDE_CELS - 1) - phase),
            cel_base + phase,
        );
        if self.mode_frame >= 5 && unsafe { !input_strike && !input_shot } {
            self.combo_enabled = true;
        }
    }

    fn slide_stop(&mut self, cel_base: i16) {
        self.mode = M_REGULAR;
        player_48x32_unput(cel_base + (self.mode_frame as i16 % SLIDE_CELS));
        self.submode = SD_NO_ORB_REPEL_THEN_STATIONARY_BUG;
        self.mode_frame = 0;
        unsafe { player_sliding = false };
    }

    fn special_start(&mut self, deflect: bool) {
        if deflect {
            unsafe { player_deflecting = true };
        }
        mdrv2_se_play(11);
        self.combo_enabled = false;
    }

    /// Starts a special combo at the end of a slide, if the buttons say so.
    /// Returns true if it did.
    fn special_start_after_slide(&mut self, dir: i8) -> bool {
        if !self.combo_enabled {
            return false;
        }
        let (strike, shot) = unsafe { (input_strike, input_shot) };
        if strike {
            let (same, other) = if dir == X_RIGHT {
                (INPUT_RIGHT, INPUT_LEFT)
            } else {
                (INPUT_LEFT, INPUT_RIGHT)
            };
            self.submode = special_combo(dir, same, other);
            self.mode = M_SPECIAL_FIRST;
            self.special_start(self.submode < SS_SLIDEKICK);
        } else if shot {
            self.submode = SS_SHOTCOMBO | dir;
            self.mode = M_SPECIAL_FIRST;
            self.special_start(true);
        } else {
            return false;
        }
        true
    }

    fn reset(&mut self) {
        self.dash_cycle = 0;
        self.mode_frame = 0;
        self.mode = M_REGULAR;
        self.submode = -1;
        self.dash_direction = X_LEFT;
        self.bomb_flag = BF_NONE;
        self.ptn_id_prev = PTN_MIKO_L;
        self.bombing = false;
        self.combo_enabled = false;
        unsafe {
            bomb_damaging = false;
            player_sliding = false;
            player_deflecting = false;
            player_swing_deflection_frames = match rank as rank_t {
                RANK_EASY => 15,
                RANK_NORMAL => 12,
                RANK_HARD => 10,
                RANK_LUNATIC => 8,
                _ => 12,
            };
            input_bomb = false;
            player_invincible_against_orb = false;
        }
    }

    unsafe fn update_bomb(&mut self) {
        if self.bomb_flag == BF_START {
            bomb_frame = 0;
            self.bomb_flag = BF_ACTIVE;
            player_deflecting = true;
            self.bombing = true;
            rem_bombs -= 1;
            hud_bombs_put(rem_bombs as i16 + 1);
        }
        orb_player_hittest(1);
        let done = bomb_update_and_render(bomb_frame);
        self.bomb_flag = if !done { BF_ACTIVE } else { BF_NONE };
        if done {
            self.bombing = false;
            input_bomb = false;
            player_put(PTN_MIKO_L);
            self.ptn_id_prev = PTN_MIKO_L;
        } else if bomb_frame > 60 {
            player_put(PTN_MIKO_L_CAST);
        }
        input_shot = false;
        input_strike = false;
        self.mode = M_REGULAR;
        if self.bomb_flag == BF_NONE {
            player_deflecting = false;
        }
    }

    unsafe fn update_regular(&mut self) {
        match input_lr {
            INPUT_RIGHT => {
                self.dash_direction = X_RIGHT;
                player_unput(self.ptn_id_prev);
                player_move_and_clamp(4);
                self.ptn_id_prev = self.dash_cel(PTN_MIKO_R_DASH);
                player_put(self.ptn_id_prev);
                self.submode = SD_RIGHT;
            }
            INPUT_LEFT => {
                self.dash_direction = X_LEFT;
                player_unput(self.ptn_id_prev);
                player_move_and_clamp(-4);
                self.ptn_id_prev = self.dash_cel(PTN_MIKO_L_DASH);
                player_put(self.ptn_id_prev);
                self.submode = SD_LEFT;
            }
            _ => {
                // ZUN bug: Reimu isn't rendered for one frame with invalid
                // [submode] values.
                if self.submode == SD_STATIONARY {
                    let cel = if self.dash_direction != X_RIGHT { PTN_MIKO_L } else { PTN_MIKO_R };
                    if self.ptn_id_prev != cel {
                        player_unput(self.ptn_id_prev);
                    }
                    player_put(cel);
                    self.ptn_id_prev = cel;
                }
                self.submode = SD_STATIONARY;
            }
        }

        if input_shot {
            player_unput(self.ptn_id_prev);
            self.mode = M_SHOOT;
            self.mode_frame = 0;
            self.submode = input_lr as i8;
            if self.submode == SD_NO_ORB_REPEL_THEN_STATIONARY_BUG {
                self.submode = SD_STATIONARY;
            }
            if self.submode == SD_STATIONARY {
                let cel = if self.dash_direction != X_RIGHT {
                    PTN_MIKO_L_CAST
                } else {
                    PTN_MIKO_R_CAST
                };
                player_put(cel);
                self.ptn_id_prev = cel;
            } else if self.submode == SD_RIGHT {
                player_put(PTN_MIKO_R_DASH_SHOOT);
                self.ptn_id_prev = PTN_MIKO_R_DASH_SHOOT;
            } else if self.submode == SD_LEFT {
                player_put(PTN_MIKO_L_DASH_SHOOT);
                self.ptn_id_prev = PTN_MIKO_L_DASH_SHOOT;
            }
        }
        if input_strike {
            player_unput(self.ptn_id_prev);
            if input_lr == INPUT_NONE || input_lr == INPUT_LEFT_RIGHT {
                self.mode_frame = 0;
                self.mode = M_SWING_OR_SLIDE;
                self.submode = SD_STATIONARY;
                player_deflecting = true;
                // ZUN bug: Reimu is invisible for one frame.
            } else {
                mdrv2_se_play(11);
                self.mode_frame = 0;
                self.mode = M_SWING_OR_SLIDE;
                self.submode = (input_lr % INPUT_LEFT_RIGHT) as i8;
                player_sliding = true;
                self.combo_enabled = false;
                player_48x32_put(if self.submode == SD_RIGHT {
                    C_R_SLIDE_last
                } else {
                    C_L_SLIDE_last
                });
            }
            player_invincible_against_orb = true;
        }
    }

    unsafe fn update_shoot(&mut self) {
        if self.submode == SD_STATIONARY {
            if self.mode_frame == 0 {
                player_shots_add_centered(0);
            } else if self.mode_frame >= 2 {
                bomb_frame = 0;
                self.mode = M_REGULAR;
                input_shot = false;
                self.submode = SD_NO_ORB_REPEL_THEN_STATIONARY_BUG;
            }
        } else if self.submode == SD_RIGHT || self.submode == SD_LEFT {
            let right = self.submode == SD_RIGHT;
            let base = if right { PTN_MIKO_R_DASH_SHOOT } else { PTN_MIKO_L_DASH_SHOOT };
            self.dash_direction = if right { X_RIGHT } else { X_LEFT };
            player_unput(self.ptn_id_prev);
            player_move_and_clamp(if right { 4 } else { -4 });
            player_put(base + (self.mode_frame & 3) as i16);
            let prev_phase = if right { self.mode_frame % 3 } else { self.mode_frame & 3 };
            self.ptn_id_prev = base + prev_phase as i16;
            if self.mode_frame >= 1 {
                player_shots_add_centered(0);
                bomb_frame = 0;
                input_shot = false;
                self.mode = M_REGULAR;
            }
        }
        self.mode_frame += 1;
    }

    /// Returns false if the function must return immediately.
    unsafe fn update_swing_or_slide(&mut self) -> bool {
        if self.submode == SD_STATIONARY {
            if self.mode_frame < 1 {
                // ZUN bug: Reimu is invisible during the first frame.
                self.submode = (input_lr % INPUT_LEFT_RIGHT) as i8;
                if self.submode != SD_STATIONARY {
                    self.mode_frame = 0;
                    player_deflecting = false;
                    mdrv2_se_play(11);
                    player_sliding = true;
                }
            } else {
                // ZUN bug: Actually, also for the second and third frame!
                if (self.mode_frame % SWING_FRAMES_PER_CEL) == 0 {
                    let cel = to_swing_cel(self.mode_frame, 1);
                    player_48x48_unput_and_put(player_left, cel - 1, cel);
                }
                if self.mode_frame == player_swing_deflection_frames {
                    player_deflecting = false;
                }
                if self.mode_frame >= SWING_FRAMES {
                    self.mode = M_REGULAR;
                    // ZUN bug: Reimu is invisible for two frames.
                    player_48x48_unput(to_swing_cel(self.mode_frame, 0));
                    self.submode = SD_NO_ORB_REPEL_THEN_STATIONARY_BUG;
                    self.mode_frame = 0;
                    input_strike = false;
                    bomb_frame = 0;
                    player_invincible_against_orb = false;
                }
            }
        } else if self.submode == SD_RIGHT || self.submode == SD_LEFT {
            let right = self.submode == SD_RIGHT;
            let cel_base = if right { C_R_SLIDE } else { C_L_SLIDE };
            self.slide_unput_update_render(if right { 6 } else { -6 }, cel_base);
            if self.mode_frame >= SLIDE_FRAMES {
                self.slide_stop(cel_base);
                if self.special_start_after_slide(if right { X_RIGHT } else { X_LEFT }) {
                    return false;
                }
                input_strike = false;
                bomb_frame = 0;
                if right {
                    self.combo_enabled = false;
                }
                player_invincible_against_orb = false;
            }
        }
        self.mode_frame += 1;

        if self.submode == SD_STATIONARY {
            if self.mode_frame < 21 {
                orb_player_hittest(self.mode_frame as i16);
            }
        } else if self.submode == SD_RIGHT {
            orb_player_hittest(OR_3_X_4_RIGHT);
        } else if self.submode == SD_LEFT {
            orb_player_hittest(OR_3_X_4_LEFT);
        }
        true
    }

    unsafe fn update_special(&mut self) {
        let submode = self.submode;
        let dir = submode & X_LEFT;
        let kind = submode & !X_LEFT;
        let right = dir == X_RIGHT;
        let v = self.mode_frame;
        // The cel rendered on this frame
        let mut cel: i16 = 0;
        let mut special_frames: i16 = 0;

        // Unput/update/render
        match kind {
            SS_FLIPKICK_STATIONARY | SS_FLIPKICK_MOVING => {
                let base = if right { C_R_FLIPKICK } else { C_L_FLIPKICK };
                let cel_prev = to_flipkick_cel(v, -1, base);
                cel = to_flipkick_cel(v, 0, base);
                if kind == SS_FLIPKICK_MOVING {
                    let prev_left = player_48_left_for(player_left);
                    player_move_and_clamp(if right { 2 } else { -2 });
                    player_48x48_unput_and_put(prev_left + 8, cel_prev, cel);
                } else if cel_prev != cel {
                    player_48x48_unput_and_put(player_left, cel_prev, cel);
                } else {
                    player_48x48_put(cel);
                }
            }
            SS_SLIDEKICK => {
                cel = if right { C_R_SLIDEKICK } else { C_L_SLIDEKICK };
                let prev_left = player_left;
                player_move_and_clamp(if right { 6 } else { -6 });
                player_48x32_unput_and_put(prev_left, cel, cel);
            }
            SS_SHOTCOMBO => {
                let base = if right { C_R_SHOTCOMBO } else { C_L_SHOTCOMBO };
                let cel_prev = to_shotcombo_cel(v, -1, base);
                cel = to_shotcombo_cel(v, 0, base);
                player_48x48_unput_and_put(player_left, cel_prev, cel);
            }
            _ => {}
        }

        match kind {
            SS_FLIPKICK_STATIONARY | SS_FLIPKICK_MOVING => {
                if v == 20 {
                    player_deflecting = false;
                }
                if v >= 20 && !input_strike && !input_shot {
                    self.combo_enabled = true;
                }
                special_frames = 28;
            }
            SS_SLIDEKICK => special_frames = 13,
            SS_SHOTCOMBO => {
                match v {
                    1 => player_shots_add_centered(-8),
                    4 => player_shots_add_centered(8),
                    7 => player_shots_add_centered(0),
                    10 => player_shots_add_centered(-16),
                    13 => player_shots_add_centered(0),
                    16 => player_shots_add_centered(16),
                    19 => player_shots_add_centered(0),
                    _ => {}
                }
                if v == 4 {
                    player_deflecting = false;
                }
                special_frames = SHOTCOMBO_FRAMES;
            }
            _ => {}
        }

        self.mode_frame += 1;
        if self.mode_frame as i16 > special_frames {
            // ZUN bug: Reimu isn't rendered during the last frame.
            match kind {
                SS_SLIDEKICK => player_48x32_unput(cel),
                _ => player_48x48_unput(cel),
            }
            bomb_frame = 0;
            self.mode_frame = 0;
            player_sliding = false;
            player_deflecting = false;
            if self.mode < M_SPECIAL_THIRD && self.combo_enabled {
                // Combo continuation
                if input_strike {
                    if submode_special_is_flipkick(self.submode, X_LEFT) {
                        self.submode = special_combo(X_LEFT, INPUT_LEFT, INPUT_RIGHT);
                    } else if submode_special_is_flipkick(self.submode, X_RIGHT) {
                        self.submode = special_combo(X_RIGHT, INPUT_RIGHT, INPUT_LEFT);
                    }
                    self.mode += 1;
                    self.special_start(self.submode < SS_SLIDEKICK);
                    return;
                } else if input_shot {
                    if submode_special_is_flipkick(self.submode, X_LEFT) {
                        self.submode = SS_SHOTCOMBO | X_LEFT;
                    } else if submode_special_is_flipkick(self.submode, X_RIGHT) {
                        self.submode = SS_SHOTCOMBO | X_RIGHT;
                    }
                    self.mode += 1;
                    player_deflecting = true;
                    mdrv2_se_play(11);
                    self.combo_enabled = false;
                    return;
                }
            }
            player_invincible_against_orb = false;
            self.mode = M_REGULAR;
            // ZUN bug: [submode] is not reset here, adding another
            // invisibility frame.
        } else {
            match kind {
                SS_FLIPKICK_STATIONARY | SS_FLIPKICK_MOVING => {
                    orb_player_hittest(self.mode_frame as i16 / 2)
                }
                SS_SLIDEKICK => {
                    orb_player_hittest(if right { OR_3_X_8_RIGHT } else { OR_3_X_8_LEFT })
                }
                SS_SHOTCOMBO => {
                    if self.mode_frame < 16 {
                        orb_player_hittest(self.mode_frame as i16);
                    }
                }
                _ => {}
            }
        }
    }
}

/// Unblits, updates, and renders the player based on the current input. With
/// `false`, resets the player state instead.
pub fn player_unput_update_render(do_not_reset_player_state: bool) {
    unsafe {
        let s = &mut state;
        if !do_not_reset_player_state {
            s.reset();
            return;
        }

        s.dash_cycle = (s.dash_cycle + 1) & (DASH_FRAMES - 1);
        if (rem_bombs != 0 || s.bombing) && s.bomb_flag >= BF_START {
            s.update_bomb();
        } else if input_bomb && s.mode != M_SPECIAL_FIRST && rem_bombs != 0 {
            // Yes, not `< M_SPECIAL_FIRST`.
            s.bomb_flag = BF_START;
            input_bomb = false;
            pellet_speed_raise(to_pellet_speed(0.025));
        } else if s.mode == M_REGULAR {
            s.update_regular();
        } else if s.mode == M_SHOOT {
            s.update_shoot();
        } else if s.mode == M_SWING_OR_SLIDE {
            s.update_swing_or_slide();
        } else if s.mode == M_SPECIAL_FIRST
            || s.mode == M_SPECIAL_SECOND
            || s.mode == M_SPECIAL_THIRD
        {
            s.update_special();
        }
    }
}

pub fn player_reset() {
    player_unput_update_render(false);
}

fn orb_hits_player(hitbox_w: pixel_t, hitbox_h: pixel_t) -> bool {
    unsafe {
        (orb_cur_left - player_left).abs() < hitbox_w
            && (orb_cur_top - player_top).abs() < hitbox_h
    }
}

fn player_in_repel_range() -> bool {
    orb_hits_player(PLAYER_W + (ORB_W / 4), PLAYER_H)
}

/// Processes any collision between the Orb and the player. If a friction is
/// given, the Orb is repelled with ORB_FORCE_REPEL minus that friction.
pub fn orb_player_hittest(repel_friction: i16) {
    unsafe {
        if repel_friction == OR_NONE {
            if !player_invincible
                && !player_invincible_against_orb
                && orb_hits_player(PLAYER_W - (ORB_W / 4), PLAYER_H - (ORB_H / 2))
            {
                player_is_hit = true;
            }
        } else if repel_friction < OR_3_X_UNCHANGED {
            if !player_in_repel_range() {
                return;
            }
            if (player_left - orb_cur_left) > 0 {
                orb_velocity_x = OVX_4_LEFT;
            } else if (player_left - orb_cur_left) == 0 {
                orb_velocity_x = OVX_0;
                if (irand() % 8) == 0 {
                    orb_velocity_x = OVX_4_LEFT;
                }
                // ZUN quirk: Shouldn't this be OVX_4_RIGHT, maybe?
                if (irand() % 8) == 4 {
                    orb_velocity_x = OVX_4_LEFT;
                }
            } else {
                orb_velocity_x = OVX_4_RIGHT;
            }
            orb_force_new(((repel_friction / 2) + ORB_FORCE_REPEL) as f64, OF_IMMEDIATE);
        } else if player_in_repel_range() {
            match repel_friction {
                OR_3_X_4_LEFT => orb_velocity_x = OVX_4_LEFT,
                OR_3_X_4_RIGHT => orb_velocity_x = OVX_4_RIGHT,
                OR_3_X_8_RIGHT => orb_velocity_x = OVX_8_RIGHT,
                OR_3_X_8_LEFT => orb_velocity_x = OVX_8_LEFT,
                _ => {}
            }
            orb_force_new(-10.0, OF_IMMEDIATE);
        }
    }
}

fn player_miss_put() {
    orb_put_default();
    let alternate = if (irand() % 8) == 0 {
        PTN_MIKO_MISS_ALTERNATE - PTN_MIKO_MISS
    } else {
        0
    };
    player_put(PTN_MIKO_MISS + alternate);
}

fn miss_effect_put(left: screen_x_t, frame: i16) {
    ptn_put_8(left, player_top, PTN_MISS_EFFECT + (frame % 2)); // MISS_EFFECT_CELS
}

/// Shows the player hit/respawn animation in a blocking way.
pub fn player_miss_animate_and_update() {
    const MOVEOUT_FRAMES: i16 = 10;
    const MOVEIN_FRAMES: i16 = 20;
    const FRAMES: i16 = MOVEOUT_FRAMES + MOVEIN_FRAMES;
    const MOVEOUT_DISTANCE_X: pixel_t = PLAYFIELD_W / 4;
    const MOVEOUT_DISTANCE_PER_FRAME_X: pixel_t = MOVEOUT_DISTANCE_X / MOVEOUT_FRAMES;

    unsafe {
        // ZUN bug: Should have been the 48×48 unblitting call done after the
        // shake.
        ptn_sloppy_unput_16(player_left, player_top);
        player_miss_put();

        for frame in 0..16 {
            z_vsync_wait_and_scrollup(RES_Y - ((frame % 2) * 8));
            frame_delay(2);
        }
        z_vsync_wait_and_scrollup(0);

        egc_copy_rect_1_to_0_16(player_48_left_for(player_left), PLAYER_48X48_TOP, 48, 48);

        Shots.unput_and_reset();
        Pellets.decay();
        player_reset();

        // Effect
        let moveout_target_right = (player_left + MOVEOUT_DISTANCE_X).min(PLAYER_LEFT_MAX);
        let moveout_target_left = (player_left - MOVEOUT_DISTANCE_X).max(PLAYER_LEFT_MIN);
        let mut effect_left = player_left;

        for frame in 0..FRAMES {
            ptn_sloppy_unput_16(player_left, player_top);
            ptn_sloppy_unput_16(effect_left, player_top);

            if frame < MOVEOUT_FRAMES {
                player_left += MOVEOUT_DISTANCE_PER_FRAME_X;
                effect_left -= MOVEOUT_DISTANCE_PER_FRAME_X;
            } else {
                player_left += (PLAYER_LEFT_START - moveout_target_right) / MOVEIN_FRAMES;
                effect_left += (PLAYER_LEFT_START - moveout_target_left) / MOVEIN_FRAMES;
            }
            if player_left >= PLAYER_LEFT_MAX {
                player_left = PLAYER_LEFT_MAX;
            }
            if effect_left < PLAYER_LEFT_MIN {
                effect_left = PLAYER_LEFT_MIN;
            }

            // We might have accidentally unblitted it earlier, after all.
            orb_put_default();

            miss_effect_put(player_left, frame);
            miss_effect_put(effect_left, frame);
            frame_delay(if frame < 6 { 1 } else { (((FRAMES - frame) / 10) + 1) as u16 });
        }

        ptn_sloppy_unput_16(player_left, player_top);
        ptn_sloppy_unput_16(effect_left, player_top);

        hud_lives_put(rem_lives + 1);

        let prev_bombs = rem_bombs;
        rem_bombs += bombs_extra_per_life_lost;
        if rem_bombs as i16 > BOMBS_MAX {
            rem_bombs = BOMBS_MAX as i8;
        } else {
            hud_bombs_put(prev_bombs as i16);
        }
        timer_extend_and_put();
        pellet_speed_lower(to_pellet_speed(0.0), to_pellet_speed(-0.05));
    }
}

// Not ported yet
// --------------

/// bomb.cpp. Returns true once the animation is done.
fn bomb_update_and_render(frame: u32) -> bool {
    crate::todo_stub!("bomb_update_and_render (bomb.cpp)");
    true
}

/// hud.cpp
fn hud_bombs_put(prev: i16) {
    crate::todo_stub!("hud_bombs_put (hud.cpp)");
}

/// hud.cpp
fn hud_lives_put(prev: i16) {
    crate::todo_stub!("hud_lives_put (hud.cpp)");
}

/// timer.cpp
fn timer_extend_and_put() {
    crate::todo_stub!("timer_extend_and_put (timer.cpp)");
}
