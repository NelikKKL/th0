//! Port of th01/main/bullet/line.hpp + line.cpp: "line" bullets, lines at
//! arbitrary angles and with arbitrary 1- to 16-pixel dot patterns that kill the
//! player on contact with their right/bottom end. Only used for YuugenMagan's
//! pentagram and the 3-pixel lasers from its north eye.

use crate::pc98::*;
use crate::planar::dots16_t;
use crate::th01::hardware::graph::{graph_r_line, graph_r_line_patterned, graph_r_line_unput};
use crate::th01::hardware::input_mf::player_is_hit;
use crate::th01::main::player::player::{
    player_center_y, player_invincible, player_left, player_right,
};

// Translation: 62 pixels on the X axis, centered around [right], 16 pixels
// below [bottom], and extending infinitely far up.
fn hittest(right: screen_x_t, bottom: screen_y_t) {
    unsafe {
        if (right > player_left)
            && (right < player_right())
            && (bottom > player_center_y())
            && !player_invincible
        {
            player_is_hit = true;
        }
    }
}

pub fn linebullet_unput(left: screen_x_t, top: screen_y_t, right: screen_x_t, bottom: screen_y_t) {
    graph_r_line_unput(left, top, right, bottom);
}

pub fn linebullet_put_and_hittest(
    left: screen_x_t,
    top: screen_y_t,
    right: screen_x_t,
    bottom: screen_y_t,
    col: vc2,
) {
    graph_r_line(left, top, right, bottom, col);
    hittest(right, bottom);
}

/// Will only collision-detect for the [right]most pixel itself.
pub fn linebullet_put_patterned_and_hittest(
    left: screen_x_t,
    top: screen_y_t,
    right: screen_x_t,
    bottom: screen_y_t,
    col: vc2,
    pattern: dots16_t,
) {
    graph_r_line_patterned(left, top, right, bottom, col, pattern);
    hittest(right, bottom);
}
