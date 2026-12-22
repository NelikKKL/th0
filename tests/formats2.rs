//! Headless tests for th01/formats: .GRC, .BOS, .GRX/.GRZ, stagedat.

use th01_web::pc98::*;
use th01_web::planar::*;
use th01_web::platform::x86real::pc98::machine::*;
use th01_web::th01::formats::bos::*;
use th01_web::th01::formats::grc::*;
use th01_web::th01::formats::grz::*;
use th01_web::th01::formats::pf::*;
use th01_web::th01::formats::stagedat::*;
use th01_web::th01::hardware::graph::*;
use th01_web::th01::sprites::main_grc::*;

const KEY: u8 = 0x76;

fn assets_dir() -> std::path::PathBuf {
    let dir = std::env::temp_dir().join("th01_web_formats2_test_assets");
    std::fs::create_dir_all(&dir).unwrap();
    std::env::set_var("TH01_ASSETS", &dir);
    dir
}

/// Writes an (uncompressed, encrypted) archive with the given files to
/// `test2.arc` and loads it.
fn setup_archive(files: &[(&str, Vec<u8>)]) {
    let dir = assets_dir();
    let mut hdr: Vec<u8> = vec![];
    let mut data: Vec<u8> = vec![];
    for (name, content) in files {
        hdr.extend_from_slice(&[0x20, 0x20, 3]);
        let mut n = [0u8; 13];
        for (i, c) in name.bytes().enumerate() {
            n[i] = !c;
        }
        hdr.extend_from_slice(&n);
        let offset = 2048 + data.len();
        for v in [content.len() as i32, content.len() as i32, offset as i32, 0] {
            hdr.extend_from_slice(&v.to_le_bytes());
        }
        data.extend(content.iter().map(|b| b ^ KEY));
    }
    hdr.resize(2048, 0);
    hdr.extend(data);
    std::fs::write(dir.join("test2.arc"), &hdr).unwrap();
    unsafe { arc_key = KEY };
    arc_load("test2.arc");
}

fn fresh() {
    machine_reset();
    graph_accesspage_func(0);
}

fn row(page: usize, y: usize, x0: usize, count: usize) -> Vec<u8> {
    let m = machine();
    (x0..x0 + count).map(|x| m.pixel(page, x, y)).collect()
}

fn test_grc() -> Vec<u8> {
    let mut f = Vec::new();
    f.extend_from_slice(b"GRCG");
    f.extend_from_slice(&2i16.to_le_bytes()); // vram_w
    f.extend_from_slice(&3i16.to_le_bytes()); // h
    f.extend_from_slice(&[2, 0, 0, 0, 0, 0, 0, 0]); // 2 images
    f.extend_from_slice(&[0u8; 48]); // palette
    f.extend_from_slice(&[0xFF, 0x0F, 0x00, 0xF0, 0x80, 0x00]); // image 0
    f.extend_from_slice(&[0xAA, 0xAA, 0xAA, 0xAA, 0xAA, 0xAA]); // image 1
    f
}

