//! Headless tests for the first parts of th01/main.

use th01_web::libs::master_lib::random::irand_init;
use th01_web::pc98::*;
use th01_web::platform::x86real::pc98::machine::*;
use th01_web::th01::formats::ptn::ptn_new;
use th01_web::th01::hardware::graph::*;
use th01_web::th01::main::boss::palette::*;
use th01_web::th01::main::hud::hp::*;
use th01_web::th01::main::particle::*;
use th01_web::th01::main::playfld::*;
use th01_web::th01::main::stage::palette::*;
use th01_web::th01::sprites::main_ptn::*;

fn fresh() {
    machine_reset();
    graph_accesspage_func(0);
}

#[test]
fn hp_bar_increments_and_decrements() {
    fresh();
    ptn_new(PTN_SLOT_BG_HUD, PTN_BG_last - PTN_BG_first + 1);
    unsafe {
        hud_hp_first_redwhite = 2;
        hud_hp_first_white = 4;
    }
    for cur in 0..8 {
        assert_eq!(hud_hp_increment(8, cur), cur == 7);
    }
    for page in 0..2 {
        let m = machine();
        assert_eq!(m.pixel(page, 128, 48), 10, "red");
        assert_eq!(m.pixel(page, 135, 48), 0, "gap between points");
        assert_eq!((m.pixel(page, 144, 48), m.pixel(page, 145, 48)), (10, 7), "red/white");
        assert_eq!(m.pixel(page, 160, 62), 7, "white, last row");
        assert_eq!(m.pixel(page, 160, 63), 0);
    }

    // Odd: unblits points 6 and 7, then redraws 6
    hud_hp_decrement(7);
    for page in 0..2 {
        assert_eq!(machine().pixel(page, 176, 48), 7);
        assert_eq!(machine().pixel(page, 184, 48), 0);
    }
    hud_hp_decrement(6);
    for page in 0..2 {
        assert_eq!(machine().pixel(page, 176, 48), 0);
        assert_eq!(machine().pixel(page, 168, 48), 7);
    }
}

fn lit() -> Vec<(usize, usize)> {
    let m = machine();
    (0..400)
        .flat_map(|y| (0..640).map(move |x| (x, y)))
        .filter(|&(x, y)| m.pixel(0, x, y) != 0)
        .collect()
}

// The particle system keeps static state, so it only gets this one test.
#[test]
fn particles_spawn_and_fall_from_the_top() {
    fresh();
    irand_init(1);
    particles_unput_update_render(PO_INITIALIZE, V_WHITE);

    particles_unput_update_render(PO_TOP, V_WHITE);
    assert!(lit().is_empty(), "nothing spawns on odd frames");

    particles_unput_update_render(PO_TOP, V_WHITE);
    let first = lit();
    assert_eq!(first.len(), 1);
    let (x, speed) = first[0];
    assert!((1..=10).contains(&speed));

    particles_unput_update_render(PO_TOP, V_WHITE);
    assert_eq!(lit(), vec![(x, speed * 2)], "the old dot is unblitted");

    particles_unput_update_render(PO_TOP, V_WHITE);
    assert_eq!(lit().len(), 2);
}

#[test]
fn random_positions_stay_in_the_playfield() {
    irand_init(1);
    assert_eq!(playfield_fraction_x(1.0), 640);
    assert_eq!(playfield_fraction_y(1.0), 336);
    for _ in 0..200 {
        assert!((0..640).contains(&playfield_rand_x(0.0, 1.0)));
        assert!((160..480).contains(&playfield_rand_x(0.25, 0.75)));
        assert!((64..400).contains(&playfield_rand_y(0.0, 1.0)));
    }
}

#[test]
fn stage_and_boss_palettes_are_copied() {
    fresh();
    let mut pal = unsafe { z_Palettes };
    pal[3] = RGB4 { r: 1, g: 2, b: 3 };

    stage_palette_set(&pal);
    assert!(unsafe { stage_palette } == pal);

    z_palette_set_all_show(&pal);
    boss_palette_snap();
    z_palette_set_show(3, 0, 0, 0);
    boss_palette_show();
    assert!(unsafe { z_Palettes } == pal);
}
