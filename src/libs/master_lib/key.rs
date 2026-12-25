//! Ports of keystart.asm / keybeep.asm / key_sense.asm / key_sense_bios.asm.

use crate::host;

pub fn key_start() {}
pub fn key_end() {}
pub fn key_beep_on() {}
pub fn key_beep_off() {}

/// key_sense.asm (INT 18h, AH=04h): bitmask of the keys currently held in
/// the given key group (0..14), see platform/x86real/pc98/keyboard.rs.
/// The browser side maps `KeyboardEvent.code` to these bits (web/main.js).
pub fn key_sense(keygroup: i16) -> i16 {
    (host::key_group(keygroup as u32) & 0xFF) as i16
}

/// Keystrokes that were already in the keyboard buffer when it was last cleared.
static mut KEY_EVENTS_SEEN: u32 = 0;

/// INT 18h, AH=03h (initialize the keyboard buffer), or clearing the BIOS
/// buffer by hand: forgets all keystrokes so far.
pub fn key_buffer_clear() {
    unsafe { KEY_EVENTS_SEEN = host::key_events() };
}

/// key_sense_bios.asm (INT 18h, AH=01h): nonzero if there is a keystroke in
/// the BIOS keyboard buffer.
pub fn key_sense_bios() -> u16 {
    unsafe { (host::key_events() != KEY_EVENTS_SEEN) as u16 }
}
