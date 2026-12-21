//! Port of th01/hardware/egc_impl.hpp

use crate::platform::x86real::pc98::egc::*;
use crate::platform::x86real::pc98::machine::outportw;

/// Requires the EGC to have been activated before.
pub fn egc_setup_copy() {
    outportw(EGC_ACTIVEPLANEREG, 0xFFF0);
    outportw(EGC_READPLANEREG, 0x00FF);
    // EGC_COMPAREREAD | EGC_WS_PATREG | EGC_RL_MEMREAD
    outportw(EGC_MODE_ROP_REG, 0x3100);
    outportw(EGC_MASKREG, 0xFFFF);
    outportw(EGC_ADDRRESSREG, 0);
    outportw(EGC_BITLENGTHREG, 0xF);
}

/// Requires the EGC to have been activated and set up for a copy before.
pub fn egc_setup_copy_masked(mask: u16) {
    outportw(EGC_READPLANEREG, 0x00FF);
    outportw(EGC_MODE_ROP_REG, 0x3100);
    outportw(EGC_BITLENGTHREG, 0xF);
    outportw(EGC_MASKREG, mask);
}
