//! Port of th01/math/overlap.hpp — generic overlap testing for collision
//! detection.
//!
//! Все `_inplace_fast`/`_fast` варианты воспроизводят оригинальные C-касты к
//! `unsigned int` 16-битных `int` (sign-extend → reinterpret), а также
//! short-circuit `&&` с побочными эффектами.

use crate::pc98::point_t;

/// C's `(unsigned int)(v)` for a 16-bit `int`: sign-extend, reinterpret.
#[inline]
/// `(unsigned int)v` with a 16-bit `unsigned int`.
fn u32_of_i16(v: i16) -> u32 { (v as u16) as u32 }

pub fn overlap_low_center_lt_gt(
    low_edge_1: i16, extent_1: i16, center_2: i16, extent_2: i16,
) -> bool {
    (low_edge_1 > center_2.wrapping_sub(extent_2 / 2))
        && (low_edge_1 < center_2.wrapping_add(extent_2 / 2).wrapping_sub(extent_1))
}

pub fn overlap_xywh_xywh_lt_gt(
    x1: i16, y1: i16, w1: i16, h1: i16, x2: i16, y2: i16, w2: i16, h2: i16,
) -> bool {
    ((x1.wrapping_sub(x2)) < w2) && ((x1.wrapping_sub(x2)) > w1.wrapping_neg())
        && ((y1.wrapping_sub(y2)) < h2) && ((y1.wrapping_sub(y2)) > h1.wrapping_neg())
}

pub fn overlap_xywh_xywh_le_ge(
    x1: i16, y1: i16, w1: i16, h1: i16, x2: i16, y2: i16, w2: i16, h2: i16,
) -> bool {
    ((x1.wrapping_sub(x2)) <= w2) && ((x1.wrapping_sub(x2)) >= w1.wrapping_neg())
        && ((y1.wrapping_sub(y2)) <= h2) && ((y1.wrapping_sub(y2)) >= h1.wrapping_neg())
}

pub fn overlap_xy_ltrb_lt_gt(
    x1: i16, y1: i16, left2: i16, top2: i16, right2: i16, bottom2: i16,
) -> bool {
    (x1 > left2) && (x1 < right2) && (y1 > top2) && (y1 < bottom2)
}

pub fn overlap_xy_lrtb_le_ge(
    x1: i16, y1: i16, left2: i16, top2: i16, right2: i16, bottom2: i16,
) -> bool {
    (x1 >= left2) && (x1 <= right2) && (y1 >= top2) && (y1 <= bottom2)
}

pub fn overlap_xyxy_lrtb_le_ge(
    x1: i16, y1: i16, left2: i16, top2: i16, right2: i16, bottom2: i16,
) -> bool {
    (x1 >= left2) && (y1 <= bottom2) && (x1 <= right2) && (y1 >= top2)
}

pub fn overlap_xy_lrbt_le_ge(
    x1: i16, y1: i16, left2: i16, top2: i16, right2: i16, bottom2: i16,
) -> bool {
    (x1 >= left2) && (x1 <= right2) && (y1 <= bottom2) && (y1 >= top2)
}

pub fn overlap_xy_rltb_lt_ge(
    x1: i16, y1: i16, left2: i16, top2: i16, right2: i16, bottom2: i16,
) -> bool {
    (x1 < right2) && (x1 >= left2) && (y1 >= top2) && (y1 < bottom2)
}

pub fn overlap_xy_xywh_le_ge(x1: i16, y1: i16, x2: i16, y2: i16, w2: i16, h2: i16) -> bool {
    overlap_xy_lrtb_le_ge(x1, y1, x2, y2, x2.wrapping_add(w2), y2.wrapping_add(h2))
}

pub fn overlap_xy_xywh_le_ge_2(x1: i16, y1: i16, x2: i16, y2: i16, w2: i16, h2: i16) -> bool {
    overlap_xy_lrbt_le_ge(x1, y1, x2, y2, x2.wrapping_add(w2), y2.wrapping_add(h2))
}

pub fn overlap_1d_fast(p1: i16, p2: i16, extent: i16) -> bool {
    u32_of_i16(p1.wrapping_add(extent / 2).wrapping_sub(p2)) < u32_of_i16(extent)
}

// Ugly, and should not exist, but generates one fewer instruction when used
// with _AX and _DX register pseudovariables...
pub fn overlap_offcenter_1d_inplace_fast(delta: &mut i16, dist_edge1: i16, dist_edge2: i16) -> bool {
    *delta = delta.wrapping_add(dist_edge1);
    u32_of_i16(*delta) <= u32_of_i16(dist_edge1.wrapping_add(dist_edge2))
}

pub fn overlap_offcenter_inplace_fast(
    delta_x: &mut i16, delta_y: &mut i16,
    dist_to_left: i16, dist_to_top: i16, dist_to_right: i16, dist_to_bottom: i16,
) -> bool {
    overlap_offcenter_1d_inplace_fast(delta_x, dist_to_left, dist_to_right)
        && overlap_offcenter_1d_inplace_fast(delta_y, dist_to_top, dist_to_bottom)
}

pub fn overlap_1d_inplace_fast(delta: &mut i16, extent: i16) -> bool {
    *delta = delta.wrapping_add(extent / 2);
    u32_of_i16(*delta) <= u32_of_i16(extent)
}

pub fn overlap_wh_inplace_fast(delta_x: &mut i16, delta_y: &mut i16, w: i16, h: i16) -> bool {
    overlap_1d_inplace_fast(delta_x, w) && overlap_1d_inplace_fast(delta_y, h)
}

pub fn overlap_points_wh_fast(p1: point_t, p2: point_t, p1_w: i16, p1_h: i16) -> bool {
    (u32_of_i16(p1.x.wrapping_sub(p2.x).wrapping_add(p1_w / 2)) <= u32_of_i16(p1_w))
        && (u32_of_i16(p1.y.wrapping_sub(p2.y).wrapping_add(p1_h / 2)) <= u32_of_i16(p1_h))
}
