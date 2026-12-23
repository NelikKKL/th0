//! Port of th01/hardware/grp_text.cpp and grp_text.hpp
//!
//! Font ROM glyphs in VRAM: TH01-exclusive extensions to the
//! `graph_putsa_fx()` function.

use super::graph::graph_putsa_fx;
use crate::pc98::*;
use crate::shiftjis::sjis;

/// Replacement for the variadic `graph_printf_fx()`: format the text with
/// `format!()` and pass the result here. (The text is written as UTF-8 and
/// converted to Shift-JIS.)
pub fn graph_printf_fx(left: screen_x_t, top: vram_y_t, col_and_fx: i16, text: &str) {
    graph_putsa_fx(left, top, col_and_fx, &sjis(text));
}
