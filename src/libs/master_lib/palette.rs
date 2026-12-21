//! Ports of pal[data].asm, palette_init.asm and palette_show.asm
//! (non-LCD code path) plus the tone_* helpers from pc98_gfx.hpp.

use crate::pc98::*;
use crate::platform::x86real::pc98::machine::outportb;

/// `Palettes`: 8-bit R, G, B per entry. Only the upper nibble is used.
pub static mut Palettes: [[u8; 3]; COLOR_COUNT] = PALETTES_INIT;
pub static mut PaletteTone: i16 = 100;

pub const PALETTES_INIT: [[u8; 3]; COLOR_COUNT] = [
    [0x00, 0x00, 0x00],
    [0x00, 0x00, 0xFF],
    [0xFF, 0x00, 0x00],
    [0xFF, 0x00, 0xFF],
    [0x00, 0xFF, 0x00],
    [0x00, 0xFF, 0xFF],
    [0xFF, 0xFF, 0x00],
    [0xFF, 0xFF, 0xFF],
    [0x77, 0x77, 0x77],
    [0x00, 0x00, 0xAA],
    [0xAA, 0x00, 0x00],
    [0xAA, 0x00, 0xAA],
    [0x00, 0xAA, 0x00],
    [0x00, 0xAA, 0xAA],
    [0xAA, 0xAA, 0x00],
    [0xAA, 0xAA, 0xAA],
];

pub fn tone_black() -> i8 {
    0
}
pub fn tone_100() -> i8 {
    100
}
pub fn tone_white() -> i8 {
    200u8 as i8
}

/// palette_init.asm
pub fn palette_init() {
    unsafe {
        Palettes = PALETTES_INIT;
        outportb(0x6A, 0); // digital mode
        // (digital palette init writes omitted: the analog palette below
        // is what is displayed)
        outportb(0x6A, 1); // analog mode
        PaletteTone = 100;
    }
    palette_show();
}

/// palette_show.asm: applies `Palettes` scaled by `PaletteTone`
/// (0 = black, 100 = unchanged, 200 = white) to the hardware palette.
pub fn palette_show() {
    unsafe {
        let mut tone = PaletteTone;
        if tone < 0 {
            tone = 0;
        }
        if tone >= 200 {
            tone = 200;
        }
        let mut dh = tone as u16;
        let mut ch: u8 = 0;
        if dh > 100 {
            ch = 0x0F;
            dh = 200 - dh;
        }
        let scale = |c8: u8| -> u8 {
            let c = (c8 >> 4) ^ ch;
            let v = ((c as u16 * dh) / 100) as u8;
            (v ^ ch) & 0x0F
        };
        for i in 0..COLOR_COUNT {
            outportb(0xA8, i as u8);
            outportb(0xAC, scale(Palettes[i][COMPONENT_R]));
            outportb(0xAA, scale(Palettes[i][COMPONENT_G]));
            outportb(0xAE, scale(Palettes[i][COMPONENT_B]));
        }
    }
}

/// `palette_settone()` macro from pc98_gfx.hpp.
pub fn palette_settone(tone: i16) {
    unsafe { PaletteTone = tone };
    palette_show();
}

/// `palette_100()` macro.
pub fn palette_100() {
    palette_settone(100);
}
