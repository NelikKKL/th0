//! Port of th01/main/playfld.hpp

use crate::libs::master_lib::random::irand;
use crate::pc98::*;

pub const PLAYFIELD_LEFT: screen_x_t = 0;
pub const PLAYFIELD_TOP: screen_y_t = 64;
pub const PLAYFIELD_RIGHT: screen_x_t = RES_X;
pub const PLAYFIELD_BOTTOM: screen_y_t = RES_Y;

pub const PLAYFIELD_W: pixel_t = PLAYFIELD_RIGHT - PLAYFIELD_LEFT;
pub const PLAYFIELD_H: pixel_t = PLAYFIELD_BOTTOM - PLAYFIELD_TOP;

pub const PLAYFIELD_CENTER_X: screen_x_t = (PLAYFIELD_W / 2) + PLAYFIELD_LEFT;
pub const PLAYFIELD_CENTER_Y: screen_y_t = (PLAYFIELD_H / 2) + PLAYFIELD_TOP;

/// The original's default `fraction` is 1.0.
pub fn playfield_fraction_x(fraction: f32) -> pixel_t {
    // Adding a small value helps with rounding inaccuracies.
    (PLAYFIELD_W as f32 * fraction + 0.0001) as pixel_t
}

/// The original's default `fraction` is 1.0.
pub fn playfield_fraction_y(fraction: f32) -> pixel_t {
    (PLAYFIELD_H as f32 * fraction + 0.0001) as pixel_t
}

/// Calculates a random X position between the given minimum and maximum
/// fractions of the playfield width. (Original defaults: 0.0 and 1.0.)
pub fn playfield_rand_x(fraction_min: f32, fraction_max: f32) -> screen_x_t {
    PLAYFIELD_LEFT
        + playfield_fraction_x(fraction_min)
        + (irand() % playfield_fraction_x(fraction_max - fraction_min))
}

/// Calculates a random Y position between the given minimum and maximum
/// fractions of the playfield height. (Original defaults: 0.0 and 1.0.)
pub fn playfield_rand_y(fraction_min: f32, fraction_max: f32) -> screen_y_t {
    PLAYFIELD_TOP
        + playfield_fraction_y(fraction_min)
        + (irand() % playfield_fraction_y(fraction_max - fraction_min))
}
