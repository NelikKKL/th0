//! Headless tests for the smaller th01/hardware files.

use th01_web::pc98::*;
use th01_web::planar::*;
use th01_web::platform::x86real::pc98::machine::*;
use th01_web::th01::hardware::graph::*;
use th01_web::th01::hardware::grcg8x8m::*;
use th01_web::th01::hardware::grph1to0::*;
use th01_web::th01::hardware::grpinv32::*;
use th01_web::th01::hardware::pgtrans::*;

fn fresh() {
    machine_reset();
    graph_accesspage_func(0);
}

fn row(page: usize, y: usize, x0: usize, count: usize) -> Vec<u8> {
    let m = machine();
    (x0..x0 + count).map(|x| m.pixel(page, x, y)).collect()
}

#[test]
fn hline_unput_masked_restores_selected_dots() {
    fresh();
    graph_accesspage_func(1);
    z_graph_clear_col(3);
    graph_accesspage_func(0);
    z_graph_clear_col(9);

    graph_hline_unput_masked_8(8, 10, &[0xF0, 0x0F], 2);
    let mut expected = vec![9u8; 24];
    for x in 0..4 {
        expected[x] = 3; // 8..11
    }
    for x in 12..16 {
        expected[x] = 3; // 20..23
    }
    // the 24 dots from x = 8 on
    assert_eq!(row(0, 10, 8, 24), {
        let mut v = vec![9u8; 24];
        v[0..4].fill(3);
        v[12..16].fill(3);
        v
    });
    assert_eq!(row(0, 11, 8, 24), vec![9u8; 24]);
    assert_eq!(machine().access_page, 0);
}

#[test]
fn invert_32x32_flips_one_plane() {
    fresh();
    assert!(!graph_invert_32x32_8(32, 32, PL_R));
    assert_eq!(row(0, 40, 24, 16), [vec![0u8; 8], vec![2u8; 8]].concat());
    assert_eq!(row(0, 63, 32, 1), vec![2]);
    assert_eq!(row(0, 64, 32, 1), vec![0]);
    assert!(!graph_invert_32x32_8(32, 32, PL_R)); // back
    assert_eq!(row(0, 40, 32, 32), vec![0u8; 32]);

    assert!(graph_invert_32x32_8(-1, 0, PL_R));
    assert!(graph_invert_32x32_8(0, -1, PL_R));
    assert!(graph_invert_32x32_8(608, 0, PL_R));
    assert!(graph_invert_32x32_8(0, 368, PL_R));
    assert!(!graph_invert_32x32_8(607, 367, PL_R));
}

#[test]
fn mono_8x8_sprite_at_an_unaligned_position() {
    fresh();
    let mut sprite = [0u8; 8];
    sprite[0] = 0xFF;
    sprite[1] = 0x81;
    grcg_put_8x8_mono(10 * 80 + 2, 3, &sprite, 4);
    assert_eq!(row(0, 10, 16, 12), [vec![0u8; 3], vec![4u8; 8], vec![0u8; 1]].concat());
    let r11 = row(0, 11, 16, 12);
    assert_eq!(r11[3], 4);
    assert_eq!(r11[10], 4);
    assert_eq!(r11.iter().filter(|c| **c == 4).count(), 2);
    assert_eq!(row(0, 12, 16, 12), vec![0u8; 12]);
}

#[test]
fn interleave_combines_both_pages() {
    fresh();
    graph_accesspage_func(1);
    z_graph_clear_col(3);
    graph_accesspage_func(0);
    z_graph_clear_col(4);

    graph_interleave_pages_8x8_8(0, 0, 1);
    // Mask 1: 0x55 in even rows (dots 1, 3, 5, 7 from page 0), 0xAA in odd rows
    assert_eq!(row(0, 0, 0, 8), vec![3, 4, 3, 4, 3, 4, 3, 4]);
    assert_eq!(row(0, 1, 0, 8), vec![4, 3, 4, 3, 4, 3, 4, 3]);
    assert_eq!(row(0, 8, 0, 8), vec![4; 8], "next square untouched");
    assert_eq!(machine().access_page, 0);
}

#[test]
fn diagonal_page_transition_ends_with_page_1() {
    fresh();
    graph_accesspage_func(1);
    z_graph_clear_col(3);
    z_grcg_boxfill(100, 100, 300, 250, 6);
    graph_r_line(0, 0, 639, 399, 7);
    graph_accesspage_func(0);
    z_graph_clear_col(4);
    z_grcg_boxfill(0, 0, 639, 20, 5);

    pagetrans_diagonal_8x8(0);

    let m = machine();
    let n = th01_web::pc98::PLANE_SIZE * PLANE_COUNT;
    assert_eq!(&m.vram[0..n], &m.vram[n..2 * n], "page 0 equals page 1 afterwards");
    assert_eq!(m.pixel(0, 200, 200), 6);
    assert_eq!(m.access_page, 0);
}

#[test]
fn diagonal_page_transition_with_palette_fades_to_the_target() {
    fresh();
    z_palette_black();
    let mut cur = Palette4 { colors: [RGB4::default(); COLOR_COUNT] };
    let mut target = cur;
    target[3] = RGB4 { r: 15, g: 8, b: 0 };
    pagetrans_diagonal_8x8_with_palette(0, &mut cur, &target);
    assert_eq!(cur[3], RGB4 { r: 15, g: 8, b: 0 });
    assert_eq!(machine().pal_hw[3], [15, 8, 0]);
}
