//! Port of th01/hardware/tram_x16.hpp + tram_x16.cpp: 16× letters, rendered to
//! text RAM with one fullwidth space per glyph dot.
//!
//! TODO(port): `tram_x16_stage()` belongs to FUUIN.EXE.

use crate::pc98::*;
use crate::platform::x86real::pc98::font::{ank_read, cgrom_read};
use crate::platform::x86real::pc98::machine::machine;
use crate::shiftjis::jis_t;

// Hardware text attribute bits (pc98.h)
pub const TX_BLACK: u8 = 0x01;
pub const TX_REVERSE: u8 = 0x04;
pub const TX_RED: u8 = 0x41;

const SPACE: jis_t = 0x0020;
const CENTER_MARGIN: usize = ((RES_X / 16) as usize - 16) / 2; // GLYPH_FULL_W

/// Writes pairs of TRAM cells, starting at the top-left corner.
pub struct TRAMCursor {
    p: usize,
}

impl TRAMCursor {
    pub const fn new() -> TRAMCursor {
        TRAMCursor { p: 0 }
    }

    /// Writes [jis_kanji] to both cells at the current position, then advances
    /// the cursor.
    pub fn putkanji(&mut self, jis_kanji: jis_t, atrb: u8) {
        let m = machine();
        for cell in [self.p * 2, (self.p * 2) + 1] {
            // ZUN landmine: The kanji animation writes past the visible page.
            if cell < (TRAM_W * TRAM_H) {
                m.tram_jis[cell * 2] = jis_kanji as u8;
                m.tram_jis[(cell * 2) + 1] = (jis_kanji >> 8) as u8;
                m.tram_atrb[cell * 2] = atrb;
            }
        }
        self.p += 1;
    }

    pub fn putkanji_for_5_rows(&mut self, jis_kanji: jis_t, atrb: u8) {
        for _ in 0..(5 * (RES_X / 16)) {
            self.putkanji(jis_kanji, atrb);
        }
    }

    pub fn rewind_to_topleft(&mut self) {
        self.p = 0;
    }

    pub fn put_center_margin(&mut self, atrb: u8) {
        for _ in 0..CENTER_MARGIN {
            self.putkanji(SPACE, atrb);
        }
    }

    fn row_put(&mut self, dots: u16, dots_w: u32, atrb_fg: u8, atrb_bg: u8) {
        for x in (0..dots_w).rev() {
            let atrb = if (dots & (1 << x)) != 0 { atrb_fg } else { atrb_bg };
            self.putkanji(SPACE, atrb);
        }
    }

    /// Puts one row of the halfwidth glyph for [ank] in red.
    pub fn ank_row_put_red(&mut self, ank: u8, line: usize) {
        self.row_put(ank_read(ank, line) as u16, 8, TX_RED | TX_REVERSE, TX_BLACK);
    }
}

/// Fills text RAM with black and renders a transparent [jis_kanji] at its
/// center.
pub fn tram_x16_kanji_center_reverse(jis_kanji: jis_t) {
    const BG: u8 = TX_BLACK | TX_REVERSE;
    let mut cursor = TRAMCursor::new();

    cursor.putkanji_for_5_rows(SPACE, BG);
    for line in 0..16 {
        let left = cgrom_read(jis_kanji, line, true) as u16;
        let right = cgrom_read(jis_kanji, line, false) as u16;

        cursor.put_center_margin(BG);
        cursor.row_put((left << 8) | right, 16, TX_BLACK, BG);
        cursor.put_center_margin(BG);
    }
    cursor.putkanji_for_5_rows(SPACE, BG); // putkanji_until_end()
}
