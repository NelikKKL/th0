//! Ports of text_clear.asm, text cursor/system line helpers.
//!
//! TODO(port): the text layer (TRAM) is stored but not rendered yet.

use crate::platform::x86real::pc98::machine::machine;

/// text_clear.asm
pub fn text_clear() {
    machine().clear_text();
}

pub const TX_WHITE: u8 = 0xE1;

/// master.lib's `text_fillca()`: fills all of text RAM with the given ANK
/// character and attribute.
pub fn text_fillca(ch: u8, atrb: u8) {
    let m = machine();
    for cell in 0..(m.tram_jis.len() / 2) {
        m.tram_jis[cell * 2] = ch;
        m.tram_jis[(cell * 2) + 1] = 0;
        m.tram_atrb[cell * 2] = atrb;
        m.tram_atrb[(cell * 2) + 1] = 0;
    }
}

pub fn text_systemline_hide() {}
pub fn text_cursor_hide() {}
