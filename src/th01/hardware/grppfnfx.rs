//! Port of th01/hardware/grppfnfx.cpp (`graph_putfwnum_fx()` of grp_text.hpp)

use super::graph::graph_putsa_fx;
use crate::pc98::*;
use crate::shiftjis::sjis;

/// Puts the rightmost N `digits` of `num` onto the graphics RAM, using
/// full-width digits, and applying the given effect. (Consequently, the units
/// place will appear at x = `left` + ((`digits` - 1) * GLYPH_FULL_W).)
/// Each digit is blitted separately; if `num_prev` is nonzero, the function
/// only blits the digits of `num` that differ from those in `num_prev`.
/// Will put nothing if `put_leading_zeroes` is false and `num` is 0.
pub fn graph_putfwnum_fx(
    left: screen_x_t,
    top: vram_y_t,
    col_and_fx: i16,
    digits: i16,
    num: i32,
    num_prev: i32,
    put_leading_zeroes: bool,
) {
    let mut x: screen_x_t = left;
    let mut divisor: u32 = 1;
    let mut put = put_leading_zeroes;
    // "０" … "９"
    let fullwidth_numerals: Vec<Vec<u8>> = (0..10u32)
        .map(|d| sjis(&char::from_u32(0xFF10 + d).unwrap().to_string()))
        .collect();

    for _ in 0..digits {
        divisor = divisor.wrapping_mul(10);
    }
    loop {
        divisor /= 10;
        if x > (RES_X - GLYPH_FULL_W) {
            return;
        }

        let digit = ((num as u32 / divisor) % 10) as usize;
        let digit_prev = ((num_prev as u32 / divisor) % 10) as usize;

        if digit != 0 {
            put = true;
        }
        if put && ((digit != digit_prev) || num_prev == 0) {
            graph_putsa_fx(x, top, col_and_fx, &fullwidth_numerals[digit]);
        }
        x += GLYPH_FULL_W;
        if divisor <= 1 {
            break;
        }
    }
}
