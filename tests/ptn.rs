//! Headless tests for th01/formats/ptn*.cpp

use th01_web::pc98::*;
use th01_web::planar::*;
use th01_web::platform::x86real::pc98::machine::*;
use th01_web::th01::formats::img_data::*;
use th01_web::th01::formats::pf::*;
use th01_web::th01::formats::ptn::*;
use th01_web::th01::formats::ptn_data::*;
use th01_web::th01::hardware::graph::*;
use th01_web::th01::sprites::main_ptn::*;

const KEY: u8 = 0x76;

fn pf_entry(name: &str, size: usize, offset: usize) -> Vec<u8> {
    let mut e = vec![0x20, 0x20, 3];
    let mut n = [0u8; 13];
    for (i, c) in name.bytes().enumerate() {
        n[i] = !c;
    }
    e.extend_from_slice(&n);
    for v in [size as i32, size as i32, offset as i32, 0] {
        e.extend_from_slice(&v.to_le_bytes());
    }
    e
}

/// A .PTN with 2 images:
///  0: fully transparent (color 15 everywhere)
///  1: left 16 dots color 1 (blue), right 16 dots color 15 (transparent)
fn test_ptn() -> Vec<u8> {
    let mut f = Vec::new();
    f.extend_from_slice(b"HPTN");
    f.push(1);
    f.push(2);
    let mut pal = [0u8; 48];
    pal[5 * 3] = 1;
    pal[5 * 3 + 1] = 2;
    pal[5 * 3 + 2] = 3;
    f.extend_from_slice(&pal);

    let mut image = |planes: [u32; 4]| {
        f.push(0); // unused_zero
        for p in planes {
            for _y in 0..32 {
                f.extend_from_slice(&p.to_le_bytes());
            }
        }
    };
    image([0xFFFF_FFFF; 4]);
    image([0xFFFF_FFFF, 0xFFFF_0000, 0xFFFF_0000, 0xFFFF_0000]);
    f
}

fn setup() {
    machine_reset();
    graph_accesspage_func(0);
    let ptn = test_ptn();
    assert_eq!(ptn.len(), 6 + 48 + 2 * PTN_FILE_IMAGE_SIZE);

    let dir = std::env::temp_dir().join("th01_web_ptn_test_assets");
    std::fs::create_dir_all(&dir).unwrap();
    std::env::set_var("TH01_ASSETS", &dir);
    let mut arc = pf_entry("TEST.PTN", ptn.len(), 2048);
    arc.resize(2048, 0);
    arc.extend(ptn.iter().map(|b| b ^ KEY));
    std::fs::write(dir.join("ptn.arc"), &arc).unwrap();

    unsafe { arc_key = KEY };
    arc_load("ptn.arc");
}

fn row_colors(page: usize, y: usize, x0: usize, count: usize) -> Vec<u8> {
    let m = machine();
    (x0..x0 + count).map(|x| m.pixel(page, x, y)).collect()
}

#[test]
fn ptn_load_derives_the_alpha_plane() {
    setup();
    ptn_load(PTN_SLOT_STG, "test.ptn");
    unsafe {
        assert_eq!(ptn_image_count[PTN_SLOT_STG as usize], 2);
    }
    assert_eq!(machine().pal_hw[5], [0, 0, 0], "ptn_load() keeps the palette");
    assert_eq!(ptn_with_id(0).alpha[0], 0);
    assert_eq!(ptn_with_id(1).alpha[7], 0x0000_FFFF);
    assert_eq!(ptn_with_id(1).planes.B[31], 0xFFFF_FFFF);

    ptn_load_palette_show(PTN_SLOT_STG, "test.ptn");
    assert_eq!(machine().pal_hw[5], [1, 2, 3]);

    ptn_free(PTN_SLOT_STG);
    unsafe {
        assert_eq!(ptn_image_count[PTN_SLOT_STG as usize], 0);
    }
    assert_eq!(ptn_new(PTN_SLOT_BOSS_1, 0), PE_IMAGE_COUNT_INVALID);
    assert_eq!(ptn_new(PTN_SLOT_BOSS_1, 65), PE_IMAGE_COUNT_INVALID);
    assert_eq!(ptn_new(PTN_SLOT_BOSS_1, 3), PE_OK);
    ptn_free(PTN_SLOT_BOSS_1);
}

#[test]
fn ptn_put_respects_alpha() {
    setup();
    ptn_load(PTN_SLOT_STG, "test.ptn");
    z_graph_clear_col(9);

    ptn_put_8(16, 0, 1);
    for y in [0usize, 15, 31] {
        assert_eq!(row_colors(0, y, 16, 16), vec![1; 16], "y = {y}");
        assert_eq!(row_colors(0, y, 32, 16), vec![9; 16], "y = {y}");
        assert_eq!(row_colors(0, y, 8, 8), vec![9; 8]);
    }
    assert_eq!(row_colors(0, 32, 16, 4), vec![9; 4]);

    ptn_put_noalpha_8(48, 0, 1);
    assert_eq!(row_colors(0, 3, 48, 16), vec![1; 16]);
    assert_eq!(row_colors(0, 3, 64, 16), vec![15; 16]);

    // Fully transparent image: nothing changes
    ptn_put_8(96, 0, 0);
    assert_eq!(row_colors(0, 0, 96, 32), vec![9; 32]);
}

