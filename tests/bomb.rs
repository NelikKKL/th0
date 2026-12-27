//! Headless tests for the bomb and the giant text animations.

use th01_web::pc98::*;
use th01_web::platform::x86real::pc98::machine::*;
use th01_web::th01::formats::ptn::ptn_new;
use th01_web::th01::hardware::graph::*;
use th01_web::th01::hardware::tram_x16::*;
use th01_web::th01::hardware::vsync::vsync_init;
use th01_web::th01::main::player::bomb::bomb_update_and_render;
use th01_web::th01::main::player::player::{player_invincibility_time, player_left};
use th01_web::th01::main::stage::palette::stage_palette_set;
use th01_web::th01::main_01::{bomb_damaging, stage_num_animate};
use th01_web::th01::sprites::main_ptn::PTN_SLOT_MIKO;

#[test]
fn bomb_damages_after_frame_50_and_ends_on_frame_140() {
    machine_reset();
    vsync_init();
    graph_accesspage_func(0);
    ptn_new(PTN_SLOT_MIKO, 24);
    let mut pal = unsafe { z_Palettes };
    pal[3] = RGB4 { r: 1, g: 2, b: 3 };
    stage_palette_set(&pal);
    unsafe { player_left = 304 };

    for frame in 0..140 {
        assert!(!bomb_update_and_render(frame));
        assert_eq!(unsafe { bomb_damaging }, frame >= 50);
    }
    assert!(bomb_update_and_render(140));
    assert!(!unsafe { bomb_damaging });
    assert_eq!(unsafe { player_invincibility_time }, 100);
    assert!(unsafe { z_Palettes } == pal);
}

#[test]
fn glyphs_are_scaled_up_into_text_ram() {
    machine_reset();
    vsync_init();
    let mut cursor = TRAMCursor::new();
    cursor.putkanji_for_5_rows(0x0020, TX_BLACK);
    cursor.put_center_margin(TX_BLACK);
    // Row 5, after 12 margin pairs
    let first = ((5 * 80) + 24) * 2;
    assert_eq!(machine().tram_atrb[0], TX_BLACK);
    cursor.putkanji(0x0020, TX_RED | TX_REVERSE);
    assert_eq!(machine().tram_atrb[first], TX_RED | TX_REVERSE);
    assert_eq!(machine().tram_atrb[first + 2], TX_RED | TX_REVERSE);

    // Ends with a cleared text layer
    stage_num_animate(12);
    assert!(machine().tram_atrb.iter().all(|&a| a != TX_RED | TX_REVERSE));
}