#[test]
fn grc_load_and_put_with_clipping() {
    setup_archive(&[("T.GRC", test_grc())]);
    fresh();
    assert_eq!(grc_load(GRC_SLOT_BOSS_2, "t.grc"), 0);
    unsafe {
        let g = &grc_images[GRC_SLOT_BOSS_2 as usize];
        assert_eq!((g.vram_w, g.h, g.image_count), (2, 3, 2));
        assert_eq!(g.dots[0].as_deref(), Some(&[0xFF, 0x0F, 0x00, 0xF0, 0x80, 0x00][..]));
    }

    grc_put_8(16, 10, GRC_SLOT_BOSS_2, 0, 5);
    assert_eq!(row(0, 10, 16, 8), vec![5; 8]);
    assert_eq!(row(0, 10, 24, 4), vec![0; 4]);
    assert_eq!(row(0, 10, 28, 4), vec![5; 4]);
    assert_eq!(row(0, 11, 16, 8), vec![0; 8]);
    assert_eq!(row(0, 11, 24, 4), vec![5; 4]);
    assert_eq!(row(0, 12, 16, 2), vec![5, 0]);

    // Left edge: the first byte of every row is clipped, the second one is
    // drawn at x = 0. (It also clips the whole top row at y = 0, a quirk.)
    fresh();
    grc_put_8(-8, 20, GRC_SLOT_BOSS_2, 0, 3);
    assert_eq!(row(0, 20, 0, 4), vec![0; 4]);
    assert_eq!(row(0, 20, 4, 4), vec![3; 4]);
    assert_eq!(row(0, 21, 0, 4), vec![3; 4]);

    // Top edge: the first row is skipped
    fresh();
    grc_put_8(16, -1, GRC_SLOT_BOSS_2, 0, 2);
    assert_eq!(row(0, 0, 24, 4), vec![2; 4]);
    assert_eq!(row(0, 1, 16, 2), vec![2, 0]);

    // Completely outside
    fresh();
    grc_put_8(640, 0, GRC_SLOT_BOSS_2, 0, 2);
    grc_put_8(0, 400, GRC_SLOT_BOSS_2, 0, 2);
    grc_put_8(-17, 0, GRC_SLOT_BOSS_2, 0, 2);
    assert_eq!(machine().vram.iter().filter(|b| **b != 0).count(), 0);

    grc_free(GRC_SLOT_BOSS_2);
    unsafe {
        assert!(grc_images[GRC_SLOT_BOSS_2 as usize].dots[0].is_none());
    }
}

#[test]
fn bos_header_and_helpers() {
    let mut f = Vec::new();
    f.extend_from_slice(b"BOSS");
    f.extend_from_slice(&[4, 0, 16, 0]); // vram_w, zero, h, unknown
    f.extend_from_slice(&[3, 0, 0, 0, 0, 0, 0, 0]); // 3 images
    assert_eq!(f.len(), BOS_HEADER_SIZE);
    f.extend_from_slice(&[0u8; 48]);
    f.push(0x5A); // first byte after the header and palette
    setup_archive(&[("T.BOS", f)]);

    for load_pal in [true, false] {
        let h = bos_header_load("t.bos", load_pal);
        assert_eq!((h.vram_w, h.h, h.bos_image_count, h.plane_size), (4, 16, 3, 64));
        assert_eq!(arc_file_get_u8(), 0x5A, "palette = {load_pal}");
        arc_file_free();
    }

    assert_eq!(vram_intended_y_for(160, 5), 2);
    assert_eq!(vram_intended_y_for(160, -3), 3);
    assert!(vram_offset_at_intended_y_16(78, 0));
    assert!(!vram_offset_at_intended_y_16(79, 0));

    fresh();
    graph_accesspage_func(1);
    vram_chunk_put8(PL_B, 5, 0xF0);
    graph_accesspage_func(0);
    vram_unput_masked_emptyopt::<u8>(PL_B, 5, 0x3C);
    assert_eq!(machine().vram_plane_read8_raw(PL_B, 5), 0x30);
    assert_eq!(machine().access_page, 0);

    // ZUN quirk: nothing to restore leaves page 1 accessed
    vram_unput_masked_emptyopt::<u8>(PL_R, 5, 0xFF);
    assert_eq!(machine().access_page, 1);
    graph_accesspage_func(0);
}

fn grx_blob(rle: &[u8], planar: &[u8]) -> Vec<u8> {
    let mut f = Vec::new();
    f.extend_from_slice(b"HGRX");
    f.push(1); // planar_stream_count
    f.extend_from_slice(&[0, 0, 0]);
    f.extend_from_slice(&(rle.len() as u16).to_le_bytes());
    f.extend_from_slice(&(planar.len() as u16).to_le_bytes());
    f.extend_from_slice(&[0u8; 4]);
    f.extend_from_slice(&[0u8; 48]);
    assert_eq!(f.len(), 64);
    f.extend_from_slice(rle);
    f.extend_from_slice(planar);
    f
}

/// RLE stream that puts the 5 bytes 0..=4 and skips the rest of VRAM.
fn test_rle() -> Vec<u8> {
    let mut rle = vec![GC_PUT];
    // Run of 3 puts, plus the one more byte after a putting run
    rle.extend_from_slice(&[GC_RUN, 3, GC_PUT]);
    for _ in 0..130 {
        rle.extend_from_slice(&[GC_RUN, 255, 1]); // skip 256 bytes each
    }
    rle
}

