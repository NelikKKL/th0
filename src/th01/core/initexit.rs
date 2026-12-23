//! Port of th01/core/initexit.cpp and initexit.hpp
//!
//! The INT 06h (invalid opcode) handler that the original installs to run
//! `game_exit()` has no counterpart here.

use super::resstuff::*;
use crate::host;
use crate::libs::master_lib::graph::graph_start;
use crate::libs::master_lib::resdata::*;
use crate::platform::x86real::pc98::egc::egc_start;
use crate::th01::hardware::graph::*;
use crate::th01::hardware::vplanset::vram_planes_set;
use crate::th01::hardware::vsync::{vsync_exit, vsync_init};
use crate::th01::hardware::ztext::*;
use crate::th01::resident::{resident_free, resident_save};

static mut game_initialized: bool = false;

pub fn game_init() {
    unsafe {
        if game_initialized {
            return;
        }
        game_initialized = true;
    }
    vsync_init();
    z_text_init();
    egc_start();
    graph_start();
    respal_create();
    z_respal_set();
    vram_planes_set();
}

pub fn game_exit() {
    unsafe {
        if game_initialized != true {
            return;
        }
        game_initialized = false;
    }
    game_exit_inner();
    respal_free();
}

/// Ends this binary in a way that allows another one to be started via
/// `exec()` (Yes, it's effectively the same as game_exit().)
pub fn game_switch_binary() {
    unsafe {
        if game_initialized != true {
            return;
        }
    }
    game_exit_inner();
    z_text_25line();
    z_text_setcursor(CURSOR_HIDE);
    z_text_clear();
    z_text_show();
    unsafe { game_initialized = false };
    // The next binary finds the resident structure through the host.
    resident_save();
}

fn game_exit_inner() {
    unsafe { game_initialized = false };
    vsync_exit();
    z_text_clear();
    z_palette_black_out();
    z_graph_exit();
    egc_start();
}

/// Replacement for the variadic `game_exit_print_error()`: format the message
/// with `format!()` first.
pub fn game_exit_print_error(msg: &str) -> ! {
    game_exit();
    z_text_print(msg.as_bytes());
    host::log(&format!("game_exit_print_error: {msg}"));
    // `exit(1)`: the process ends.
    host::exec_exit(1)
}

/// `execl(binary, binary, nullptr)`: starts another executable, never
/// returns. The resident structure is saved first.
pub fn execl(binary: &str) -> ! {
    resident_save();
    host::exec(binary)
}
