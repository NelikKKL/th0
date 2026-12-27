//! Port of th01/main/boss/b15j.cpp: Jigoku Stage 15 Boss - Kikuri

use super::boss::boss_nop;
use super::defeat::boss_defeat_animate;
use super::entity_a::*;
use super::hit::boss_hit_update_and_render;
use super::palette::*;
use crate::libs::master_lib::atan::iatan2;
use crate::libs::master_lib::random::irand;
use crate::pc98::*;
use crate::planar::*;
use crate::th01::formats::ptn::{ptn_free, ptn_load};
use crate::th01::formats::ptn_main::{ptn_put_quarter_8, ptn_sloppy_unput_before_alpha_put};
use crate::th01::hardware::frmdelay::frame_delay;
use crate::th01::hardware::graph::{
    graph_accesspage_func, z_Palettes, z_palette_set_all_show, z_palette_set_show,
};
use crate::th01::hardware::grpinv32::entrance_rings_update_and_render;
use crate::th01::hardware::input_mf::player_is_hit;
use crate::th01::main::bullet::laser_s::*;
use crate::th01::main::bullet::pellet::*;
use crate::th01::main::hud::hp::*;
use crate::th01::main::particle::*;
use crate::th01::main::player::orb::*;
use crate::th01::main::player::player::*;
use crate::th01::main::playfld::*;
use crate::th01::main::select_r::*;
use crate::th01::main::stage::palette::{stage_palette, stage_palette_set};
use crate::th01::main::stage::stageobj::scene_init_and_load;
use crate::th01::math::polar::{polar_x, polar_y};
use crate::th01::math::subpixel::*;
use crate::th01::snd::mdrv2::{mdrv2_bgm_fade_out_nonblock, mdrv2_se_play};
use crate::th01::sprites::main_ptn::*;
use crate::th01::sprites::pellet::{PELLET_H, PELLET_W};
use crate::th01::v_colors::V_WHITE;

// Coordinates
// -----------

const DISC_CENTER_X: screen_x_t = 320;
const DISC_CENTER_Y: screen_y_t = 180;
const DISC_RADIUS: pixel_t = 90;

const EYE_LEFT_CENTER_X: screen_x_t = 307;
const EYE_RIGHT_CENTER_X: screen_x_t = 336;
const EYE_BOTTOM: screen_y_t = 147;

// That's... not quite where the light ball is?
const LIGHTBALL_CENTER_X: screen_x_t = 320;
const LIGHTBALL_CENTER_Y: screen_y_t = 224;

const HITBOX_W: pixel_t = 128;
const HITBOX_H: pixel_t = 80;

const HITBOX_LEFT: screen_x_t = DISC_CENTER_X - (HITBOX_W / 2);
const HITBOX_RIGHT: screen_x_t = DISC_CENTER_X + (HITBOX_W / 2) - ORB_W;
const HITBOX_CENTER_Y: screen_y_t = DISC_CENTER_Y - 8;

// Not the actual Y coordinates of the original hitbox, due to a sign confusion
// bug in kikuri_hittest_orb()!
const HITBOX_TOP: screen_y_t = HITBOX_CENTER_Y - (HITBOX_H / 2);
const HITBOX_BOTTOM: screen_y_t = HITBOX_CENTER_Y + (HITBOX_H / 2) - ORB_H;

const SOUL_W: pixel_t = 32;
const SOUL_H: pixel_t = 32;
const TEAR_W: pixel_t = 16;
const TEAR_H: pixel_t = 16;
const RIPPLE_W: pixel_t = 16;

const SOUL_AREA_LEFT: screen_x_t = PLAYFIELD_LEFT + (PLAYFIELD_W / 20);
const SOUL_AREA_TOP: screen_y_t = PLAYFIELD_TOP;
const SOUL_AREA_RIGHT: screen_x_t = PLAYFIELD_RIGHT - (PLAYFIELD_W / 20) - SOUL_W;
const SOUL_AREA_BOTTOM: screen_y_t = PLAYFIELD_BOTTOM;

const TEAR_TOP_MAX: screen_y_t = PLAYFIELD_BOTTOM - TEAR_H;
// -----------

const COL_LIGHTBALL: usize = 5;
const COL_LASER: vc2 = 10;

// Always denotes the last phase that ends with that amount of HP.
const HP_TOTAL: i16 = 14;
const HP_PHASE_2_END: i16 = 10;
const HP_PHASE_5_END: i16 = 6;

const FLASH_COLORS: [vc2; 4] = [6, 11, 8, 2];

// Entities
// --------

