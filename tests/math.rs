//! Headless tests for th01/math and the master.lib math functions.
//!
//! The expected values of `iatan2()` come from an independent model of
//! libs/master.lib/iatan2.asm (register by register, with the table parsed
//! from atan8[data].asm).

use th01_web::libs::master_lib::atan::*;
use th01_web::libs::master_lib::sin8::*;
use th01_web::pc98::*;
use th01_web::th01::math::clamp::*;
use th01_web::th01::math::digit::*;
use th01_web::th01::math::dir::*;
use th01_web::th01::math::overlap::*;
use th01_web::th01::math::polar::*;
use th01_web::th01::math::str_val::*;
use th01_web::th01::math::subpixel::*;
use th01_web::th01::math::vector::*;
use th01_web::th01::math::wave::*;

/// (y, x, expected iatan2(y, x))
const IATAN2: [(i16, i16, i16); 36] = [
    (0, 0, 0),
    (0, 5, 0),
    (5, 0, 64),
    (-5, 0, 192),
    (0, -5, 128),
    (7, 7, 32),
    (7, -7, 96),
    (-7, 7, 224),
    (-7, -7, 160),
    (1, 100, 0),
    (100, 1, 64),
    (3, 4, 26),
    (-3, 4, 230),
    (3, -4, 102),
    (-3, -4, 154),
    (300, 1000, 12),
    (1000, 300, 52),
    (-300, 1000, 244),
    (300, -1000, 116),
    (255, 256, 32),
    (256, 255, 32),
    (256, 512, 19),
    (512, 256, 45),
    (1, 300, 0),
    (300, 1, 64),
    (-1, -300, 128),
    (-300, -1, 192),
    (600, 400, 40),
    (400, 600, 24),
    (32767, 1, 64),
    (1, 32767, 0),
    (-32767, 32767, 224),
    (150, 150, 32),
    (255, 255, 32),
    (2000, 3, 64),
    (3, 2000, 0),
];

#[test]
fn iatan2_matches_the_asm_model() {
    for (y, x, expected) in IATAN2 {
        assert_eq!(iatan2(y, x), expected, "iatan2({y}, {x})");
    }
    // Coordinates of 256 and above use the full value of the smaller one
    assert_eq!(iatan2(256, 512), 19);
    assert_eq!(iatan2(300, 1000), 12);
}

#[test]
fn atan_table_comes_from_the_original() {
    assert_eq!(atan_table_8(0), 0);
    assert_eq!(atan_table_8(4), 1);
    assert_eq!(atan_table_8(128), 19);
    assert_eq!(atan_table_8(255), 32);
    assert_eq!(atan_table_8(256 + 4), 1, "the index is masked to 8 bits");
}

#[test]
fn polar_and_vector_functions() {
    assert_eq!(polar_x(100, 50, 64), 100);
    assert_eq!(polar_y(100, 50, 64), 150);
    assert_eq!(polar_x_fast(5, 10, 0), 15);
    assert_eq!(polar_y_fast(5, 10, 64), 15);
    // ZUN quirk: arithmetic shifts round away from zero for negative values,
    // so the result is not symmetric.
    assert_eq!(polar_y(0, 10, 1), 0);
    assert_eq!(polar_y(0, 10, 255), -1);

    let (mut x, mut y) = (0i16, 0i16);
    vector2(&mut x, &mut y, 10, 64);
    assert_eq!((x, y), (0, 10));

    vector2_between(0, 0, 100, 100, &mut x, &mut y, 14);
    assert_eq!((x, y), (9, 9));
    assert_eq!(iatan2(-100, -100), 160);
    vector2_between(100, 100, 0, 0, &mut x, &mut y, 14);
    assert_eq!(x, polar_x_fast(0, 14, 160));
    assert_eq!(y, polar_y_fast(0, 14, 160));
}

#[test]
fn wave_x_truncates_towards_zero() {
    assert_eq!(wave_x(8, 64), 8);
    assert_eq!(wave_x(8, 192), -8);
    assert_eq!(wave_x(3, 1), 0);
    assert_eq!(wave_x(3, 255), 0, "division, not an arithmetic shift");
}

#[test]
fn clamp_helpers() {
    assert_eq!(clamp_max(5, 3), 3);
    assert_eq!(clamp_max(2, 3), 2);
    assert_eq!(clamp_min(1, 3), 3);
    assert_eq!(clamp_max_2(5, 5), 5);
    assert_eq!(clamp_max_2_ge(5, 5), 5);
    assert_eq!(clamp_min_2(1u8, 3), 3);
    assert_eq!(max_macro(2.5, 1.0), 2.5);

    let mut v: i16 = 15;
    clamp_minmax(&mut v, 0, 10);
    assert_eq!(v, 10);
    v = -4;
    clamp_minmax(&mut v, 0, 10);
    assert_eq!(v, 0);

    let mut c: i8 = 9;
    clamp_inc(&mut c, 10);
    assert_eq!(c, 10);
    clamp_inc(&mut c, 10);
    assert_eq!(c, 10);
    clamp_dec(&mut c, 8i16);
    clamp_dec(&mut c, 8i16);
    clamp_dec(&mut c, 8i16);
    assert_eq!(c, 8);
}

