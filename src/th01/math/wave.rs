//! Port of th01/math/wave.hpp

use crate::libs::master_lib::sin8::sin8;
use crate::pc98::*;

pub fn wave_x(amp: pixel_t, t: i16) -> pixel_t {
    (((amp as i32) * (sin8(t as i32) as i32)) / 0x100) as pixel_t
}