const SOUL_COUNT: usize = 2;
const SOUL_CELS: i16 = 3;
const TEAR_COUNT: usize = 10;

/// Nonzero values are also used to indicate whether a given tear is alive.
static mut tear_anim_frame: [i8; TEAR_COUNT] = [0; TEAR_COUNT];

static mut souls: [CBossEntity; SOUL_COUNT] = [CBossEntity::new(); SOUL_COUNT];
static mut tears: [CBossEntity; TEAR_COUNT] = [CBossEntity::new(); TEAR_COUNT];

unsafe fn soul_center_x(i: usize) -> screen_x_t {
    souls[i].cur_left + (SOUL_W / 2)
}

unsafe fn soul_center_y(i: usize) -> screen_y_t {
    souls[i].cur_top + (SOUL_H / 2)
}

unsafe fn soul_pos_set(i: usize, left: screen_x_t, top: screen_y_t) {
    souls[i].pos_set_clamped(
        left,
        top,
        50,
        SOUL_AREA_LEFT,
        SOUL_AREA_RIGHT,
        SOUL_AREA_TOP,
        SOUL_AREA_BOTTOM,
    );
}
// --------

// .PTN
// ----

const PTN_SLOT_RIPPLE: main_ptn_slot_t = PTN_SLOT_BOSS_1;
const PTN_RIPPLE: i16 = PTN_ID(PTN_SLOT_RIPPLE, 0);

const C_RIPPLE_LOW: i16 = 0;
const C_RIPPLE_HIGH: i16 = 1;
const C_RIPPLE_EMPTY: i16 = 3;
// ----

// State
// -----

const P4_SOUL_ACTIVATION: i16 = 0;
const P4_PATTERN: i16 = 1;
const P4_DONE: i16 = 2;

/// Everything else the original keeps in global or `static` variables.
#[derive(Clone, Copy)]
struct State {
    boss_phase: i8,
    boss_phase_frame: i16,
    boss_hp: i16,
    invincibility_frame: i16,
    invincible: bool,
    entrance_ring_radius_base: pixel_t,
    initial_hp_rendered: bool,
    /// `subphase_4` or `phase_6_pattern`
    u1: i16,
    patterns_done: i16,
    /// `interval` or `speed_multiplied_by_8`
    pattern_state: i16,
    // pattern_symmetric_spiral_from_disc()
    spiral_angle: u8,
    drift: u8,
    distance: pixel_t,
    // pattern_4_spiral_along_disc()
    disc_angle: u8,
    // pattern_vertical_lasers_from_top()
    random_range_x_half: pixel_t,
}

const STATE_INIT: State = State {
    boss_phase: 0,
    boss_phase_frame: 0,
    boss_hp: 0,
    invincibility_frame: 0,
    invincible: false,
    entrance_ring_radius_base: 0,
    initial_hp_rendered: false,
    u1: P4_SOUL_ACTIVATION,
    patterns_done: 0,
    pattern_state: 0,
    spiral_angle: 0,
    drift: 0,
    distance: 0,
    disc_angle: 0,
    random_range_x_half: 0,
};

static mut s: State = STATE_INIT;
// -----

pub fn kikuri_phase() -> i8 {
    unsafe { s.boss_phase }
}

pub fn kikuri_hp() -> i16 {
    unsafe { s.boss_hp }
}

pub fn kikuri_load() {
    unsafe {
        // The original gets all of this from being a freshly started process.
        s = STATE_INIT;
        souls = [CBossEntity::new(); SOUL_COUNT];
        tears = [CBossEntity::new(); TEAR_COUNT];

        pellet_interlace = true;
        Pellets.unknown_seven = 7;

        // ZUN bloat: The actual palette is captured later, in kikuri_main().
        boss_palette_snap();

        tear_anim_frame = [0; TEAR_COUNT];

        souls[0].load("tamasii.bos", 0);
        let soul = souls[0];
        souls[1].metadata_assign(&soul);

        tears[0].load("tamasii2.bos", 1);
        ptn_load(PTN_SLOT_RIPPLE, "tamayen.ptn");
        let tear = tears[0];
        for i in 1..TEAR_COUNT {
            tears[i].metadata_assign(&tear);
        }
    }
    kikuri_setup();

    // ZUN bloat: Redundant, no particles are shown in this fight.
    particles_unput_update_render(PO_INITIALIZE, V_WHITE);
}