#[test]
fn ptn_unput_restores_from_page_1() {
    setup();
    ptn_load(PTN_SLOT_STG, "test.ptn");
    z_graph_clear_col(9);
    graph_accesspage_func(1);
    z_graph_clear_col(3);
    graph_accesspage_func(0);

    ptn_put_8(16, 0, 1);
    assert_eq!(row_colors(0, 0, 16, 16), vec![1; 16]);

    ptn_unput_8(16, 0, 1);
    assert_eq!(row_colors(0, 0, 16, 16), vec![3; 16], "alpha area restored from page 1");
    assert_eq!(row_colors(0, 0, 32, 16), vec![9; 16], "transparent area untouched");
}

#[test]
fn ptn_snap_and_copy() {
    setup();
    ptn_load(PTN_SLOT_STG, "test.ptn");
    z_graph_clear_col(6);
    ptn_snap_8(0, 0, 0); // image 0 becomes a 32x32 area of color 6
    assert_eq!(ptn_with_id(0).planes.B[0], 0);
    assert_eq!(ptn_with_id(0).planes.R[0], 0xFFFF_FFFF);
    assert_eq!(ptn_with_id(0).planes.G[0], 0xFFFF_FFFF);
    assert_eq!(ptn_with_id(0).planes.E[0], 0);

    // Snapping only the right quarter keeps the other three untouched
    z_graph_clear_col(1);
    ptn_snap_quarter_8(0, 0, 0, 1);
    assert_eq!(ptn_with_id(0).planes.B[0], 0xFFFF_0000); // right half now color 1
    assert_eq!(ptn_with_id(0).planes.R[0], 0x0000_FFFF); // left half is still 6
    assert_eq!(ptn_with_id(0).planes.B[16], 0, "lower quarters are untouched");

    z_graph_clear_col(0);
    graph_accesspage_func(1);
    z_graph_clear_col(0);
    graph_accesspage_func(0);
    ptn_put_noalpha_8(32, 32, 1);
    ptn_copy_8_0_to_1(32, 32);
    assert_eq!(row_colors(1, 40, 32, 16), vec![1; 16]);
    assert_eq!(row_colors(1, 40, 48, 16), vec![15; 16]);
    assert_eq!(machine().access_page, 0);
}

#[test]
fn ptn_quarters() {
    setup();
    ptn_load(PTN_SLOT_STG, "test.ptn");
    z_graph_clear_col(9);

    // Left quarter of image 1: 16 dots of color 1 in the top 16 rows
    ptn_put_quarter_8(16, 0, 1, 0);
    assert_eq!(row_colors(0, 0, 16, 16), vec![1; 16]);
    assert_eq!(row_colors(0, 15, 16, 16), vec![1; 16]);
    assert_eq!(row_colors(0, 16, 16, 16), vec![9; 16], "only 16 rows");

    // Right quarter is fully transparent
    ptn_put_quarter_8(64, 0, 1, 1);
    assert_eq!(row_colors(0, 0, 64, 16), vec![9; 16]);

    // Unaligned: 3 dots to the right of a byte boundary
    ptn_put_quarter(99, 0, 1, 0);
    assert_eq!(row_colors(0, 0, 99, 16), vec![1; 16]);
    assert_eq!(row_colors(0, 0, 98, 1), vec![9]);
    assert_eq!(row_colors(0, 0, 115, 1), vec![9]);
    assert_eq!(row_colors(0, 15, 99, 16), vec![1; 16]);
    assert_eq!(row_colors(0, 16, 99, 16), vec![9; 16]);

    // Without alpha: the transparent right quarter is blitted as color 15
    ptn_put_quarter_noalpha_8(128, 0, 1, 1);
    assert_eq!(row_colors(0, 0, 128, 16), vec![15; 16]);

    // Unput quarter
    graph_accesspage_func(1);
    z_graph_clear_col(3);
    graph_accesspage_func(0);
    ptn_unput_quarter_8(16, 0, 1, 0);
    assert_eq!(row_colors(0, 0, 16, 16), vec![3; 16]);
}

#[test]
fn ptn_rows_advance_the_image_counter() {
    setup();
    ptn_load(PTN_SLOT_STG, "test.ptn");
    z_graph_clear_col(0);
    let mut first: i16 = 0;
    ptn_put_row_noalpha_8(0, 0, 64, PTN_SLOT_STG, &mut first);
    assert_eq!(first, 2);
    assert_eq!(row_colors(0, 0, 0, 32), vec![15; 32]); // image 0
    assert_eq!(row_colors(0, 0, 32, 16), vec![1; 16]); // image 1
    assert_eq!(row_colors(0, 0, 48, 16), vec![15; 16]);
}
