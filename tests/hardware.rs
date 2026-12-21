//! Headless tests for th01/hardware (run natively with `cargo test`).

use th01_web::pc98::*;
use th01_web::planar::*;
use th01_web::platform::x86real::pc98::machine::*;
use th01_web::th01::hardware::egcrect::*;
use th01_web::th01::hardware::frmdelay::*;
use th01_web::th01::hardware::graph::*;
use th01_web::th01::hardware::scrollup::*;
use th01_web::th01::hardware::vsync::*;

fn fresh() {
    machine_reset();
    graph_accesspage_func(0);
}

#[test]
fn frame_delay_waits_for_the_requested_vsyncs() {
    fresh();
    vsync_init();
    unsafe { z_vsync_Count1 = 0 };
    frame_delay(3);
    assert_eq!(machine().vsync_count, 3);
    assert_eq!(unsafe { z_vsync_Count1 }, 0);
    frame_delay(2);
    assert_eq!(machine().vsync_count, 5);
    vsync_exit();
}

#[test]
fn pset_and_readdot() {
    fresh();
    z_grcg_pset(10, 20, 5);
    assert_eq!(z_graph_readdot(10, 20), 5);
    assert_eq!(z_graph_readdot(11, 20), 0);
    assert_eq!(machine().pixel(0, 10, 20), 5);
}

#[test]
fn grcg_tcr_reads_matching_dots() {
    fresh();
    z_grcg_pset(10, 20, 5);
    z_grcg_pset(11, 20, 3);
    grcg_setcolor_tcr(5);
    let byte = vram_chunk_get8(PL_B, 20 * 80 + 1);
    grcg_off_func();
    assert_eq!(byte, 0x20); // only pixel 10 (bit 5) has color 5
}

#[test]
fn hline_vline_and_boxfill() {
    fresh();
    graph_r_hline(20, 5, 7, 3); // coordinates in the wrong order
    let m = machine();
    assert_eq!(m.pixel(0, 4, 7), 0);
    assert_eq!(m.pixel(0, 5, 7), 3);
    assert_eq!(m.pixel(0, 12, 7), 3);
    assert_eq!(m.pixel(0, 20, 7), 3);
    assert_eq!(m.pixel(0, 21, 7), 0);

    graph_r_vline(100, 10, 20, 2);
    let m = machine();
    for y in 10..=20 {
        assert_eq!(m.pixel(0, 100, y), 2, "y = {y}");
        assert_eq!(m.pixel(0, 99, y), 0);
        assert_eq!(m.pixel(0, 101, y), 0);
    }
    assert_eq!(m.pixel(0, 100, 9), 0);
    assert_eq!(m.pixel(0, 100, 21), 0);

    z_grcg_boxfill(8, 8, 23, 15, 6);
    let m = machine();
    assert_eq!(m.pixel(0, 7, 8), 0);
    assert_eq!(m.pixel(0, 8, 8), 6);
    assert_eq!(m.pixel(0, 23, 15), 6);
    assert_eq!(m.pixel(0, 24, 15), 0);
    assert_eq!(m.pixel(0, 8, 16), 0);
}

#[test]
fn diagonal_line_and_its_last_chunk_quirk() {
    fresh();
    graph_r_line(0, 0, 63, 63, 4);
    let m = machine();
    assert_eq!(m.pixel(0, 0, 0), 4);
    assert_eq!(m.pixel(0, 32, 32), 4);
    assert_eq!(m.pixel(0, 31, 32), 0);
    assert_eq!(m.pixel(0, 62, 62), 4);
    // ZUN quirk: the pixels of the very last chunk are never written.
    assert_eq!(m.pixel(0, 63, 63), 0);
}

#[test]
fn page_copy_and_clear() {
    fresh();
    z_grcg_pset(10, 10, 5);
    graph_copy_accessed_page_to_other();
    assert_eq!(machine().pixel(1, 10, 10), 5);
    assert_eq!(machine().access_page, 0);

    z_graph_clear_0();
    assert_eq!(machine().pixel(0, 10, 10), 0);
    assert_eq!(machine().pixel(1, 10, 10), 5);

    graph_accesspage_func(1);
    z_graph_clear_col(9);
    graph_accesspage_func(0);
    assert_eq!(machine().pixel(1, 300, 300), 9);
}

#[test]
fn egc_copies_a_rect_from_page_1_to_page_0() {
    fresh();
    graph_accesspage_func(1);
    z_grcg_pset(20, 30, 9);
    graph_accesspage_func(0);
    z_grcg_pset(40, 30, 4); // outside of the copied rectangle
    egc_copy_rect_1_to_0_16(16, 30, 16, 1);
    let m = machine();
    assert_eq!(m.pixel(0, 20, 30), 9);
    assert_eq!(m.pixel(0, 19, 30), 0);
    assert_eq!(m.pixel(0, 40, 30), 4);
    assert!(!m.egc_enabled);
}

#[test]
fn scrolling_shifts_the_shown_rows() {
    fresh();
    z_graph_show();
    z_palette_show_single(7, 15, 15, 15);
    graph_accesspage_func(0);
    z_grcg_pset(0, 100, 7);

    let m = machine();
    m.render();
    assert_eq!(m.fb[100 * 640], 0xFFFF_FFFF);
    assert_eq!(m.fb[0], 0xFF00_0000);

    z_vsync_wait_and_scrollup(100);
    let m = machine();
    m.render();
    assert_eq!(m.fb[0], 0xFFFF_FFFF); // VRAM line 100 is now the top line
    assert_eq!(m.fb[640], 0xFF00_0000);
    z_vsync_wait_and_scrollup(0);
}

#[test]
fn palette_set_show_clamps_and_fades_work() {
    fresh();
    z_palette_set_show(2, 20, -3, 7);
    unsafe {
        assert_eq!(z_Palettes[2], RGB4 { r: 15, g: 0, b: 7 });
    }
    assert_eq!(machine().pal_hw[2], [15, 0, 7]);
    z_palette_set_show(2, 0, 15, 0); // restore the default

    z_palette_black();
    assert_eq!(machine().pal_hw[7], [0, 0, 0]);
    z_palette_black_in();
    for col in 0..COLOR_COUNT {
        let z = unsafe { z_Palettes[col] };
        assert_eq!(machine().pal_hw[col], [z.r as u8, z.g as u8, z.b as u8], "col {col}");
    }

    z_palette_white_out();
    assert_eq!(machine().pal_hw[0], [15, 15, 15]);
    z_palette_white_in();
    let z = unsafe { z_Palettes[1] };
    assert_eq!(machine().pal_hw[1], [z.r as u8, z.g as u8, z.b as u8]);
}

#[test]
fn text_extent_counts_halfwidth_gaiji() {
    // "AB" = 2 half-width chars + 1 spacing; spacing = (col_and_fx / 0x40) % 8
    assert_eq!(text_extent_fx(0x40, b"AB\0"), 8 + 1 + 8);
    // A full-width kanji lead byte (0x82) is 16 px, a gaiji lead byte (0x85) 8 px
    assert_eq!(text_extent_fx(0, b"\x82\xA0\0"), 16);
    assert_eq!(text_extent_fx(0, b"\x85\x40\0"), 8);
}