pub fn kikuri_setup() {
    unsafe {
        s.boss_phase = 0;
        s.boss_phase_frame = 0;

        // Same HP and phase settings as Elis.
        s.boss_hp = HP_TOTAL;
        hud_hp_first_white = HP_PHASE_2_END as u16;
        hud_hp_first_redwhite = HP_PHASE_5_END as u16;

        soul_pos_set(0, 0, 0);
        soul_pos_set(1, 0, 0);

        boss_post_defeat_palette = Palette4 {
            colors: [RGB4 { r: 0, g: 0, b: 0 }; COLOR_COUNT],
        };
    }
}

pub fn kikuri_free() {
    bos_entity_free(0);
    bos_entity_free(1);
    ptn_free(PTN_SLOT_RIPPLE);
}

fn kikuri_hittest_orb() -> bool {
    // Did you mean: > HITBOX_TOP? Using < describes a hitbox from the top of
    // the playfield *until* that point instead...
    unsafe {
        orb_cur_left > HITBOX_LEFT
            && orb_cur_left < HITBOX_RIGHT
            && orb_cur_top < HITBOX_TOP
            && orb_cur_top < HITBOX_BOTTOM
    }
}

unsafe fn soul_move_and_render(i: usize, delta_x: pixel_t, delta_y: pixel_t) {
    souls[i].locked_move_unput_and_put_8(delta_x, delta_y, 1);
    if (s.boss_phase_frame % 12) == 0 {
        let image = souls[i].image();
        if image >= (SOUL_CELS - 1) {
            souls[i].set_image(0);
        } else {
            souls[i].set_image(image + 1);
        }
    }
}

unsafe fn tears_add(left: screen_x_t, top: screen_y_t) {
    for i in 0..TEAR_COUNT {
        if tear_anim_frame[i] == 0 {
            tears[i].pos_set_clamped(
                left,
                top,
                50,
                SOUL_AREA_LEFT,
                SOUL_AREA_RIGHT,
                SOUL_AREA_TOP,
                SOUL_AREA_BOTTOM,
            );
            tears[i].set_image(0);
            tear_anim_frame[i] = 1;
            return;
        }
    }
}

unsafe fn tear_ripple_hittest(left: screen_x_t, extra_w: pixel_t) {
    if !player_invincible {
        // Translation: 8 pixels in Reimu's center vs. 10 pixels in the ripple
        // sprite's center.
        //
        // ZUN bug: ... except that ripples are rendered at byte-aligned X
        // positions, while this uses the internal X coordinate.
        if player_left >= (left - ((PLAYER_W / 4) + (RIPPLE_W / 2)))
            && player_left <= (left + extra_w)
        {
            player_is_hit = true;
        }
    }
}

unsafe fn tears_update_and_render() {
    for i in 0..TEAR_COUNT {
        if tear_anim_frame[i] != 0 {
            if tears[i].cur_top <= TEAR_TOP_MAX {
                tears[i].locked_move_unput_and_put_8(0, 8, 1);
            } else {
                let left = tears[i].cur_left;
                ripple_update_and_render(left, TEAR_TOP_MAX, &mut tear_anim_frame[i]);
            }
        }
    }
}

