//! Port of libs/master.lib/iatan2.asm (atan2 approximation, in 256ths of a
//! circle) and its `AtanTable8` lookup.

use super::atan8::AtanTable8;

/// `AtanTable8[i]`, i in 0..256
#[inline]
pub fn atan_table_8(i: usize) -> u8 {
    AtanTable8[i & 0xFF]
}

/// `int pascal iatan2(int y, int x)`
///
/// The asm divides the *full* 16-bit absolute value of the smaller
/// coordinate, shifted left by 8 (`DX:AX = abs << 8`, where DX is set from
/// the high byte via `mov DL, AH`), by the larger one, and looks up the
/// quotient (always below 256) in `AtanTable8`.
pub fn iatan2(y: i16, x: i16) -> i16 {
    if x == 0 && y == 0 {
        return 0;
    }

    // BX = abs(y), DX = abs(x); the cwd/xor/sub trick equals wrapping_abs().
    // (abs(-32768) stays negative, but is then treated as an unsigned value
    // by the division, like in the asm.)
    let ay = y.wrapping_abs();
    let ax_ = x.wrapping_abs();

    let mut angle: i16 = if ax_ > ay {
        let idx = ((ay as u16 as u32) << 8) / (ax_ as u16 as u32);
        atan_table_8(idx as usize) as i16
    } else if ax_ == ay {
        32
    } else {
        // 8-bit AL arithmetic: neg AL; add AL, 64
        let idx = ((ax_ as u16 as u32) << 8) / (ay as u16 as u32);
        (64 - (atan_table_8(idx as usize) as i16)) & 0xFF
    };

    if x < 0 {
        // 16-bit: neg AX; add AX, 128
        angle = 128 - angle;
    }
    if y < 0 {
        // 8-bit: neg AL, then AH = 0
        angle = (-(angle as i32) & 0xFF) as i16;
    }
    angle
}
