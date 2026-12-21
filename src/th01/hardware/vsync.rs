//! Port of th01/hardware/vsync.cpp (VSync interrupt handler).
//!
//! The vsync "interrupt" does not exist in the browser. Instead, every
//! blocking wait in the game ends up in `vsync_tick()`, which sleeps until
//! the next vsync (presenting the frame) and then does what the interrupt
//! handler did: increment the counters and run the callback.
//!
//! Consequence: busy-wait loops on `z_vsync_Count1` / `z_vsync_Count2` must
//! be written as `while cond { vsync_tick(); }` in the port (otherwise they
//! would spin forever, as the counters only change in `vsync_tick()`).
//! `frame_delay()` is the main example.
//!
//! The unused mouse cursor, the `unused_*` variables and the half-resolution
//! constants of the original are left out, they have no effect.

use crate::platform::x86real::pc98::vsync::vsync_wait;

pub static mut vsync_initialized: bool = false;
pub static mut vsync_callback_is_set: i16 = 0;

pub static mut z_vsync_Count1: i16 = 0;
pub static mut z_vsync_Count2: i16 = 0;
static mut vsync_callback: Option<fn()> = None;

/// Web-only: one vsync has passed.
pub fn vsync_tick() {
    vsync_wait();
    unsafe {
        if vsync_initialized {
            z_vsync_Count1 = z_vsync_Count1.wrapping_add(1);
            z_vsync_Count2 = z_vsync_Count2.wrapping_add(1);
            if vsync_callback_is_set != 0 {
                if let Some(cb) = vsync_callback {
                    cb();
                }
            }
        }
    }
}

pub fn vsync_init() {
    unsafe {
        if !vsync_initialized {
            vsync_initialized = true;
        }
    }
}

pub fn vsync_exit() {
    unsafe {
        if vsync_initialized {
            vsync_initialized = false;
        }
    }
}

/// Waits for the next vsync (polling port 0x60 in the original).
pub fn z_vsync_wait() {
    vsync_tick();
}

pub fn vsync_callback_set(vsync_callback_new: fn()) {
    unsafe {
        vsync_callback_is_set = 0;
        vsync_callback = Some(vsync_callback_new);
        vsync_callback_is_set = 1;
    }
}

pub fn vsync_callback_clear() {
    unsafe { vsync_callback_is_set = 0 };
}
