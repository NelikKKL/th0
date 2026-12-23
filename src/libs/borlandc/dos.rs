//! Port of the Borland C++ `dos.h` functions the game uses.

use crate::host;
use crate::platform::x86real::pc98::machine::machine;

/// `delay()`: blocks for `ms` milliseconds. On the real machine, whatever is
/// drawn during the delay is visible immediately; here the current frame is
/// presented first, so that animations built from `delay()` loops show up.
pub fn delay(ms: u32) {
    machine().present();
    host::sleep_ms(ms);
}