#[test]
fn grx_rle_streams_are_decoded() {
    let dir = assets_dir();
    let planar: Vec<u8> = (0..20).map(|i| 0x10 + i as u8).collect();
    std::fs::write(dir.join("T.GRX"), grx_blob(&test_rle(), &planar)).unwrap();
    fresh();

    assert_eq!(grx_load(3, "t.grx"), 0);
    unsafe {
        assert_eq!(planar_stream_count[3], 1);
    }
    grx_put(3);
    let m = machine();
    for k in 0..5usize {
        for (p, plane) in [PL_B, PL_R, PL_G, PL_E].into_iter().enumerate() {
            assert_eq!(m.vram_plane_read8_raw(plane, k), 0x10 + (4 * k + p) as u8, "offset {k}, plane {p}");
        }
    }
    assert_eq!(m.vram_plane_read8_raw(PL_B, 5), 0);

    // Only the RLE stream, in a single color
    fresh();
    grx_put_col(3, 4);
    assert_eq!(row(0, 0, 0, 40), vec![4; 40]);
    assert_eq!(row(0, 0, 40, 8), vec![0; 8]);
    assert_eq!(row(0, 1, 0, 8), vec![0; 8]);

    // Stream 1 doesn't exist
    fresh();
    grx_put_stream(3, 1);
    assert_eq!(machine().vram.iter().filter(|b| **b != 0).count(), 0);

    grx_free(3);
    unsafe {
        assert!(rle_streams[3].is_none());
        assert!(planar_streams[3][0].is_none());
    }
    assert_eq!(grx_load_noplanar(3, "t.grx"), 0);
    unsafe {
        assert!(rle_streams[3].is_some());
        assert!(planar_streams[3][0].is_none());
    }
    grx_free(3);

    // Failures
    assert_eq!(grx_load(3, "missing.grx"), 1);
    std::fs::write(dir.join("BAD.GRX"), vec![0u8; 100]).unwrap();
    assert_eq!(grx_load(3, "bad.grx"), 1);
}

#[test]
fn grz_loads_the_nth_image() {
    let dir = assets_dir();
    let img0 = grx_blob(&test_rle(), &[1, 2, 3, 4]);
    let img1 = grx_blob(&[GC_PUT, GC_PUT], &[9, 8, 7, 6, 5, 4]);

    let mut f = Vec::new();
    f.extend_from_slice(b"HGRZ");
    f.push(2); // image_count
    f.extend_from_slice(&[0, 0, 0]);
    let off0 = 96;
    let off1 = off0 + img0.len();
    for i in 0..16 {
        let o = match i {
            0 => off0,
            1 => off1,
            _ => 0,
        };
        f.extend_from_slice(&(o as i32).to_le_bytes());
    }
    f.extend_from_slice(&((off1 + img1.len()) as i32).to_le_bytes());
    f.extend_from_slice(&[0u8; 20]);
    assert_eq!(f.len(), 96);
    f.extend(img0);
    f.extend(img1);
    std::fs::write(dir.join("T.GRZ"), &f).unwrap();

    assert_eq!(grz_load_single(5, "t.grz", 1), 0);
    unsafe {
        assert_eq!(rle_streams[5].as_deref(), Some(&[GC_PUT, GC_PUT][..]));
        assert_eq!(planar_streams[5][0].as_deref(), Some(&[9, 8, 7, 6, 5, 4][..]));
    }
    // n is beyond the image count: nothing is loaded, but it's not an error
    assert_eq!(grz_load_single(6, "t.grz", 2), 0);
    unsafe {
        assert!(rle_streams[6].is_none());
    }
    assert_eq!(grz_load_single(6, "missing.grz", 0), 1);
    grx_free(5);
}

#[test]
fn stagedat_structure_sizes() {
    assert_eq!(STAGEDAT_STAGE_SIZE, 250);
    assert_eq!(std::mem::size_of::<stagedat_stage_t>(), STAGEDAT_STAGE_SIZE);
    assert_eq!(STAGEOBJS_COUNT, 200);
    assert_eq!(OT_BAR_RIGHT, 21);
}