unsafe fn ripple_update_and_render(
    tear_left: screen_x_t,
    tear_top_max: screen_y_t,
    frame: &mut i8,
) {
    // The ripple effect relies entirely on previous cels not being unblitted,
    // and the bottom 8 pixels of the C_RIPPLE_HIGH sprite being flood-filled.
    // Expects [ptn_sloppy_unput_before_alpha_put] to be `true`.
    let put = |left: screen_x_t, fr: i16| {
        let offset_y: pixel_t = if fr == 0 {
            0
        } else if fr <= 5 {
            8 * (fr - 1)
        } else if fr <= 9 {
            8 * (9 - fr)
        } else {
            0
        };
        let cel = if fr == 0 {
            C_RIPPLE_LOW
        } else if fr <= 4 {
            C_RIPPLE_HIGH
        } else if fr <= 9 {
            C_RIPPLE_LOW
        } else {
            C_RIPPLE_EMPTY // effectively just unblitting the sprite
        };
        ptn_put_quarter_8(left, tear_top_max - offset_y, PTN_RIPPLE, cel);
    };
    let center = |fr: i16| put(tear_left, fr);
    let inner = |fr: i16| {
        put(tear_left - RIPPLE_W, fr);
        put(tear_left + RIPPLE_W, fr);
    };
    let outer = |fr: i16| {
        put(tear_left - (2 * RIPPLE_W), fr);
        put(tear_left + (2 * RIPPLE_W), fr);
    };

    *frame += 1;
    let f = *frame;

    // ZUN bug: Ripple sprites can be blitted to non-word-aligned X positions,
    // which this hack doesn't support, leaving empty 8-pixel stripes.
    ptn_sloppy_unput_before_alpha_put = true;

    // Ultimate hardcoding!
    let near = (tear_left - RIPPLE_W, RIPPLE_W * 2);
    let far = (tear_left - (RIPPLE_W * 2), RIPPLE_W * 4);
    if f < 5 {
        center(0);
        tear_ripple_hittest(tear_left, 0);
        mdrv2_se_play(7);
    } else if f < 10 {
        center(1);
        tear_ripple_hittest(tear_left, 0);
    } else if f < 15 {
        tear_ripple_hittest(near.0, near.1);
        center(2);
        inner(0);
    } else if f < 20 {
        tear_ripple_hittest(near.0, near.1);
        center(3);
        inner(1);
    } else if f < 25 {
        tear_ripple_hittest(far.0, far.1);
        center(4);
        inner(2);
        outer(0);
    } else if f < 30 {
        tear_ripple_hittest(far.0, far.1);
        center(5);
        inner(3);
        outer(1);
    } else if f < 35 {
        tear_ripple_hittest(far.0, far.1);
        center(6);
        inner(4);
        outer(2);
    } else if f < 40 {
        tear_ripple_hittest(far.0, far.1);
        center(7);
        inner(5);
        outer(3);
    } else if f < 45 {
        tear_ripple_hittest(far.0, far.1);
        center(8);
        inner(6);
        outer(4);
    } else if f < 50 {
        tear_ripple_hittest(far.0, far.1);
        center(9);
        inner(7);
        outer(5);
    } else if f < 55 {
        tear_ripple_hittest(far.0, far.1);
        center(10);
        inner(8);
        outer(6);
    } else if f < 60 {
        tear_ripple_hittest(far.0, far.1);
        inner(9);
        outer(7);
    } else if f < 65 {
        inner(10);
        outer(8);
    } else if f < 70 {
        outer(9);
    } else if f < 75 {
        outer(10);
    } else {
        *frame = 0;
    }

    ptn_sloppy_unput_before_alpha_put = false;
}

/// Must be called for the rest of the fight after the first call in order to
/// not leave inactive soul, tear, and ripple sprites in VRAM.
unsafe fn souls_move_diagonally_and_render_tears_update_and_render(
    velocity_base_x: pixel_t,
    velocity_base_y: pixel_t,
) {
    let delta_x = polar_x(0, velocity_base_x, s.boss_phase_frame as i32);

    // Using polar_x() rather than polar_y() is what makes this movement
    // diagonal instead of elliptic.
    let delta_y = polar_x(0, velocity_base_y, s.boss_phase_frame as i32);

    tears_update_and_render();
    soul_move_and_render(0, delta_x, delta_y);
    soul_move_and_render(1, -delta_x, delta_y);
}

/// What's a EGC?
unsafe fn graph_copy_line_1_to_0_masked(y: vram_y_t, mask: dots16_t) {
    if y < 0 || y > (RES_Y - 1) {
        return;
    }
    let mut vo = vram_offset_muldiv(0, y);
    for _word_x in 0..(ROW_SIZE / 2) {
        for plane in [PL_B, PL_R, PL_G, PL_E] {
            graph_accesspage_func(1);
            let p1: dots16_t = vram_chunk::<dots16_t>(plane, vo) & mask;
            graph_accesspage_func(0);
            vram_put::<dots16_t>(plane, vo, p1);
        }
        vo += 2;
    }
}

unsafe fn entrance_symmetric_line_1_to_0(y: vram_y_t, offset: pixel_t, mask: dots16_t) {
    graph_copy_line_1_to_0_masked(y - offset, mask);
    graph_copy_line_1_to_0_masked((RES_Y - 1) - y + offset, mask);
}

// Patterns
// --------

unsafe fn pattern_symmetric_spiral_from_disc() {
    if s.boss_phase_frame < 100 {
        return;
    }
    if s.boss_phase_frame == 100 {
        s.spiral_angle = 0x00;
        s.drift = 0x00;
        s.pattern_state = select_for_rank(4, 3, 2, 1);
        s.distance = select_for_rank(
            DISC_RADIUS,
            DISC_RADIUS,
            DISC_RADIUS,
            (DISC_RADIUS / 2) + 5,
        );
    }
    if (s.boss_phase_frame % s.pattern_state) == 0 {
        for offset in [0x00u8, 0x80] {
            let angle = s.spiral_angle.wrapping_add(offset);
            let left = polar_x(DISC_CENTER_X, s.distance, angle as i32);
            let top = polar_y(DISC_CENTER_Y, s.distance, angle as i32);
            Pellets.add_single(
                left,
                top,
                angle.wrapping_add(s.drift),
                to_sp(3.125),
                PM_REGULAR,
                0,
                0,
                0,
            );
        }

        if s.boss_phase_frame >= 900 {
            s.boss_phase_frame = 0;
        }
        s.spiral_angle = s.spiral_angle.wrapping_sub(0x08);
        s.drift = s.drift.wrapping_add(1);
    }
}

