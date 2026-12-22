//! Headless tests for th01/formats and libs/piloadc.
//!
//! If original .GRP files are present in `assets/` (or $TH01_ASSETS), they are
//! decoded as an integrity check of the PI decoder.

use std::path::PathBuf;
use th01_web::libs::master_lib::file::*;
use th01_web::libs::piloadc::piloadc::*;
use th01_web::pc98::*;
use th01_web::platform::x86real::pc98::machine::*;
use th01_web::th01::formats::grp::*;
use th01_web::th01::formats::img_data::*;
use th01_web::th01::formats::pf::*;
use th01_web::th01::hardware::graph::*;

fn assets_dir() -> PathBuf {
    let dir = std::env::temp_dir().join("th01_web_formats_test_assets");
    std::fs::create_dir_all(&dir).unwrap();
    std::env::set_var("TH01_ASSETS", &dir);
    dir
}

struct Bits {
    bytes: Vec<u8>,
    n: u32,
}

impl Bits {
    fn new() -> Self {
        Bits { bytes: vec![], n: 0 }
    }
    fn push(&mut self, s: &str) {
        for c in s.chars() {
            let b = match c {
                '0' => 0,
                '1' => 1,
                _ => continue,
            };
            if self.n % 8 == 0 {
                self.bytes.push(0);
            }
            if b == 1 {
                let last = self.bytes.len() - 1;
                self.bytes[last] |= 0x80 >> (self.n % 8);
            }
            self.n += 1;
        }
    }
}

/// A hand-assembled 8x2 .GRP image exercising the explicit-color mode, the
/// move-to-front color model, "same position as before" detection and a
/// copy run with an Elias-gamma length.
/// Both rows are: 0, 0, 5, 3, 1, 2, 15, 15
fn test_stream() -> Vec<u8> {
    let mut b = Bits::new();
    b.push("10 10"); // the 2 virtual lines above the image: color 0, color 0
    b.push("00 0"); // position "-4", previous pair has equal pixels: copy 1 pair
    b.push("00"); // same position again: explicit colors follow
    b.push("011011 000 1"); // 5, 3 (color #11 of table 0, #2 of table 5) + more
    b.push("000 011111 1"); // 1, 2
    b.push("001 10 0"); // 15, 15 + stop
    b.push("01 1 10 00"); // line above, copy run, length 0b100 = 4 pairs
    b.bytes
}

fn test_grp() -> Vec<u8> {
    let mut f: Vec<u8> = Vec::new();
    f.extend_from_slice(b"ZN");
    f.extend_from_slice(&[0x1A, 0x00]); // empty comment
    f.push(0x00); // mode: palette follows
    f.extend_from_slice(&[0, 0]); // aspect ratio
    f.push(4); // bits per pixel
    f.extend_from_slice(b"TEST"); // machine
    f.extend_from_slice(&[0, 0]); // extension size
    f.extend_from_slice(&[0, 8]); // width, big-endian
    f.extend_from_slice(&[0, 2]); // height, big-endian
    assert_eq!(f.len(), 0x12);
    let mut pal = [0u8; 48];
    pal[5 * 3] = 0xA;
    pal[5 * 3 + 1] = 0xB;
    pal[5 * 3 + 2] = 0xC;
    f.extend_from_slice(&pal);
    f.extend_from_slice(&test_stream());
    f
}

const EXPECTED_ROW: [u8; 8] = [0, 0, 5, 3, 1, 2, 15, 15];

fn fresh() {
    machine_reset();
    graph_accesspage_func(0);
}

#[test]
fn pi_decoder_handles_all_code_paths() {
    let (px, _) = pi_decode(&test_stream(), 8, 2);
    let expected: Vec<u8> = EXPECTED_ROW.iter().chain(EXPECTED_ROW.iter()).map(|c| c << 4).collect();
    assert_eq!(px, expected);
}

#[test]
fn pi_header_is_parsed() {
    let h = pi_parse_header(&test_grp()).unwrap();
    assert_eq!((h.width, h.height, h.data_offset), (8, 2, 0x12 + 48));
    assert_eq!(h.palette.unwrap()[5 * 3 + 2], 0xC);
    assert!(h.transparent.is_none());
    assert_eq!(pi_parse_header(b"Pi\x1A\x00").err(), Some(PILOAD_ERR_NO_PI));
}

