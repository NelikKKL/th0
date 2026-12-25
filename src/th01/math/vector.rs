//! Port of th01/math/vector.cpp
//!
//! Different parameter lists and calling conventions compared to later
//! games!

use crate::libs::master_lib::atan::iatan2;
use crate::pc98::*;
use super::polar::{polar_x_fast, polar_y_fast};

pub fn vector2(ret_x: &mut i16, ret_y: &mut i16, length: i16, angle: u8) {
    *ret_x = polar_x_fast(0, length, angle);
    *ret_y = polar_y_fast(0, length, angle);
}

pub fn vector2_between(
    x1: i16, y1: i16, x2: i16, y2: i16,
    ret_x: &mut i16, ret_y: &mut i16, length: i16,
) {
    let angle = iatan2(y2.wrapping_sub(y1), x2.wrapping_sub(x1)) as u8;
    *ret_x = polar_x_fast(0, length, angle);
    *ret_y = polar_y_fast(0, length, angle);
}