unsafe fn pattern_spinning_aimed_rings() {
    const RING: i32 = 8;

    let interval: i16 = select_for_rank(80, 60, 55, 50);

    if (s.boss_phase_frame % interval) != 0 {
        return;
    }
    for i in 0..RING {
        let left = polar_x(LIGHTBALL_CENTER_X - (PELLET_W / 2), 16, i * (0x100 / RING));
        let top = polar_y(LIGHTBALL_CENTER_Y, 16, i * (0x100 / RING));
        let angle = iatan2(
            (player_center_y() + (PELLET_H / 2)) - LIGHTBALL_CENTER_Y,
            (player_center_x() + (PELLET_W / 2)) - LIGHTBALL_CENTER_X,
        ) as u8;
        Pellets.add_single(
            left,
            top,
            angle,
            to_sp(3.0),
            PM_SPIN,
            to_sp(2.0),
            LIGHTBALL_CENTER_X - PELLET_W,
            LIGHTBALL_CENTER_Y,
        );
    }
}

unsafe fn phase_4_souls_activate() -> i16 {
    if s.boss_phase_frame == 200 {
        for i in 0..SOUL_COUNT {
            soul_pos_set(
                i,
                LIGHTBALL_CENTER_X - (SOUL_W / 2),
                LIGHTBALL_CENTER_Y - (SOUL_H / 2),
            );
        }
    } else if s.boss_phase_frame > 200 && (s.boss_phase_frame % 2) == 0 {
        soul_move_and_render(0, -4, -3);
        soul_move_and_render(1, 4, -3);
        if souls[0].cur_top < (SOUL_AREA_TOP + playfield_fraction_y(2.0 / 21.0)) {
            return P4_PATTERN;
        }
    }
    P4_SOUL_ACTIVATION
}

unsafe fn pattern_souls_spreads() -> i16 {
    soul_move_and_render(0, 0, 0);
    soul_move_and_render(1, 0, 0);

    if (s.boss_phase_frame % 80) == 0 {
        for i in 0..SOUL_COUNT {
            let left = soul_center_x(i) - (PELLET_W / 2);
            let top = soul_center_y(i) - PELLET_H;
            let group = select_for_rank(
                PG_2_SPREAD_WIDE_AIMED,
                PG_3_SPREAD_WIDE_AIMED,
                PG_5_SPREAD_WIDE_AIMED,
                // Not aimed on Lunatic?
                PG_5_SPREAD_WIDE,
            );
            Pellets.add_group(left, top, group, to_sp(3.4375));
        }
    }
    // Note how [boss_phase_frame] carries over from phase_4_souls_activate().
    if s.boss_phase_frame > 600 {
        return P4_DONE;
    }
    P4_PATTERN
}

unsafe fn pattern_souls_drop_tears_and_move_diagonally() {
    if s.boss_phase_frame < 10 {
        s.pattern_state = select_for_rank(200, 160, 140, 120);
    }
    if (s.boss_phase_frame % s.pattern_state) == 0 {
        for i in 0..SOUL_COUNT {
            tears_add(
                soul_center_x(i) - (TEAR_W / 4), // Not half?!
                soul_center_y(i) - (TEAR_H / 2),
            );
        }
    }
    souls_move_diagonally_and_render_tears_update_and_render(6, 2);
}

unsafe fn fire_aimed_eye_laser(
    i: usize,
    origin_left: screen_x_t,
    aim_offset_x: pixel_t,
    speed_multiplied_by_8: i16,
    w: pixel_t,
) {
    shootout_lasers[i].spawn(
        origin_left,
        EYE_BOTTOM,
        player_left + aim_offset_x,
        PLAYFIELD_BOTTOM,
        speed_multiplied_by_8,
        COL_LASER,
        20,
        w,
    );
}

