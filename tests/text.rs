//! Headless tests for text output (graph_putsa_fx & co.) and the Shift-JIS /
//! font helpers.

use th01_web::pc98::*;
use th01_web::platform::x86real::pc98::machine::*;
use th01_web::shiftjis::*;
use th01_web::th01::hardware::graph::*;
use th01_web::th01::hardware::grp_text::*;
use th01_web::th01::hardware::grppfnfx::*;
use th01_web::th01::hardware::grppsafx::*;

fn fresh() {
    machine_reset();
    graph_accesspage_func(0);
}

/// Number of pixels of color `col` inside the rectangle (inclusive).
fn count(col: u8, x0: usize, x1: usize, y0: usize, y1: usize) -> usize {
    let m = machine();
    let mut n = 0;
    for y in y0..=y1 {
        for x in x0..=x1 {
            if m.pixel(0, x, y) == col {
                n += 1;
            }
        }
    }
    n
}

#[test]
fn shiftjis_conversion() {
    assert_eq!(sjis("A1 ~"), b"A1 ~");
    assert_eq!(sjis("あ"), vec![0x82, 0xA0]);
    assert_eq!(sjis("ア"), vec![0x83, 0x41]);
    assert_eq!(sjis("０９"), vec![0x82, 0x4F, 0x82, 0x58]);
    assert_eq!(sjis("ｱ"), vec![0xB1]);
    assert_eq!(sjis("😀"), b"?");
    for s in ["東方靈異伝", "博麗霊夢 ZUN ｱｲｳ！", "「魔界」、。ー★"] {
        assert_eq!(sjis_decode(&sjis(s)), s);
    }

    assert_eq!(mbcjmstojis(0x8140), 0x2121);
    assert_eq!(mbcjmstojis(0x82A0), 0x2422);
    assert_eq!(mbcjmstojis(0x889F), 0x3021);
    assert_eq!(mbcjmstojis(0x0041), 0);
    assert!(ismbblead(0x82) && ismbblead(0xE0) && !ismbblead(0xA1) && ismbbkana(0xA1));
}

fn glyph_bytes(jis: u16, left: bool) -> Vec<u8> {
    outportb(0xA1, (jis & 0xFF) as u8);
    outportb(0xA3, ((jis >> 8) as u8) - 0x20);
    (0..16u8)
        .map(|line| {
            outportb(0xA5, if left { line | 0x20 } else { line });
            inportb(0xA9)
        })
        .collect()
}

#[test]
fn cg_rom_ports() {
    fresh();
    let a = glyph_bytes(0x2900 + b'A' as u16, true);
    assert!(a.iter().any(|b| *b != 0), "'A' has dots");
    assert!(glyph_bytes(0x2900 + b'A' as u16, false).iter().all(|b| *b == 0), "halfwidth: no right half");
    assert!(glyph_bytes(0x2B21, true).iter().all(|b| *b == 0), "blank");

    let hira_a_left = glyph_bytes(0x2422, true);
    let hira_a_right = glyph_bytes(0x2422, false);
    assert!(hira_a_left.iter().any(|b| *b != 0) && hira_a_right.iter().any(|b| *b != 0));

    // Gaiji RAM is writable, the ROM isn't
    outportb(0xA1, 0x21);
    outportb(0xA3, 0x76 - 0x20);
    outportb(0xA5, 0x20 | 3);
    outportb(0xA9, 0xC3);
    assert_eq!(inportb(0xA9), 0xC3);
    outportb(0xA1, (0x2422 & 0xFF) as u8);
    outportb(0xA3, (0x24 - 0x20) as u8);
    outportb(0xA5, 0x20 | 3);
    let before = inportb(0xA9);
    outportb(0xA9, !before);
    assert_eq!(inportb(0xA9), before);
}

#[test]
fn putsa_draws_glyphs_with_effects() {
    fresh();
    graph_putsa_fx(0, 0, 7, b"A");
    let normal = count(7, 0, 7, 0, 15);
    assert!(normal > 10, "{normal}");
    assert_eq!(count(7, 8, 40, 0, 20), 0);
    assert_eq!(count(7, 0, 40, 16, 20), 0);

    // Bold adds dots
    fresh();
    graph_putsa_fx(0, 0, 7 | FX_WEIGHT_BOLD, b"A");
    let bold = count(7, 0, 7, 0, 15);
    assert!(bold > normal, "{bold} > {normal}");
    fresh();
    graph_putsa_fx(0, 0, 7 | FX_WEIGHT_BLACK, b"A");
    assert!(count(7, 0, 7, 0, 15) > normal);

    // Reverse: halfwidth glyphs are inverted over their 8 dots
    fresh();
    graph_putsa_fx(0, 0, 7 | FX_REVERSE, b"A");
    assert_eq!(count(7, 0, 7, 0, 15), 8 * 16 - normal);

    // Full-width glyphs, at an unaligned position
    fresh();
    graph_putsa_fx(19, 4, 7, &sjis("あ"));
    assert_eq!(count(7, 0, 18, 0, 40), 0);
    assert!(count(7, 19, 34, 4, 19) > 20);
    assert_eq!(count(7, 36, 80, 0, 40), 0);

    // Clear background + underline
    fresh();
    graph_r_hline(0, 100, 8, 5);
    graph_putsa_fx(0, 0, 7 | FX_CLEAR_BG | FX_UNDERLINE, b"AB");
    assert_eq!(text_extent_fx(0, b"AB"), 16);
    let m = machine();
    assert_eq!(m.pixel(0, 0, 17), 7);
    assert_eq!(m.pixel(0, 15, 17), 7);
    assert_eq!(m.pixel(0, 16, 17), 0);
    assert_ne!(m.pixel(0, 3, 8), 5, "background was cleared");
    assert_eq!(m.pixel(0, 16, 8), 5, "...but only below the text");
}

#[test]
fn putsa_stops_at_the_right_edge_and_handles_control_chars() {
    fresh();
    // Halfwidth glyph at x = 632 fits, the next one at 640 doesn't
    graph_putsa_fx(632, 0, 7, b"AA");
    assert!(count(7, 632, 639, 0, 15) > 10);
    // Control characters become halfwidth spaces
    fresh();
    graph_putsa_fx(0, 0, 7, b"\x01A");
    assert_eq!(count(7, 0, 7, 0, 15), 0);
    assert!(count(7, 8, 15, 0, 15) > 10);
}

#[test]
fn printf_and_fullwidth_numbers() {
    fresh();
    graph_printf_fx(0, 0, 7, &format!("{:>3}", 5));
    assert_eq!(count(7, 0, 15, 0, 15), 0, "two leading spaces");
    assert!(count(7, 16, 23, 0, 15) > 10);

    fresh();
    graph_putfwnum_fx(0, 0, 7, 3, 42, 0, false);
    assert_eq!(count(7, 0, 15, 0, 15), 0, "leading zero is not put");
    assert!(count(7, 16, 31, 0, 15) > 20);
    assert!(count(7, 32, 47, 0, 15) > 20);

    // Only digits that changed are blitted
    fresh();
    graph_putfwnum_fx(0, 0, 7, 3, 42, 40, false);
    assert_eq!(count(7, 16, 31, 0, 15), 0, "4 is unchanged");
    assert!(count(7, 32, 47, 0, 15) > 20);

    // Leading zeroes on request
    fresh();
    graph_putfwnum_fx(0, 0, 7, 3, 0, 0, true);
    assert!(count(7, 0, 47, 0, 15) > 60);
}
