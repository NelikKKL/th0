//! Port of th01/main/bullet/pellet_s.hpp
//!
//! TODO(port): `pellet_speed_lower()` / `pellet_speed_raise()` and the rest of
//! the pellet structures are ported together with pellet.cpp.

pub type pellet_speed_t = i16;

pub const PELLET_SPEED_MULTIPLIER: pellet_speed_t = 40;

/// `to_pellet_speed()`: `static_cast<pellet_speed_t>(pixel_v * 40)`
pub fn to_pellet_speed(pixel_v: f64) -> pellet_speed_t {
    (pixel_v * PELLET_SPEED_MULTIPLIER as f64) as pellet_speed_t
}

pub fn PELLET_SPEED_LOWER_MIN() -> pellet_speed_t {
    to_pellet_speed(-0.375)
}

pub fn PELLET_SPEED_RAISE_MAX() -> pellet_speed_t {
    to_pellet_speed(0.5)
}
