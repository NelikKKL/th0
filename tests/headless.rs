//! Headless tests: run natively with `cargo test` (no browser needed).

use th01_web::libs::master_lib::*;
use th01_web::pc98::*;
use th01_web::platform::x86real::pc98::machine::*;
use th01_web::th01::zunsoft;
use std::path::PathBuf;

fn fresh() {
    machine_reset();
    grc_setclip(0, 0, 639, 399);
}

#[test]
fn irand_matches_master_lib() {
    irand_init(1);
    let v = [irand(), irand(), irand(), irand()];
    // Reference: seed = seed * 0x015A4E35 + 1 (u32); result = (seed >> 16) & 0x7FFF
    assert_eq!(v, [346, 130, 10982, 1090]);
}

#[test]
fn sin_cos_tables() {
    assert_eq!(sin8(0), 0);
    assert_eq!(cos8(0), 256);
    assert_eq!(sin8(64), 256);
    assert_eq!(cos8(64), 0);
    assert_eq!(sin8(192), -256);
    assert_eq!(cos8(128), -256);
    assert_eq!(sin8(256 + 1), sin8(1)); // Sin8() masks the angle to 8 bits
}

#[test]
fn palette_tone() {
    fresh();
    palette_init();
    // Palette entry 7 is white (0xFF): tone 100 = unchanged, 50 = half.
    assert_eq!(machine().pal_hw[7], [15, 15, 15]);
    palette_settone(50);
    assert_eq!(machine().pal_hw[7], [7, 7, 7]);
    palette_settone(0);
    assert_eq!(machine().pal_hw[7], [0, 0, 0]);
    palette_settone(150);
    assert_eq!(machine().pal_hw[0], [8, 8, 8]); // black fades towards white
    palette_settone(200);
    assert_eq!(machine().pal_hw[0], [15, 15, 15]);
}

#[test]
fn grcg_pset_and_clip() {
    fresh();
    grcg_setcolor(GC_RMW, 5);
    grcg_pset(10, 20);
    grcg_pset(-1, 20); // clipped
    grcg_pset(640, 20); // clipped
    grcg_off();
    assert_eq!(machine().pixel(0, 10, 20), 5);
    assert_eq!(machine().pixel(0, 9, 20), 0);
    assert_eq!(machine().pixel(0, 11, 20), 0);

    // RMW only touches the pixels that are written.
    grcg_setcolor(GC_RMW, 3);
    grcg_pset(11, 20);
    grcg_off();
    assert_eq!(machine().pixel(0, 10, 20), 5);
    assert_eq!(machine().pixel(0, 11, 20), 3);
}

#[test]
fn grcg_circlefill_is_symmetric() {
    fresh();
    grcg_setcolor(GC_RMW, 2);
    grcg_circlefill(300, 200, 50);
    grcg_off();
    let m = machine();
    assert_eq!(m.pixel(0, 300, 200), 2);
    assert_eq!(m.pixel(0, 300, 200 - 50), 2);
    assert_eq!(m.pixel(0, 300, 200 + 50), 2);
    assert_eq!(m.pixel(0, 300 + 51, 200), 0);
    assert_eq!(m.pixel(0, 300 - 51, 200), 0);
    let mut count = 0;
    for y in 0..400 {
        for x in 0..640 {
            if m.pixel(0, x, y) == 2 {
                count += 1;
            }
        }
    }
    let area = std::f64::consts::PI * 50.0 * 50.0;
    assert!((count as f64 - area).abs() < area * 0.05, "count = {count}");
}

#[test]
fn grcg_hline_clips_to_rectangle() {
    fresh();
    grc_setclip(96, 100, 543, 299);
    grcg_setcolor(GC_RMW, 1);
    grcg_hline(0, 639, 150); // clipped to x = 96..=543
    grcg_hline(0, 639, 99); // above the clip rectangle
    grcg_off();
    let m = machine();
    assert_eq!(m.pixel(0, 95, 150), 0);
    assert_eq!(m.pixel(0, 96, 150), 1);
    assert_eq!(m.pixel(0, 543, 150), 1);
    assert_eq!(m.pixel(0, 544, 150), 0);
    assert_eq!(m.pixel(0, 300, 99), 0);
}

#[test]
fn byteboxfill_clears_through_grcg() {
    fresh();
    grcg_setcolor(GC_RMW, 7);
    grcg_byteboxfill_x(0, 0, 79, 399);
    grcg_setcolor(GC_RMW, 0);
    grcg_byteboxfill_x(12, 100, 67, 299);
    grcg_off();
    let m = machine();
    assert_eq!(m.pixel(0, 95, 150), 7);
    assert_eq!(m.pixel(0, 96, 150), 0);
    assert_eq!(m.pixel(0, 543, 150), 0);
    assert_eq!(m.pixel(0, 544, 150), 7);
    assert_eq!(m.pixel(0, 300, 99), 7);
    assert_eq!(m.pixel(0, 300, 300), 7);
}

#[test]
fn zunsoft_runs_to_completion() {
    fresh();
    zunsoft::main();
    // 50 frames of fade-in, 131 frames of animation, 50 frames of fade-out;
    // two vsync waits per frame.
    let frame = unsafe { zunsoft::frame };
    assert_eq!(frame, 231);
    assert_eq!(machine().vsync_count, 462);
}

