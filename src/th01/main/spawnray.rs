//! Port of th01/main/spawnray.hpp

use crate::pc98::*;
use crate::th01::hardware::graph::{graph_r_line, graph_r_line_unput};
use crate::th01::math::subpixel::PIXEL_NONE;

pub const SPAWNRAY_RESET: vc2 = 99;

fn on_screen(x: screen_x_t, y: vram_y_t) -> bool {
    (x >= 0) && (x < RES_X) && (y >= 0) && (y < RES_Y)
}

/// Unblits the ray to the previous target point, and draws the one to the new
/// target.
#[allow(clippy::too_many_arguments)]
pub fn spawnray_unput_and_put_func(
    target_prev_x: &mut screen_x_t,
    target_prev_y: &mut vram_y_t,
    origin_x: screen_x_t,
    origin_y: vram_y_t,
    target_x: screen_x_t,
    target_y: vram_y_t,
    col: vc2,
    unblit_always: bool,
) {
    if col == SPAWNRAY_RESET {
        *target_prev_x = -PIXEL_NONE;
        *target_prev_y = -PIXEL_NONE;
        // Umm, shouldn't we unblit in this case?
        return;
    }
    if (unblit_always || (*target_prev_x != -PIXEL_NONE) && (*target_prev_y != -PIXEL_NONE))
        && on_screen(*target_prev_x, *target_prev_y)
    {
        graph_r_line_unput(origin_x, origin_y, *target_prev_x, *target_prev_y);
    }
    if on_screen(target_x, target_y) {
        graph_r_line(origin_x, origin_y, target_x, target_y, col);
    }
    *target_prev_x = target_x;
    *target_prev_y = target_y;
}
