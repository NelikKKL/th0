//! Emulation of the PC-98's CG ROM (font ROM), as accessed through ports
//! 0xA1 / 0xA3 / 0xA5 / 0xA9. WEB-ONLY FILE.
//!
//! The real font ROM can't be redistributed, so the glyphs are a stand-in
//! rasterized from Noto Sans CJK JP (see tools/gen_font.py and THIRD_PARTY.md):
//!   * `font16.bin`: JIS X 0208 rows 0x21..0x7E x cells 0x21..0x7E, 32 bytes
//!     per glyph (16 rows, left byte first)
//!   * `font8.bin`: halfwidth glyphs for the Shift-JIS single bytes
//! Halfwidth glyphs live inside the fullwidth rows 0x29 (ASCII), 0x2A (kana)
//! and 0x2B (blank), like on the original hardware. Rows 0x76 and 0x77 are
//! gaiji RAM and writable.

static FONT16: &[u8] = include_bytes!("font16.bin");
static FONT8: &[u8] = include_bytes!("font8.bin");

const GAIJI_ROWS: usize = 2;
static mut GAIJI: [[u8; 32]; GAIJI_ROWS * 94] = [[0; 32]; GAIJI_ROWS * 94];

fn gaiji_index(jis: u16) -> Option<usize> {
    let (row, cell) = ((jis >> 8) as usize, (jis & 0xFF) as usize);
    if (0x76..=0x77).contains(&row) && (0x21..=0x7E).contains(&cell) {
        Some((row - 0x76) * 94 + (cell - 0x21))
    } else {
        None
    }
}

/// Reads one byte of a glyph: `left` selects the left half (port 0xA5 with
/// bit 5 set), `line` is 0..15.
pub fn cgrom_read(jis: u16, line: u8, left: bool) -> u8 {
    let line = (line & 15) as usize;
    let (row, cell) = ((jis >> 8) as usize, (jis & 0xFF) as usize);

    if row == 0 {
        // ZUN landmine: an illegal Shift-JIS code ends up here, and reliably
        // returns the `=` from NEC's single-byte extensions.
        let c = if cell == 0 { b'=' as usize } else { cell };
        return if left { FONT8[c * 16 + line] } else { 0 };
    }
    // Halfwidth glyphs inside fullwidth rows: only the left half exists
    match row {
        0x29 => {
            return if left && (0x21..=0x7E).contains(&cell) { FONT8[cell * 16 + line] } else { 0 };
        }
        0x2A => {
            return if left && (0x21..=0x5F).contains(&cell) { FONT8[(cell + 0x80) * 16 + line] } else { 0 };
        }
        0x2B => return 0,
        _ => {}
    }
    if let Some(i) = gaiji_index(jis) {
        let b = unsafe { GAIJI[i][line * 2 + if left { 0 } else { 1 }] };
        return b;
    }
    if (0x21..=0x7E).contains(&row) && (0x21..=0x7E).contains(&cell) {
        let idx = ((row - 0x21) * 94 + (cell - 0x21)) * 32 + line * 2 + if left { 0 } else { 1 };
        FONT16[idx]
    } else {
        0
    }
}

/// Writes one byte of a gaiji glyph (JIS rows 0x76 and 0x77).
pub fn cgrom_write(jis: u16, line: u8, left: bool, val: u8) {
    if let Some(i) = gaiji_index(jis) {
        unsafe { GAIJI[i][(line as usize & 15) * 2 + if left { 0 } else { 1 }] = val };
    }
}

/// Left-half glyph byte of a single-byte (halfwidth) character, directly from
/// the Shift-JIS single-byte font. Used by the text layer renderer.
pub fn ank_read(b: u8, line: usize) -> u8 {
    FONT8[(b as usize) * 16 + (line & 15)]
}
