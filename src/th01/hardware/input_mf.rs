//! Port of th01/hardware/input_mf.cpp: input state of REIIDEN.EXE and FUUIN.EXE.
//!
//! input_rs.cpp (`input_reset_sense()`) is textually included into main_01.cpp
//! and fuuin_02.cpp and calls their `input_sense()`; it is ported with them
//! (see main_01.rs).

use super::input::INPUT_NONE;

pub static mut input_lr: u8 = INPUT_NONE;
pub static mut input_mem_enter: bool = false;
pub static mut input_mem_leave: bool = false;
pub static mut input_shot: bool = false;
pub static mut player_is_hit: bool = false;
pub static mut input_bomb: bool = false;
pub static mut paused: bool = false;
pub static mut input_ok: bool = false;
pub static mut input_strike: bool = false;
pub static mut input_up: bool = false;
pub static mut input_down: bool = false;
