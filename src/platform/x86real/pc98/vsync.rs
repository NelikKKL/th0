//! Replacement for platform/x86real/pc98/vsync.cpp (interrupt-driven counter).
//!
//! The original polls port 0xA0 bit 5 or counts INT 0Ah. Here a vsync is a
//! blocking call into the host, which paces the game at the PC-98's 56.4 Hz.

use super::machine::machine;

/// Blocks until the next vsync and presents the frame.
pub fn vsync_wait() {
    machine().wait_vsync();
}

pub fn vsync_count() -> u32 {
    machine().vsync_count
}
