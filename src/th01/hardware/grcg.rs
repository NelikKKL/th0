//! Port of th01/hardware/grcg.hpp: procedural GRCG macros.

use crate::platform::x86real::pc98::machine::outportb;

pub fn grcg_setmode(mode: u8) {
    outportb(0x7C, mode);
}

pub fn grcg_off() {
    outportb(0x7C, 0);
}
