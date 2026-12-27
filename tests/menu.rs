//! Headless tests for the 2× scaler and the Game Over animation. (The menus
//! themselves wait for key presses.)

use th01_web::planar::grcg_put8;
use th01_web::platform::x86real::pc98::machine::*;
use th01_web::th01::formats::ptn::ptn_new;
use th01_web::th01::hardware::graph::*;
use th01_web::th01::hardware::grp2xscs::graph_2xscale_byterect_1_to_0_slow;
use th01_web::th01::hardware::vsync::vsync_init;
use th01_web::th01::main::player::gameover::player_gameover_animate;
use th01_web::th01::main_01::rem_bombs;
use th01_web::th01::resident::resident;
use th01_web::th01::sprites::main_ptn::{PTN_SLOT_MIKO, PTN_SLOT_STG};

#[test]
fn page_1_is_scaled_up_onto_page_0() {
    machine_reset();
    graph_accesspage_func(1);
    // One white dot at (1, 0)
    grcg_setcolor_rmw(7);
    grcg_put8(0, 0x40);
    grcg_off_func();
    graph_accesspage_func(0);

    graph_2xscale_byterect_1_to_0_slow(64, 100, 0, 0, 16, 16);

    let color = |x: usize, y: usize| machine().pixel(0, x, y);
    assert_eq!((color(65, 100), color(66, 100), color(67, 101)), (0, 7, 7));
    assert_eq!((color(68, 100), color(66, 102)), (0, 0));
}

#[test]
fn game_over_resets_the_bombs() {
    machine_reset();
    vsync_init();
    graph_accesspage_func(0);
    ptn_new(PTN_SLOT_STG, 8);
    ptn_new(PTN_SLOT_MIKO, 24);
    unsafe {
        rem_bombs = 5;
        resident.rem_bombs = 0;
    }
    player_gameover_animate();
    assert_eq!(unsafe { (resident.rem_bombs, rem_bombs != 5) }, (1, true));
}
