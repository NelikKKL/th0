//! Port of th01/hardware/ztext.hpp and ztext.cpp
//!
//! master.lib text function reimplementations. Useless reimplementations of
//! master.lib text functions, half of which are unused anyway.

use crate::pc98::*;
use crate::platform::x86real::pc98::machine::machine;
use crate::shiftjis::*;

pub type z_text_cursor_t = i16;
pub const CURSOR_HIDE: z_text_cursor_t = 0;
pub const CURSOR_BLOCK: z_text_cursor_t = 1;
pub const CURSOR_UNDERLINE: z_text_cursor_t = 2;

// Attribute bits for z_text_vputsa(), completely differing from the PC-98
// hardware text attribute bits. Probably because they match the default
// [z_Palettes] colors?
pub const Z_ATRB_BLUE: i16 = 0x1;
pub const Z_ATRB_GREEN: i16 = 0x2;
pub const Z_ATRB_RED: i16 = 0x4;
pub const Z_ATRB_CYAN: i16 = Z_ATRB_BLUE | Z_ATRB_GREEN;
pub const Z_ATRB_MAGENTA: i16 = Z_ATRB_BLUE | Z_ATRB_RED;
pub const Z_ATRB_YELLOW: i16 = Z_ATRB_GREEN | Z_ATRB_RED;
pub const Z_ATRB_WHITE: i16 = Z_ATRB_BLUE | Z_ATRB_GREEN | Z_ATRB_RED;
pub const Z_ATRB_BLINK: i16 = 0x100;
pub const Z_ATRB_REVERSE: i16 = 0x200;
pub const Z_ATRB_UNDERLINE: i16 = 0x400;
pub const Z_ATRB_VLINE: i16 = 0x800;

// Hardware text attribute bits (pc98.h)
const TX_BLINK: u16 = 0x02;
const TX_REVERSE: u16 = 0x04;
const TX_UNDERLINE: u16 = 0x08;

/// master.lib's `text_width()`
pub fn text_width() -> i16 {
    TRAM_W as i16
}

pub fn z_text_init() {
    // INT 18h AH=0Eh: "Set single display area"
    z_text_25line();
    z_text_systemline_hide();
    z_text_setcursor(CURSOR_HIDE);
    z_text_clear();
    z_text_show();
}

pub fn z_text_exit() {
    z_text_25line();
    z_text_systemline_show();
    z_text_setcursor(CURSOR_BLOCK);
    z_text_clear();
    z_text_show();
}

pub fn z_text_25line() {
    z_text_print(b"\x1B[>3l");
}

pub fn z_text_20line() {
    z_text_print(b"\x1B[>3h");
}

pub fn z_text_systemline_show() {
    z_text_print(b"\x1B[>1l");
}

pub fn z_text_systemline_hide() {
    z_text_print(b"\x1B[>1h");
}

/// Also moves the text cursor to the top-left corner of the screen.
pub fn z_text_clear() {
    z_text_print(b"\x1B[2J");
}

pub fn z_text_clear_inlined() {
    z_text_print(b"\x1B*");
}

pub fn z_text_show() {
    machine().text_shown = true;
}

pub fn z_text_hide() {
    machine().text_shown = false;
}

/// The cursor is not rendered.
pub fn z_text_setcursor(_type: z_text_cursor_t) {}

pub fn z_text_locate(x: i8, y: i8) {
    let m = machine();
    m.console.x = (x.max(0) as usize).min(TRAM_W - 1);
    m.console.y = (y.max(0) as usize).min(TRAM_H - 1);
}

fn tram_set(p: usize, jis: &[u8]) {
    let m = machine();
    for (k, b) in jis.iter().enumerate() {
        if p + k < m.tram_jis.len() {
            m.tram_jis[p + k] = *b;
        }
    }
}

fn tram_set_atrb(p: usize, hw_atrb: u16) {
    let m = machine();
    if p + 1 < m.tram_atrb.len() {
        m.tram_atrb[p] = hw_atrb as u8;
        m.tram_atrb[p + 1] = (hw_atrb >> 8) as u8;
    }
}

pub fn z_text_putsa(mut x: tram_x_t, y: tram_y_t, z_atrb: i16, str_: &[sshiftjis_t]) {
    let mut p: usize = ((y as usize * text_width() as usize) + x as usize) * 2;
    let mut hw_atrb: u16 = 1;

    if z_atrb & Z_ATRB_BLUE != 0 {
        hw_atrb += 0x20;
    }
    if z_atrb & Z_ATRB_RED != 0 {
        hw_atrb += 0x40;
    }
    if z_atrb & Z_ATRB_GREEN != 0 {
        hw_atrb += 0x80;
    }
    if z_atrb & Z_ATRB_VLINE != 0 {
        hw_atrb += 0x10;
    }
    if z_atrb & Z_ATRB_UNDERLINE != 0 {
        hw_atrb += TX_UNDERLINE;
    }
    if z_atrb & Z_ATRB_REVERSE != 0 {
        hw_atrb += TX_REVERSE;
    }
    if z_atrb & Z_ATRB_BLINK != 0 {
        hw_atrb += TX_BLINK;
    }
    hw_atrb = hw_atrb.wrapping_add(hw_atrb << 8);

    let mut i = 0;
    while i < str_.len() && str_[i] != 0 {
        let c = str_[i];
        if ismbblead(c) {
            let t = if i + 1 < str_.len() { str_[i + 1] } else { 0 };
            let codepoint = mbcjmstojis(((c as u16) << 8) + t as u16);
            i += 2;
            if (0x2921..=0x2B7E).contains(&codepoint) {
                tram_set(p, &[(((codepoint >> 8) as u8).wrapping_add(0xE0)) | 0x80, codepoint as u8]);
                tram_set_atrb(p, hw_atrb);
            } else if x == text_width() - 1 {
                tram_set(p, &[b' ', 0]);
                tram_set_atrb(p, hw_atrb);
            } else {
                let hi = ((codepoint >> 8) as u8).wrapping_add(0xE0);
                tram_set(p, &[hi, codepoint as u8, hi | 0x80, codepoint as u8]);
                tram_set_atrb(p, hw_atrb);
                tram_set_atrb(p + 2, hw_atrb);
                p += 2;
                x += 1;
            }
        } else {
            tram_set(p, &[c, 0]);
            tram_set_atrb(p, hw_atrb);
            i += 1;
        }
        p += 2;
        x += 1;
        if x >= text_width() {
            break;
        }
    }
}

/// `z_text_vputsa()` with the text already formatted (UTF-8, converted to
/// Shift-JIS here).
pub fn z_text_vputsa(x: tram_x_t, y: tram_y_t, z_atrb: i16, text: &str) {
    z_text_putsa(x, y, z_atrb, &sjis(text));
}

/// Writes to the DOS console, interpreting escape sequences.
pub fn z_text_print(str_: &[u8]) {
    let n = str_.iter().position(|b| *b == 0).unwrap_or(str_.len());
    machine().console_write(&str_[..n]);
}
