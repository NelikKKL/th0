//! Ports of keystart.asm / keybeep.asm / key_sense.asm.

use crate::host;

pub fn key_start() {}
pub fn key_end() {}
pub fn key_beep_on() {}
pub fn key_beep_off() {}

/// key_sense.asm (INT 18h, AH=04h): bitmask of the keys currently held in
/// the given key group (0..14), see platform/x86real/pc98/keyboard.hpp.
/// The browser side maps `KeyboardEvent.code` to these bits (web/main.js).
pub fn key_sense(keygroup: i16) -> i16 {
    (host::key_group(keygroup as u32) & 0xFF) as i16
}
