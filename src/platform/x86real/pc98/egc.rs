//! Port of platform/x86real/pc98/egc.hpp and master.lib's egc.asm
//! (EGC_ON / EGC_OFF / EGC_START).
//!
//! Only the "copy" usage of the EGC is emulated, see `Machine::egc_read16()`.

use super::machine::{outportb, outportw};

pub const EGC_ACTIVEPLANEREG: u16 = 0x04A0;
pub const EGC_READPLANEREG: u16 = 0x04A2;
pub const EGC_MODE_ROP_REG: u16 = 0x04A4;
pub const EGC_FGCOLORREG: u16 = 0x04A6;
pub const EGC_MASKREG: u16 = 0x04A8;
pub const EGC_BGCOLORREG: u16 = 0x04AA;
pub const EGC_ADDRRESSREG: u16 = 0x04AC;
pub const EGC_BITLENGTHREG: u16 = 0x04AE;

/// egc.asm: EGC_ON
pub fn egc_on() {
    outportb(0x7C, 0x00); // GRCG off
    outportb(0x6A, 0x07); // EGC register write enable
    outportb(0x6A, 0x05); // EGC extended mode
    outportb(0x7C, 0x80); // GRCG on
    outportb(0x6A, 0x06); // EGC register write disable
}

/// egc.asm: EGC_OFF
pub fn egc_off() {
    outportw(EGC_ACTIVEPLANEREG, 0xFFF0);
    outportw(EGC_MASKREG, 0xFFFF);
    outportb(0x6A, 0x07);
    outportb(0x6A, 0x04); // GRCG compatible mode
    outportb(0x7C, 0x00); // GRCG off
    outportb(0x6A, 0x06);
}

/// egc.asm: EGC_START
pub fn egc_start() {
    egc_on();
    outportw(EGC_ACTIVEPLANEREG, 0xFFF0);
    outportw(EGC_READPLANEREG, 0x00FF);
    outportw(EGC_MASKREG, 0xFFFF);
    outportw(EGC_ADDRRESSREG, 0);
    outportw(EGC_BITLENGTHREG, 0x000F);
    egc_off();
}
