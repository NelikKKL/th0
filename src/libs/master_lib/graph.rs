//! Ports of graph_start.asm, graph_clear.asm, graph_show.asm,
//! graph_hide.asm and the graph_accesspage/graph_showpage macros.

use super::palette::*;
use crate::platform::x86real::pc98::machine::{machine, outportb};

/// `graph_showpage()` macro.
pub fn graph_showpage(p: i16) {
    outportb(0xA4, p as u8);
}

/// `graph_accesspage()` macro.
pub fn graph_accesspage(p: i16) {
    outportb(0xA6, p as u8);
}

/// graph_show.asm (INT 18h, AH=40h)
pub fn graph_show() {
    machine().graph_shown = true;
}

/// graph_hide.asm (INT 18h, AH=41h)
pub fn graph_hide() {
    machine().graph_shown = false;
}

/// graph_400line.asm: the emulated machine is always in 640x400 mode.
pub fn graph_400line() {}

/// graph_clear.asm: clears all planes of the accessed page.
pub fn graph_clear() {
    machine().clear_access_page();
}

/// graph_start.asm
pub fn graph_start() {
    outportb(0x6A, 0x41);
    unsafe { PaletteTone = 0 };
    palette_show();
    outportb(0xA4, 0);
    outportb(0xA6, 0);
    graph_show();
    graph_400line();
    graph_clear();
    palette_init();
}

/// graph_mode_change(): PC-9821 256-color mode switch. No-op here.
pub fn graph_mode_change(_on: bool) {}

/// graph_scrollup.asm: shows [line] at the top of the screen. Unlike
/// z_vsync_wait_and_scrollup(), doesn't wait for VSync.
pub fn graph_scrollup(line: i16) {
    let line = (line as i32).rem_euclid(crate::pc98::RES_Y as i32) as usize;
    machine().scroll_top = line;
}
