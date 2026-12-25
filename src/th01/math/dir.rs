//! Port of th01/math/dir.hpp
//!
//! Direction types. (Constants rather than Rust enums, like the other enums
//! of the port: the game's code does arithmetic on them and stores them in
//! structure fields of various widths.)

pub type x_direction_t = i16;
pub const X_RIGHT: x_direction_t = 0;
pub const X_LEFT: x_direction_t = 1;

pub type clock_direction_t = i16;
pub const CLOCKWISE: clock_direction_t = 0;
pub const COUNTERCLOCKWISE: clock_direction_t = 1;
