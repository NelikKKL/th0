//! Port of th01/hardware/scrollup.cpp

use super::vsync::vsync_tick;
use crate::pc98::*;
use crate::platform::x86real::pc98::machine::machine;

/// Waits until VSync, then sets the GDC's hardware scroll registers so that
/// the given line will appear at the top of the screen for all subsequent
/// frames.
pub fn z_vsync_wait_and_scrollup(line_on_top: vram_y_t) {
    let line = (line_on_top as i32).rem_euclid(RES_Y as i32) as usize;
    vsync_tick();
    machine().scroll_top = line;
}