#[test]
fn grp_put_draws_the_image_and_loads_the_palette() {
    let dir = assets_dir();
    std::fs::write(dir.join("T.GRP"), test_grp()).unwrap();
    fresh();

    assert_eq!(grp_put("t.grp"), 0);
    let m = machine();
    for y in 0..2 {
        for x in 0..8 {
            assert_eq!(m.pixel(0, x, y), EXPECTED_ROW[x], "({x}, {y})");
        }
    }
    assert_eq!(m.pixel(0, 0, 2), 0);
    unsafe {
        assert_eq!(grp_palette[5], RGB4 { r: 0xA, g: 0xB, b: 0xC });
    }
    // grp_put() does not touch the hardware palette
    assert_eq!(m.pal_hw[5], [0, 0, 0]);

    // This one does
    assert_eq!(grp_palette_load_show("t.grp"), 0);
    assert_eq!(machine().pal_hw[5], [0xA, 0xB, 0xC]);

    assert_eq!(grp_put("missing.grp"), 2);
    assert_eq!(grp_palette_load_show_sane("missing.grp"), 1);
}

#[test]
fn grp_put_colorkey_keeps_the_background_for_color_15() {
    let dir = assets_dir();
    std::fs::write(dir.join("T.GRP"), test_grp()).unwrap();
    fresh();
    z_graph_clear_col(9);

    assert_eq!(grp_put_colorkey("t.grp"), 0);
    let m = machine();
    for y in 0..2 {
        for x in 0..6 {
            assert_eq!(m.pixel(0, x, y), EXPECTED_ROW[x], "({x}, {y})");
        }
        assert_eq!(m.pixel(0, 6, y), 9);
        assert_eq!(m.pixel(0, 7, y), 9);
    }
    assert_eq!(m.pixel(0, 8, 0), 9);
}

fn pf_entry(name: &str, compressed: bool, packsize: i32, orgsize: i32, offset: i32) -> Vec<u8> {
    let mut e = vec![];
    e.extend_from_slice(&if compressed { [0x95, 0x95] } else { [0x20, 0x20] });
    e.push(3);
    let mut n = [0u8; 13];
    for (i, c) in name.bytes().enumerate() {
        n[i] = !c;
    }
    e.extend_from_slice(&n);
    for v in [packsize, orgsize, offset, 0] {
        e.extend_from_slice(&v.to_le_bytes());
    }
    assert_eq!(e.len(), 32);
    e
}

#[test]
fn pf_archive_files_are_decrypted_and_decompressed() {
    const KEY: u8 = 0x76;
    let dir = assets_dir();
    let plain = b"hello world";
    let rle = b"zz\x02z\x01yy\x00x"; // decompresses to "zzzzzzyy"

    let mut arc = vec![];
    arc.extend(pf_entry("TEST.TXT", false, plain.len() as i32, plain.len() as i32, 2048));
    arc.extend(pf_entry("RLE.BIN", true, rle.len() as i32, 8, 2048 + plain.len() as i32));
    arc.resize(2048, 0);
    arc.extend(plain.iter().map(|b| b ^ KEY));
    arc.extend(rle.iter().map(|b| b ^ KEY));
    std::fs::write(dir.join("test.arc"), &arc).unwrap();

    unsafe { arc_key = KEY };
    arc_load("TEST.ARC");

    arc_file_load("test.txt"); // lowercase: names are compared in uppercase
    assert_eq!(arc_file_size(), 11);
    let mut b = [0u8; 5];
    arc_file_get(&mut b);
    assert_eq!(&b, b"hello");
    arc_file_seek(6);
    arc_file_get(&mut b);
    assert_eq!(&b, b"world");
    let mut over = [0xEEu8; 4];
    arc_file_get(&mut over); // at the end: nothing is copied
    assert_eq!(over, [0xEE; 4]);
    arc_file_free();

    arc_file_load("rle.bin");
    assert_eq!(arc_file_size(), 8);
    let mut b = [0u8; 8];
    arc_file_get(&mut b);
    assert_eq!(&b, b"zzzzzzyy");
    arc_file_free();

    arc_file_load("nothere.dat"); // logs, but must not crash
    assert_eq!(arc_file_size(), 0);
    arc_free();
}

#[test]
fn original_grp_files_decode_completely() {
    // Always the real assets/ folder (the other tests redirect TH01_ASSETS).
    let dir = "assets";
    let Ok(rd) = std::fs::read_dir(dir) else {
        eprintln!("(no assets dir, skipping)");
        return;
    };
    let mut checked = 0;
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        if !name.to_ascii_lowercase().ends_with(".grp") || name.eq_ignore_ascii_case("t.grp") {
            continue;
        }
        let data = std::fs::read(e.path()).unwrap();
        let h = pi_parse_header(&data).unwrap_or_else(|e| panic!("{name}: header error {e}"));
        let (px, consumed) = pi_decode(&data[h.data_offset..], h.width, h.height);
        assert_eq!(px.len(), h.width * h.height, "{name}");
        let rest = data.len() - h.data_offset - consumed;
        assert!(rest <= 16, "{name}: {rest} bytes of the stream were not used, decoder is out of sync");
        checked += 1;
    }
    eprintln!("{checked} original .GRP files decoded");
}