#[test]
fn ring_helpers() {
    let mut v: i8 = 5;
    ring_inc(&mut v, 5);
    assert_eq!(v, 0);
    ring_inc(&mut v, 5);
    assert_eq!(v, 1);

    v = 2;
    ring_inc_ge(&mut v, 3);
    assert_eq!(v, 0);

    v = 0;
    ring_dec(&mut v, 4);
    assert_eq!(v, 4);
    ring_dec(&mut v, 4);
    assert_eq!(v, 3);

    // ZUN quirk: the comparison against ring_min() never succeeds for an
    // unsigned variable, so there is no wraparound.
    let mut u: u8 = 0;
    ring_dec(&mut u, 4);
    assert_eq!(u, 255);

    let mut w: i16 = 0;
    ring_dec_16(&mut w, 7);
    assert_eq!(w, 7);

    w = 6;
    ring_inc_range(&mut w, 2, 6);
    assert_eq!(w, 2);
    w = 6;
    ring_inc_ge_range(&mut w, 2, 6);
    assert_eq!(w, 2);
    w = 2;
    ring_dec_range(&mut w, 2, 6);
    assert_eq!(w, 6);
    ring_dec_range(&mut w, 2, 6);
    assert_eq!(w, 5);

    let mut s: u8 = 3;
    ring_step(&mut s, 1, 0, 3);
    assert_eq!(s, 0);
    ring_step(&mut s, -1, 0, 3);
    assert_eq!(s, 3);
    ring_step(&mut s, -1, 0, 3);
    assert_eq!(s, 2);
}

#[test]
fn digits_and_directions() {
    for (n, d) in [(0i16, 1), (9, 1), (10, 2), (99, 2), (100, 3), (999, 3), (1000, 4), (9999, 4), (10000, 5)] {
        assert_eq!(digit_count(n), d, "{n}");
    }
    assert_eq!(digit_count(99999i32), 5);
    assert_eq!(digit_count(7i32), 1);

    assert_eq!((X_RIGHT, X_LEFT), (0, 1));
    assert_eq!((CLOCKWISE, COUNTERCLOCKWISE), (0, 1));
}

#[test]
fn overlap_helpers() {
    // Rectangles at the same size: touching counts only for le_ge
    assert!(!overlap_xywh_xywh_lt_gt(32, 0, 32, 32, 0, 0, 32, 32));
    assert!(overlap_xywh_xywh_le_ge(32, 0, 32, 32, 0, 0, 32, 32));
    assert!(overlap_xywh_xywh_lt_gt(31, 31, 32, 32, 0, 0, 32, 32));
    assert!(!overlap_xywh_xywh_lt_gt(-32, 0, 32, 32, 0, 0, 32, 32));
    assert!(overlap_xywh_xywh_le_ge(-32, 0, 32, 32, 0, 0, 32, 32));

    assert!(overlap_xy_ltrb_lt_gt(5, 5, 0, 0, 10, 10));
    assert!(!overlap_xy_ltrb_lt_gt(0, 5, 0, 0, 10, 10));
    assert!(overlap_xy_lrtb_le_ge(0, 5, 0, 0, 10, 10));
    assert!(overlap_xy_lrtb_le_ge(10, 10, 0, 0, 10, 10));
    assert!(!overlap_xy_lrtb_le_ge(11, 10, 0, 0, 10, 10));
    assert!(overlap_xy_rltb_lt_ge(0, 0, 0, 0, 10, 10));
    assert!(!overlap_xy_rltb_lt_ge(10, 0, 0, 0, 10, 10));
    assert!(overlap_xy_xywh_le_ge(30, 30, 20, 20, 10, 10));
    assert!(!overlap_xy_xywh_le_ge(31, 30, 20, 20, 10, 10));

    assert!(overlap_low_center_lt_gt(1, 4, 10, 20));
    assert!(!overlap_low_center_lt_gt(0, 4, 10, 20));

    // The "fast" variants compare unsigned: a negative distance is huge
    assert!(overlap_1d_fast(10, 10, 16));
    assert!(overlap_1d_fast(10, 17, 16));
    // p2 - p1 is accepted in -7..=8 for an extent of 16
    assert!(overlap_1d_fast(10, 18, 16));
    assert!(!overlap_1d_fast(10, 19, 16));
    assert!(overlap_1d_fast(10, 3, 16));
    assert!(!overlap_1d_fast(10, 2, 16));
    assert!(!overlap_1d_fast(-100, 100, 16));

    let mut d: i16 = 3;
    assert!(overlap_1d_inplace_fast(&mut d, 16));
    assert_eq!(d, 11);
    d = -9;
    assert!(!overlap_1d_inplace_fast(&mut d, 16));

    let (mut dx, mut dy) = (4i16, 4i16);
    assert!(overlap_offcenter_inplace_fast(&mut dx, &mut dy, 4, 4, 4, 4));
    assert_eq!((dx, dy), (8, 8));
    let (mut dx, mut dy) = (5i16, 0i16);
    assert!(!overlap_offcenter_inplace_fast(&mut dx, &mut dy, 4, 4, 4, 4));

    let (mut dx, mut dy) = (0i16, 0i16);
    assert!(overlap_wh_inplace_fast(&mut dx, &mut dy, 16, 16));

    let p1 = point_t { x: 100, y: 100 };
    assert!(overlap_points_wh_fast(p1, point_t { x: 108, y: 108 }, 16, 16));
    assert!(!overlap_points_wh_fast(p1, point_t { x: 120, y: 100 }, 16, 16));
}