unsafe fn pattern_two_crossed_eye_lasers() {
    // Yup, first firing on [boss_phase_frame] 400.
    if s.boss_phase_frame > 200 && (s.boss_phase_frame % 200) == 0 {
        const LASER_W: pixel_t = 8;
        const OFFSET_X: pixel_t = (PLAYFIELD_W / 10) - (LASER_W / 2);
        let speed = to_sp(6.25) / 2;

        fire_aimed_eye_laser(0, EYE_LEFT_CENTER_X, OFFSET_X, speed, LASER_W);
        fire_aimed_eye_laser(1, EYE_RIGHT_CENTER_X, -OFFSET_X, speed, LASER_W);
        mdrv2_se_play(6);
    }
}

unsafe fn pattern_souls_single_aimed_pellet_and_move_diagonally() {
    if (s.boss_phase_frame % 200) == 0 {
        for i in 0..SOUL_COUNT {
            Pellets.add_group(
                soul_center_x(i) - (PELLET_W / 2),
                soul_center_y(i) - (PELLET_H / 2),
                PG_1_AIMED,
                to_sp(2.5),
            );
        }
    }
    souls_move_diagonally_and_render_tears_update_and_render(4, 2);
}

unsafe fn pattern_4_spiral_along_disc() -> i16 {
    if s.boss_phase_frame < 100 {
        return 0;
    }
    if s.boss_phase_frame == 100 {
        s.disc_angle = 0x20;
        s.pattern_state = select_for_rank(14, 8, 6, 4);
    }
    if (s.boss_phase_frame % s.pattern_state) == 0 {
        const RING: i32 = 2;

        let mut i: i32 = 0;
        while i < (RING * 2) {
            let angle = (s.boss_phase_frame as i32 * 4) + ((0x100 / RING) * i);
            let left = polar_x(DISC_CENTER_X, DISC_RADIUS, angle);
            let top = polar_y(DISC_CENTER_Y, DISC_RADIUS, angle);
            for offset in [0x00u8, 0x40, 0x80, 0xC0] {
                Pellets.add_single(
                    left,
                    top,
                    s.disc_angle.wrapping_add(offset),
                    to_sp(2.25),
                    PM_REGULAR,
                    0,
                    0,
                    0,
                );
            }
            i += 2;
        }
        if s.boss_phase_frame <= 600 {
            s.disc_angle = s.disc_angle.wrapping_sub(0x05);
        } else {
            s.boss_phase_frame = 0;
            return 1;
        }
    }
    0
}

unsafe fn pattern_single_lasers_from_left_eye() -> i16 {
    const ORIGIN_X: screen_x_t = EYE_LEFT_CENTER_X;
    const LASER_W: pixel_t = 4;
    // Should *technically* subtract (LASER_W / 2).
    const RANGE_X: pixel_t = (PLAYFIELD_W / 10) - LASER_W;

    let frame = s.boss_phase_frame;
    if frame <= 200 {
        return 1; // ZUN bloat
    }
    if frame == 250 {
        s.pattern_state = select_laser_speed_for_rank(6.5, 7.0, 7.5, 8.0);
    }
    if (250..=400).contains(&frame) && ((frame - 250) % 30) == 0 {
        let i = ((frame - 250) / 30) as usize;
        mdrv2_se_play(6);
        let offset = (irand() % (RANGE_X * 2)) - RANGE_X;
        fire_aimed_eye_laser(i, ORIGIN_X, offset, s.pattern_state, LASER_W);
    }
    if frame > 500 {
        s.boss_phase_frame = 0;
        return 2;
    }
    1
}

unsafe fn pattern_souls_symmetric_rain_lines() -> i16 {
    if s.boss_phase_frame > 100 {
        // Yes, this condition can never be true here. This pattern always runs
        // after pattern_single_lasers_from_left_eye(), so it reuses the
        // [pattern_state] of that one (a laser speed), and reinterprets it as
        // an interval. Therefore, the actual values are (52, 56, 60, 64).
        if s.boss_phase_frame == 100 {
            s.pattern_state = select_for_rank(35, 25, 23, 22);
        }
        if (s.boss_phase_frame % s.pattern_state) == 0 {
            for i in 0..SOUL_COUNT {
                let left = soul_center_x(i) - (PELLET_W / 2);
                let top = soul_center_y(i) - (PELLET_H / 2);
                pellets_add_single_rain(left, top, 0x00, 3.0);
                pellets_add_single_rain(left, top, 0x00, 2.0);
                pellets_add_single_rain(left, top, 0x00, 1.0);
                pellets_add_single_rain(left, top, 0x80, 1.0);
                pellets_add_single_rain(left, top, 0x80, 2.0);
                pellets_add_single_rain(left, top, 0x80, 3.0);
                mdrv2_se_play(7);
            }
        }
    }
    if s.boss_phase_frame > 250 {
        s.boss_phase_frame = 0;
        return 3;
    }
    2
}

