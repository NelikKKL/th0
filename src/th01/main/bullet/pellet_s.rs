//! Port of th01/main/bullet/pellet_s.hpp + pellet_s.cpp: the speed of newly
//! fired pellets.

use crate::th01::resident::resident;

/// Much like subpixels, pellet speeds are stored pre-multiplied by 40.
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

/// Clamps the resident speed of newly fired pellets to [max] if it's higher,
/// and otherwise raises (sic) it by [negative_delta]. Never goes below
/// PELLET_SPEED_LOWER_MIN. (The original's `float` overload is
/// `pellet_speed_lower(to_pellet_speed(..), to_pellet_speed(..))`.)
pub fn pellet_speed_lower(max: pellet_speed_t, negative_delta: pellet_speed_t) {
    unsafe {
        if resident.pellet_speed > max {
            resident.pellet_speed = max;
        } else {
            resident.pellet_speed = resident.pellet_speed.wrapping_add(negative_delta);
        }
        if resident.pellet_speed < PELLET_SPEED_LOWER_MIN() {
            resident.pellet_speed = PELLET_SPEED_LOWER_MIN();
        }
    }
}

/// Raises the resident speed of newly fired pellets by [delta], up to
/// PELLET_SPEED_RAISE_MAX.
pub fn pellet_speed_raise(delta: pellet_speed_t) {
    unsafe {
        resident.pellet_speed = resident.pellet_speed.wrapping_add(delta);
        if resident.pellet_speed > PELLET_SPEED_RAISE_MAX() {
            resident.pellet_speed = PELLET_SPEED_RAISE_MAX();
        }
    }
}
