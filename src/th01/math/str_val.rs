//! Port of th01/math/str_val.cpp
//!
//! Оригинальные сигнатуры `pascal`; `char *str` → `&mut [u8]` (буфер должен
//! вмещать результат вместе с NUL-терминатором).

/// Equivalent to `sprintf(str, "%*u", width, val)`.
/// `str` must have room for `width + 1` bytes (including the NUL).
pub fn str_right_aligned_from_uint16(str_: &mut [u8], mut val: u16, width: u16) {
    let mut divisor: u16 = 10000;
    let mut i = width;
    let mut past_leading_zeroes = false;

    while i < 5 {
        divisor /= 10;
        i += 1;
    }
    for i in 0..(width as usize) {
        if (val / divisor) != 0 {
            past_leading_zeroes = true;
        }
        str_[i] = if past_leading_zeroes {
            (b'0' as u16 + (val / divisor)) as u8
        } else {
            b' '
        };
        val %= divisor;
        divisor /= 10;
    }
    str_[width as usize] = 0;
}

/// Equivalent to `sprintf(str, "%d", val)`, if that function glitched out for
/// negative numbers (negative `val` produces garbage digits, as in C).
pub fn str_from_positive_int16(str_: &mut [u8], mut val: i16) {
    let mut divisor: i16 = 10000;
    let mut str_p = 0usize;
    let mut past_leading_zeroes = false;

    for _ in 0..5 {
        if (val / divisor) != 0 {
            past_leading_zeroes = true;
        }
        if past_leading_zeroes {
            // C: (val / divisor) + '0', truncated to char
            str_[str_p] = ((val / divisor) + (b'0' as i16)) as u8;
            str_p += 1;
        }
        val %= divisor;
        divisor /= 10;
    }
    str_[str_p] = 0;
}