unsafe fn pattern_vertical_lasers_from_top() -> i16 {
    const LASER_COUNT: i16 = 10;
    const INTERVAL: i16 = 10;
    const DISTANCE_X: pixel_t = PLAYFIELD_W / LASER_COUNT;
    const KEYFRAME_START: i16 = 100;
    const KEYFRAME_END: i16 = KEYFRAME_START + ((LASER_COUNT - 1) * INTERVAL);

    if s.boss_phase_frame < KEYFRAME_START {
        return 3;
    }
    if s.boss_phase_frame == KEYFRAME_START {
        s.pattern_state = select_laser_speed_for_rank(7.5, 8.0, 8.5, 9.0);
        s.random_range_x_half = select_for_rank(
            0,
            PLAYFIELD_W / 64,
            PLAYFIELD_W / 40,
            PLAYFIELD_W / 32,
        );
    }
    if (s.boss_phase_frame % INTERVAL) == 0 {
        let i: i16 = (s.boss_phase_frame - KEYFRAME_START) / INTERVAL;
        let random_offset_x: pixel_t =
            (irand() % ((s.random_range_x_half * 2) + 1)) - s.random_range_x_half;
        let left = PLAYFIELD_LEFT + ((i * DISTANCE_X) + random_offset_x);
        shootout_lasers[i as usize].spawn(
            left,
            PLAYFIELD_TOP,
            left,
            PLAYFIELD_BOTTOM,
            s.pattern_state,
            COL_LASER,
            20,
            8,
        );
        mdrv2_se_play(6);
    }
    if s.boss_phase_frame >= KEYFRAME_END {
        s.boss_phase_frame = 0;
        return 0;
    }
    3
}
// --------

unsafe fn frame_common() {
    s.boss_phase_frame += 1;
    s.invincibility_frame += 1;
}

unsafe fn hit_update_and_render() {
    boss_hit_update_and_render(
        &mut s.invincibility_frame,
        &mut s.invincible,
        &mut s.boss_hp,
        &FLASH_COLORS,
        7000,
        boss_nop,
        kikuri_hittest_orb(),
        (0, 0, 0, 0),
    );
}

/// Barn door transition, followed by the entrance rings. Blocks until done.
unsafe fn entrance() {
    const Y_END: screen_y_t = RES_Y / 2;

    let mut y: screen_y_t = 0;
    s.boss_phase_frame = 0;
    s.invincible = false;

    boss_palette_snap();

    let max = RGB4::max() as svc_comp2;
    for col in [2, 6, 8, 11] {
        z_palette_set_show(col, max, max, max);
    }

    loop {
        s.boss_phase_frame += 1;
        if (s.boss_phase_frame % 3) == 0 {
            if y < Y_END {
                entrance_symmetric_line_1_to_0(y, 0, 0x2222); // (  * )
            }
            if (s.boss_phase_frame * 2) > 8 && y < (Y_END + 8) {
                entrance_symmetric_line_1_to_0(y, 8, 0xAAAA); // (* * )
            }
            if (s.boss_phase_frame * 2) > 16 && y < (Y_END + 16) {
                entrance_symmetric_line_1_to_0(y, 16, 0xEEEE); // (*** )
            }
            if (s.boss_phase_frame * 2) > 24 && y <= (Y_END + 24) {
                entrance_symmetric_line_1_to_0(y, 24, 0xFFFF); // (****)
            }
            y += 1;
            if y > (Y_END + 24) {
                s.invincibility_frame = 0;
                s.boss_phase_frame = 0;
                break;
            }
        }

        // Well, if we're blocking and overwriting VRAM page 0...
        player_put_default();
        orb_put_default();

        frame_delay(1);
    }

    // Entrance rings. ([boss_phase_frame] counts half-frames here.)
    loop {
        s.boss_phase_frame += 1;
        if entrance_rings_update_and_render(
            &mut s.entrance_ring_radius_base,
            s.boss_phase_frame,
            0,
            70,
        ) {
            s.boss_phase = 2;
            s.patterns_done = 0;
            s.boss_phase_frame = 0;
            boss_palette_show();
            s.initial_hp_rendered = false;
            let pal = z_Palettes;
            stage_palette_set(&pal);
            break;
        }

        // Huh? On 29 out of 30 frames?
        if s.boss_phase_frame > 71 && (s.boss_phase_frame % 30) != 0 {
            for comp in 0..3 {
                for col in [2usize, 6, 8, 11] {
                    let c = z_Palettes.colors[col].v(comp);
                    if boss_palette.colors[col].v(comp) < c {
                        z_Palettes.colors[col].set_v(comp, c - 1);
                    }
                }
            }
            let pal = z_Palettes;
            z_palette_set_all_show(&pal);
        }
        if (s.boss_phase_frame % 2) != 0 {
            frame_delay(1);
        }
    }
}

