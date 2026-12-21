//! Port of th01/hardware/frmdelay.cpp

use super::vsync::*;

/// Waits until `frames` vsyncs have passed since the last call.
///
/// Unlike on real hardware, time only passes inside `vsync_tick()`, so the
/// game never "catches up" after a slow frame.
pub fn frame_delay(frames: u16) {
    unsafe {
        while (z_vsync_Count1 as u16) < frames {
            vsync_tick();
        }
        z_vsync_Count1 = 0;
    }
}
