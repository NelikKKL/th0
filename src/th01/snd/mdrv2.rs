//! Port of th01/snd/mdrv2.cpp and mdrv2.h
//!
//! MDRV2 is a resident FM sound driver that the game talks to through
//! INT F2h. There is no such driver in the browser; all functions keep their
//! signatures and state handling, but do not produce sound yet.
//!
//! TODO(port): audio. This needs an OPNA (YM2608) emulation, a parser for the
//! driver's .MDT/.MDE music and sound effect files, and Web Audio output.

use crate::host;

static mut mdrv2_active: bool = false;
static mut LOGGED: bool = false;

fn not_implemented(what: &str) {
    unsafe {
        if !LOGGED {
            LOGGED = true;
            host::log(&format!("TODO(port): MDRV2 audio is not implemented ({what} and all other sound calls are silent)"));
        }
    }
}

/// Returns `true` if the MDRV2 driver is resident. (The emulated machine
/// pretends it is, so that the game's startup checks pass.)
pub fn mdrv2_resident() -> bool {
    true
}

/// Checks and returns whether an FM sound source is installed, and enables all
/// other functions if `true`.
pub fn mdrv2_enable_if_board_installed() -> i16 {
    unsafe { mdrv2_active = true };
    1
}

fn mdrv2_load(fn_: &str, _func: u8) {
    unsafe {
        if mdrv2_active {
            // The original reads the whole file and hands it to the driver.
            if host::file_size(fn_).is_none() {
                host::log(&format!("mdrv2: '{fn_}' not found"));
            }
            not_implemented("loading music or sound effects");
        }
    }
}

pub fn mdrv2_bgm_load(fn_: &str) {
    mdrv2_load(fn_, 0x06);
}

pub fn mdrv2_se_load(fn_: &str) {
    mdrv2_load(fn_, 0x07);
}

/// Plays back the BGM file that was previously loaded via mdrv2_bgm_load().
pub fn mdrv2_bgm_play() {}

pub fn mdrv2_bgm_stop() {}

pub fn mdrv2_bgm_fade_out_nonblock() {}

pub fn mdrv2_bgm_fade_out_block() {}

pub fn mdrv2_bgm_fade_in() {}

pub fn mdrv2_se_play(_se: i16) {}