fn cstr(buf: &[u8]) -> String {
    let n = buf.iter().position(|b| *b == 0).unwrap();
    String::from_utf8(buf[..n].to_vec()).unwrap()
}

#[test]
fn number_to_string_functions() {
    let mut buf = [0xEEu8; 16];
    str_right_aligned_from_uint16(&mut buf, 42, 5);
    assert_eq!(cstr(&buf), "   42");
    str_right_aligned_from_uint16(&mut buf, 12345, 5);
    assert_eq!(cstr(&buf), "12345");
    str_right_aligned_from_uint16(&mut buf, 7, 3);
    assert_eq!(cstr(&buf), "  7");
    str_right_aligned_from_uint16(&mut buf, 1234, 3);
    // ZUN quirk: the first "digit" is the whole quotient (12), and
    // '0' + 12 is '<'
    assert_eq!(cstr(&buf), "<34", "too narrow a width garbles the first digit");
    // Not really sprintf("%*u"): zero is never a digit, as nothing precedes it
    str_right_aligned_from_uint16(&mut buf, 0, 3);
    assert_eq!(cstr(&buf), "   ");

    str_from_positive_int16(&mut buf, 1234);
    assert_eq!(cstr(&buf), "1234");
    str_from_positive_int16(&mut buf, 10);
    assert_eq!(cstr(&buf), "10");
    str_from_positive_int16(&mut buf, 0);
    assert_eq!(cstr(&buf), "", "ZUN: zero produces an empty string");
}

#[test]
fn subpixel_conversions() {
    assert_eq!(TO_SP(5), 80);
    assert_eq!(TO_PIXEL(80), 5);
    assert_eq!(TO_PIXEL(-1), -1);
    assert_eq!(TO_PIXEL(-17), -2);
    assert_eq!(to_sp(1.5), 24);
    assert_eq!(to_sp(-0.1), -1, "truncated towards zero");
    assert_eq!(to_sp8(15.0), 240);

    let mut v = 5i16;
    TO_SP_INPLACE(&mut v);
    assert_eq!(v, 80);
    TO_PIXEL_INPLACE(&mut v);
    assert_eq!(v, 5);

    let mut s = Subpixel::default();
    s.set_f32(2.5);
    assert_eq!(s.v, 40);
    assert_eq!(s.to_pixel(), 2);
    assert_eq!(s.add_px(0.5), 48);
    s.add_assign_px(1.0);
    assert_eq!(s.v, 56);
    s.sub_assign_px(0.5);
    assert_eq!(s.v, 48);
    let mut t = Subpixel::default();
    t.set_int(1);
    assert_eq!(s.sub(&t), 32);
    assert_eq!(Subpixel::none(), -15984);
    s.v = -17;
    assert_eq!((s.to_pixel(), s.to_pixel_slow()), (-2, -1));

    let mut s8 = Subpixel8::default();
    s8.set_f32(7.5);
    assert_eq!(s8.v, 120);
    assert_eq!(s8.add_px(1.0), -120, "wraps around like an 8-bit value");
    s8.v = -120;
    assert_eq!(s8.to_pixel(), -8);

    let mut l8 = SubpixelLength8::default();
    l8.set_f32(15.0);
    assert_eq!(l8.v, 240);
    assert_eq!(l8.to_pixel(), 15);
}

#[test]
fn sppoint_packing() {
    let mut p = SPPoint::default();
    p.set(1.0, 2.0);
    assert_eq!((p.x.v, p.y.v), (16, 32));

    p.set_long(0x1234, 0x56);
    assert_eq!((p.x.v, p.y.v), (0x1234, 0x56));
    p.set_long(3, -7);
    assert_eq!((p.x.v, p.y.v), (3, -7));
    // ZUN bug: a negative X sets the upper half completely
    p.set_long(-2, 0x56);
    assert_eq!((p.x.v, p.y.v), (-2, -1));

    let mut q = SPPoint8::default();
    q.set(1.0, 0.5);
    assert_eq!((q.x.v, q.y.v), (16, 8));
}

#[test]
fn decimal_subpixels() {
    assert_eq!(to_dsp(2.0), 20);
    assert_eq!(DecimalSubpixel { v: 25 }.to_pixel(), 2);
}