/// Writes a BFNT file with one 8x2 pattern into a temp assets dir and points
/// the (native) host at it.
fn setup_test_bfnt() {
    let mut f: Vec<u8> = Vec::new();
    f.extend_from_slice(b"BFNT\x1a");
    f.push(0x83); // 16 colors + palette follows
    f.push(0); // ver
    f.push(0); // x00
    f.extend_from_slice(&8u16.to_le_bytes()); // Xdots
    f.extend_from_slice(&2u16.to_le_bytes()); // Ydots
    f.extend_from_slice(&0u16.to_le_bytes()); // START
    f.extend_from_slice(&0u16.to_le_bytes()); // END
    f.extend_from_slice(&[0u8; 8]); // font name
    f.extend_from_slice(&[0u8; 4]); // time
    f.extend_from_slice(&0u16.to_le_bytes()); // extSize
    f.extend_from_slice(&0u16.to_le_bytes()); // hdrSize
    assert_eq!(f.len(), 32);
    // Palette: B, R, G per entry. Entry 5: R = 0xA0, G = 0xB0, B = 0x00.
    let mut pal = [0u8; 48];
    pal[5 * 3] = 0x00;
    pal[5 * 3 + 1] = 0xA0;
    pal[5 * 3 + 2] = 0xB0;
    f.extend_from_slice(&pal);
    // Pattern: row 0 = eight pixels of color 5, row 1 = pixel 0 is color 1.
    f.extend_from_slice(&[0x55, 0x55, 0x55, 0x55]);
    f.extend_from_slice(&[0x10, 0x00, 0x00, 0x00]);

    let dir: PathBuf = std::env::temp_dir().join("th01_web_test_assets");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("TEST.BFT"), &f).unwrap();
    std::env::set_var("TH01_ASSETS", &dir);
}

#[test]
fn bfnt_load_and_super_put_8() {
    fresh();
    setup_test_bfnt();
    super_free();
    assert_eq!(super_entry_bfnt("test.bft"), 1); // case-insensitive lookup
    assert_eq!(unsafe { Palettes[5] }, [0xA0, 0xB0, 0x00]);

    // Background of color 7; color 0 is the transparent color.
    grcg_setcolor(GC_RMW, 7);
    grcg_byteboxfill_x(0, 0, 79, 399);
    grcg_off();
    super_put_8(0, 0, 0);

    let m = machine();
    for x in 0..8 {
        assert_eq!(m.pixel(0, x, 0), 5, "row 0, x = {x}");
    }
    assert_eq!(m.pixel(0, 8, 0), 7);
    assert_eq!(m.pixel(0, 0, 1), 1);
    for x in 1..8 {
        assert_eq!(m.pixel(0, x, 1), 7, "transparent pixel keeps the background");
    }
    assert_eq!(m.pixel(0, 0, 2), 7);
    super_free();
}

#[test]
fn super_entry_bfnt_reports_missing_file() {
    fresh();
    setup_test_bfnt();
    assert_eq!(super_entry_bfnt("nope.bft"), FileNotFound);
}

#[test]
fn super_wave_put_displaces_rows() {
    fresh();
    setup_test_bfnt();
    super_free();
    assert_eq!(super_entry_bfnt("TEST.BFT"), 1);

    // len = 16, amp = 8, ph = 64. Row 0 uses SinTable7[64] = 127, row 1
    // uses SinTable7[(256 / 16) + 64] = SinTable7[80] = 118; both are
    // displaced by (v * 8) >> 7 = 7 dots.
    super_wave_put(16, 0, 0, 16, 8, 64);
    let m = machine();
    assert_eq!(m.pixel(0, 22, 0), 0);
    for x in 23..=30 {
        assert_eq!(m.pixel(0, x, 0), 5, "row 0, x = {x}");
    }
    assert_eq!(m.pixel(0, 31, 0), 0);
    assert_eq!(m.pixel(0, 22, 1), 0);
    assert_eq!(m.pixel(0, 23, 1), 1);
    assert_eq!(m.pixel(0, 24, 1), 0);

    // ph = 0: row 0 uses SinTable7[0] = 0 (no displacement), row 1 uses
    // SinTable7[16] = 48, i.e. (48 * 8) >> 7 = 3 dots.
    machine_reset();
    grc_setclip(0, 0, 639, 399);
    super_wave_put(16, 0, 0, 16, 8, 0);
    let m = machine();
    for x in 16..24 {
        assert_eq!(m.pixel(0, x, 0), 5, "row 0, x = {x}");
    }
    assert_eq!(m.pixel(0, 24, 0), 0);
    assert_eq!(m.pixel(0, 18, 1), 0);
    assert_eq!(m.pixel(0, 19, 1), 1);
    assert_eq!(m.pixel(0, 20, 1), 0);

    // No displacement for amp = 0: identical to a plain put at x = 16.
    machine_reset();
    grc_setclip(0, 0, 639, 399);
    super_wave_put(16, 0, 0, 16, 0, 0);
    let m = machine();
    for x in 16..24 {
        assert_eq!(m.pixel(0, x, 0), 5, "x = {x}");
    }
    assert_eq!(m.pixel(0, 15, 0), 0);
    assert_eq!(m.pixel(0, 24, 0), 0);
    assert_eq!(m.pixel(0, 16, 1), 1);
    super_free();
}