unsafe fn lightball_fade() {
    // Original color: (0xB, 0xB, 0xF)
    //   Target color: (0xF, 0xB, 0xA)
    const FADE_INTERVAL: i16 = 20;
    const FADE_STEPS: i16 = 0xF - 0xA;

    s.boss_phase_frame += 1;

    if (s.boss_phase_frame % FADE_INTERVAL) == (FADE_INTERVAL - 1) {
        z_Palettes.colors[COL_LIGHTBALL].r += 1;
        z_Palettes.colors[COL_LIGHTBALL].b -= 1;
        stage_palette.colors[COL_LIGHTBALL].r += 1;
        stage_palette.colors[COL_LIGHTBALL].b -= 1;
        let pal = stage_palette;
        z_palette_set_all_show(&pal);
    }
    if s.boss_phase_frame >= (FADE_INTERVAL * FADE_STEPS) {
        s.boss_phase = 4;
        s.boss_phase_frame = 0;
        s.u1 = P4_SOUL_ACTIVATION;
        let pal = stage_palette;
        z_palette_set_all_show(&pal);
        boss_palette_snap();
    }
}

/// Runs one frame of the fight. The first call plays the entrance animation.
pub fn kikuri_main() {
    unsafe {
        match s.boss_phase {
            0 => entrance(),
            2 => {
                hud_hp_increment_render(
                    &mut s.initial_hp_rendered,
                    s.boss_hp,
                    s.boss_phase_frame,
                );
                frame_common();
                pattern_symmetric_spiral_from_disc();
                hit_update_and_render();
                if s.boss_phase_frame == 0 {
                    s.patterns_done += 1;
                }
                if !s.invincible && (s.boss_hp <= HP_PHASE_2_END || s.patterns_done >= 6) {
                    s.boss_phase = 3;
                    s.boss_phase_frame = 0;
                    s.invincibility_frame = 0;
                    s.patterns_done = 0;
                }
            }
            3 => lightball_fade(),
            4 => {
                frame_common();
                pattern_spinning_aimed_rings();

                s.u1 = if s.u1 == P4_SOUL_ACTIVATION {
                    phase_4_souls_activate()
                } else {
                    pattern_souls_spreads()
                };

                hit_update_and_render();
                if !s.invincible && s.u1 == P4_DONE {
                    s.boss_phase = 5;
                    // Should be done during phase 6 initialization for clarity.
                    s.u1 = 0;
                    s.boss_phase_frame = 0;
                }
            }
            5 => {
                frame_common();
                pattern_souls_drop_tears_and_move_diagonally();
                pattern_two_crossed_eye_lasers();
                hit_update_and_render();
                if !s.invincible
                    && (s.boss_hp <= HP_PHASE_5_END || s.boss_phase_frame > 1600)
                {
                    s.boss_phase = 6;
                    s.boss_phase_frame = 0;
                    s.invincibility_frame = 0;
                    s.patterns_done = 0;
                }
            }
            6 => {
                frame_common();
                pattern_souls_single_aimed_pellet_and_move_diagonally();

                s.u1 = match s.u1 {
                    0 => pattern_4_spiral_along_disc(),
                    1 => pattern_single_lasers_from_left_eye(),
                    2 => pattern_souls_symmetric_rain_lines(),
                    3 => pattern_vertical_lasers_from_top(),
                    other => other,
                };
                if s.boss_phase_frame == 0 {
                    s.patterns_done += 1;
                }

                // That's a well-hidden timeout condition! Especially since
                // there is no corresponding HP rendering call.
                if s.patterns_done > 29 {
                    s.boss_hp = 1;
                }

                hit_update_and_render();
                if s.boss_hp <= 0 {
                    mdrv2_bgm_fade_out_nonblock();
                    Pellets.unput_and_reset_nonclouds();
                    shootout_lasers_unput_and_reset_broken(4); // 4? Doubly broken...
                    boss_defeat_animate();

                    // ZUN bloat: REIIDEN.EXE restarts after the end of a
                    // scene anyway.
                    scene_init_and_load(6);
                }
            }
            _ => {}
        }
    }
}
