//! Port of th01/hardware/text.h: text layer helpers built on DOS console
//! escape sequences.

use super::ztext::z_text_print;
use crate::pc98::*;

/// Moves the DOS text cursor to the text RAM cell at
/// ((max((x - 1), 0), (max((y - 1), 0)).
pub fn text_cursor_move_1_based(x: i16, y: i16) {
    z_text_print(format!("\x1B[{y};{x}H").as_bytes());
}

/// Fills the text layer with spaces.
/// ZUN bloat: The slowest imaginable version of this operation.
pub fn text_fill_space() {
    for _y in 0..(RES_Y / GLYPH_H) {
        for _x in 0..(RES_X / GLYPH_HALF_W) {
            z_text_print(b" ");
        }
    }
}

/// Fills the text layer with opaque black.
/// MODDERS: This should maybe reset the current text mode color.
pub fn text_fill_black() {
    z_text_print(b"\x1B[16;40m");
    text_cursor_move_1_based(0, 0);
    text_fill_space();
}

pub fn text_color_reset() {
    z_text_print(b"\x1B[0m");
}

/// Fills the text layer with transparent spaces. Yes, this overwrites the
/// perfectly suitable master.lib function with the same name.
pub fn text_clear_sloppy() {
    text_color_reset();
    text_cursor_move_1_based(1, 1);
    text_fill_space();
}
