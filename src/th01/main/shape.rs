//! Port of th01/main/shape.cpp
//!
//! TODO(port): `shape8x8_invincibility_put()` isn't here yet.

use crate::pc98::*;
use crate::planar::*;
use crate::th01::hardware::egcrect::{egc_copy_rect_1_to_0_16, egc_copy_rect_1_to_0_16_word_w};
use crate::th01::hardware::grcg8x8m::grcg_put_8x8_mono;
use crate::th01::hardware::graph::{
    graph_r_line, graph_r_line_unput, grcg_off_func, grcg_setcolor_rmw,
};
use crate::th01::math::polar::{polar_x, polar_y};
use crate::th01::sprites::shape8x8::sSHAPE8X8;

pub const SHAPE8X8_DIAMOND: usize = 0;
pub const SHAPE8X8_STAR: usize = 1;
pub const SHAPE8X8_FLAKE: usize = 2;

pub const DIAMOND_W: pixel_t = 8;
pub const DIAMOND_H: pixel_t = 8;

fn shape8x8_put(shape: usize, left: screen_x_t, top: vram_y_t, col: vc2) {
    if (left < 0) || (left >= RES_X) || (top < 0) || (top >= RES_Y) {
        return;
    }
    grcg_put_8x8_mono(
        vram_offset_divmul(left, top),
        (left % BYTE_DOTS) as i8,
        &sSHAPE8X8[shape],
        col,
    );
}

pub fn shape8x8_diamond_put(left: screen_x_t, top: vram_y_t, col: vc2) {
    shape8x8_put(SHAPE8X8_DIAMOND, left, top, col);
}

pub fn shape8x8_star_put(left: screen_x_t, top: vram_y_t, col: vc2) {
    shape8x8_put(SHAPE8X8_STAR, left, top, col);
}

pub fn shape8x8_flake_put(left: screen_x_t, top: vram_y_t, col: vc2) {
    shape8x8_put(SHAPE8X8_FLAKE, left, top, col);
}

/// `shape8x8_sloppy_unput()`
pub fn shape8x8_sloppy_unput(left: screen_x_t, top: vram_y_t) {
    egc_copy_rect_1_to_0_16_word_w(left, top, DIAMOND_W, DIAMOND_H);
}

/// Draws the outline dots of an ellipse arc. Draws nothing if [angle_start]
/// == [angle_end].
#[allow(clippy::too_many_arguments)]
pub fn shape_ellipse_arc_put(
    center_x: screen_x_t,
    center_y: vram_y_t,
    radius_x: pixel_t,
    radius_y: pixel_t,
    col: vc2,
    angle_step: u8,
    angle_start: u8,
    angle_end: u8,
) {
    let mut cache_dots: dots8_t = 0;
    let mut cache_vram_offset: vram_offset_t = -1;

    // ZUN landmine: Leaves the GRCG activated if the condition below is true.
    grcg_setcolor_rmw(col);

    if angle_start > angle_end {
        return;
    }
    for angle in (angle_start as i32..=angle_end as i32).step_by(angle_step as usize) {
        let cur_x = polar_x(center_x, radius_x, angle);
        let cur_y = polar_y(center_y, radius_y, angle);
        let vram_offset = vram_offset_shift(cur_x, cur_y);

        if cache_vram_offset != vram_offset {
            if cur_x >= 0
                && cur_x < RES_X
                && cache_vram_offset >= 0
                && cache_vram_offset < PLANE_SIZE as i16
            {
                grcg_put(cache_vram_offset, cache_dots);
            }
            cache_dots = 0x80u8 >> (cur_x & 7);
            cache_vram_offset = vram_offset;
        } else {
            cache_dots |= 0x80u8 >> (cur_x & 7);
        }
    }
    grcg_off_func();
}

/// Restores horizontal 16×1 lines along the arc from VRAM page 1.
#[allow(clippy::too_many_arguments)]
pub fn shape_ellipse_arc_sloppy_unput(
    center_x: screen_x_t,
    center_y: vram_y_t,
    radius_x: pixel_t,
    radius_y: pixel_t,
    angle_step: u8,
    angle_start: u8,
    angle_end: u8,
) {
    // ZUN bug: Uninitialized in the original
    let mut prev: Option<(screen_x_t, vram_y_t)> = None;

    if angle_start > angle_end {
        return;
    }
    for angle in (angle_start as i32..=angle_end as i32).step_by(angle_step as usize) {
        let cur_x = polar_x(center_x, radius_x, angle);
        let cur_y = polar_y(center_y, radius_y, angle);
        let changed = match prev {
            Some((x, y)) => y != cur_y || (x >> 3) != (cur_x >> 3),
            None => true,
        };
        if changed {
            egc_copy_rect_1_to_0_16(cur_x, cur_y, BYTE_DOTS, 1);
            prev = Some((cur_x, cur_y));
        }
    }
}

pub fn shape_circle_put(x: screen_x_t, y: vram_y_t, radius: pixel_t, col: vc2, angle_step: u8) {
    shape_ellipse_arc_put(x, y, radius, radius, col, angle_step, 0x00, 0xFF);
}

pub fn shape_circle_sloppy_unput(x: screen_x_t, y: vram_y_t, radius: pixel_t, angle_step: u8) {
    shape_ellipse_arc_sloppy_unput(x, y, radius, radius, angle_step, 0x00, 0xFF);
}

/// Draws lines between all points, closing the loop.
pub fn graph_r_lineloop_put(x: &[screen_x_t], y: &[vram_y_t], col: vc2) {
    let count = x.len().min(y.len());
    for i in 0..count {
        let next = (i + 1) % count;
        graph_r_line(x[i], y[i], x[next], y[next], col);
    }
}

/// Like graph_r_lineloop_put(), but restores the pixels along the lines from
/// VRAM page 1.
pub fn graph_r_lineloop_unput(x: &[screen_x_t], y: &[vram_y_t]) {
    let count = x.len().min(y.len());
    for i in 0..count {
        let next = (i + 1) % count;
        graph_r_line_unput(x[i], y[i], x[next], y[next]);
    }
}
