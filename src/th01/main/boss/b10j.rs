//! Port of th01/main/boss/b10j.cpp: Jigoku Stage 10 Boss - Mima

use super::boss::boss_nop;
use super::defeat::boss_defeat_animate;
use super::entity_a::*;
use super::hit::boss_hit_update_and_render;
use super::palette::*;
use crate::libs::master_lib::atan::iatan2;
use crate::libs::master_lib::random::irand;
use crate::pc98::*;
use crate::planar::*;
use crate::th01::formats::grp::grp_palette_load_show;
use crate::th01::formats::ptn::{
    ptn_free, ptn_new, ptn_put_rect_noalpha_8, ptn_snap_rect_from_1_8,
};
use crate::th01::formats::ptn_data::{PTN_H, PTN_W};
use crate::th01::hardware::egcrect::egc_copy_rect_1_to_0_16;
use crate::th01::hardware::frmdelay::frame_delay;
use crate::th01::hardware::graph::{
    graph_accesspage_func, graph_r_line, graph_r_line_unput, grcg_off_func, grcg_setcolor_rmw,
    z_Palettes, z_palette_set_all_show, z_palette_set_show, z_palette_white_in,
};
use crate::th01::hardware::input_mf::player_is_hit;
use crate::th01::main::bullet::laser_s::*;
use crate::th01::main::bullet::missile::*;
use crate::th01::main::bullet::pellet::*;
use crate::th01::main::hud::hp::*;
use crate::th01::main::particle::*;
use crate::th01::main::player::player::*;
use crate::th01::main::playfld::*;
use crate::th01::main::select_r::*;
use crate::th01::main::shape::*;
use crate::th01::main::stage::palette::{stage_palette, stage_palette_set};
use crate::th01::main::stage::stageobj::scene_init_and_load;
use crate::th01::math::dir::{x_direction_t, X_LEFT, X_RIGHT};
use crate::th01::math::polar::{polar_x, polar_y};
use crate::th01::math::subpixel::*;
use crate::th01::math::vector::{vector2, vector2_between};
use crate::th01::snd::mdrv2::{mdrv2_bgm_fade_out_nonblock, mdrv2_se_play};
use crate::th01::sprites::main_ptn::*;
use crate::th01::sprites::pellet::PELLET_W;
use crate::th01::sprites::pillar::{sPILLAR, PILLAR_SEGMENT_H, PILLAR_W};
use crate::th01::v_colors::{V_RED, V_WHITE};

// Coordinates
// -----------

const MIMA_W: pixel_t = 128;
const MIMA_H: pixel_t = 160;

const HITBOX_SHOT_W: pixel_t = MIMA_W - (MIMA_W / 8);
const HITBOX_SHOT_H: pixel_t = (MIMA_H * 2) / 5;

/// Relative to the sprite's top edge
const MIMA_ANIM_TOP: pixel_t = 48;

const BASE_CENTER_X: screen_x_t = PLAYFIELD_CENTER_X;
const BASE_CENTER_Y: screen_y_t = PLAYFIELD_TOP + ((PLAYFIELD_H / 42) * 17);

const BASE_LEFT: screen_x_t = BASE_CENTER_X - (MIMA_W / 2);
const BASE_TOP: screen_y_t = BASE_CENTER_Y - (MIMA_H / 2);

// Not quite matching the image, but close enough.
const SEAL_RADIUS: pixel_t = 80;

/// The radius of the circumscribed square around a circle with [SEAL_RADIUS]
const SEAL_CIRCUMSQUARE_RADIUS: pixel_t = (SEAL_RADIUS as f32 * 1.41) as pixel_t;
// -----------

const COL_SPAWNRAY: vc2 = 1;
const COL_PILLAR: vc2 = V_RED;
const FLASH_COLORS: [vc2; 2] = [3, 9];

// Always denotes the last phase that ends with that amount of HP.
const HP_TOTAL: i16 = 12;
const HP_PHASE_1_END: i16 = 6;
const HP_PHASE_3_END: i16 = 0;

// Entities
// --------

const METEOR_CELS: i16 = 4;
const C_CAST: i16 = 0;
const C_METEOR: i16 = 1;

// [boss_entity_0] is the still sprite, [boss_entity_1] the animated part.

const PTN_SLOT_BG_ENT: main_ptn_slot_t = PTN_SLOT_BOSS_1;
const PTN_SLOT_MISSILE: main_ptn_slot_t = PTN_SLOT_BOSS_2;

// ZUN bloat: Three unused background .PTN IDs
const BG_ENT_OFFSET: i16 = 3;
// --------

// Rotating square
// ---------------

const SQUARE_POINTS: usize = 4;
const SQUARE_INTERVAL: i16 = 8;
const SQUARE_RADIUS_STEP: pixel_t = SQUARE_INTERVAL;

// Each pattern has its own `static` square.
const SQ_STATIC: usize = 0;
const SQ_MISSILES: usize = 1;
const SQ_TWO: usize = 2;
const SQ_HALFCIRCLE: usize = 3;
const SQ_SPRAY: usize = 4;
const SQ_LASERS: usize = 5;
const SQ_COUNT: usize = 6;

#[derive(Clone, Copy)]
struct SquareState {
    angle: u8,
    radius: pixel_t,
}

impl SquareState {
    fn init(&mut self) {
        self.radius = (SEAL_RADIUS as f32 * 0.4) as pixel_t;
        self.angle = 0x00;
    }
}

#[derive(Clone, Copy)]
struct Corners {
    x: [screen_x_t; SQUARE_POINTS],
    y: [screen_y_t; SQUARE_POINTS],
}

impl Corners {
    /// `regular_polygon()`
    fn new(center: (screen_x_t, screen_y_t), radius: pixel_t, angle: u8) -> Corners {
        let mut ret = Corners { x: [0; SQUARE_POINTS], y: [0; SQUARE_POINTS] };
        let mut angle = angle;
        for i in 0..SQUARE_POINTS {
            ret.x[i] = polar_x(center.0, radius, angle as i32);
            ret.y[i] = polar_y(center.1, radius, angle as i32);
            angle = angle.wrapping_add((0x100 / SQUARE_POINTS) as u8);
        }
        ret
    }

    fn put(&self) {
        graph_r_lineloop_put(&self.x, &self.y, V_WHITE);
    }

    fn unput(&self) {
        graph_r_lineloop_unput(&self.x, &self.y);
    }
}
// ---------------

// State
// -----

const PILLAR_COUNT: usize = 8;

/// Everything the original keeps in global or `static` variables.
#[derive(Clone, Copy)]
struct State {
    boss_phase: i8,
    boss_phase_frame: i16,
    boss_hp: i16,
    invincibility_frame: i16,
    invincible: bool,
    pattern_cur: i16,
    initial_hp_rendered: bool,
    /// Whether meteor_put() has any effect.
    meteor_active: bool,
    /// Amount of frames between the steps of the spread-in transition
    spreadin_interval: i16,
    /// Sprite pixels to spread in per frame, in one half of Mima's sprite
    spreadin_speed: i16,
    /// `speed`, `speed_multiplied_by_8` or `unused`
    pattern_state: i16,
    speed_decimal: decimal_subpixel_t,
    squares: [SquareState; SQ_COUNT],
    target_left: screen_x_t,
    hop: u8,
    direction: x_direction_t,
    pillar_time: [i16; PILLAR_COUNT],
    pillar_center_x: [screen_x_t; PILLAR_COUNT],
    pillar_bottom: [screen_y_t; PILLAR_COUNT],
    missile_angle: u8,
    pellet_angle: u8,
    laser_corners: Corners,
}

const STATE_INIT: State = State {
    boss_phase: 0,
    boss_phase_frame: 0,
    boss_hp: 0,
    invincibility_frame: 0,
    invincible: false,
    pattern_cur: 0,
    initial_hp_rendered: false,
    meteor_active: true,
    spreadin_interval: 4,
    spreadin_speed: 8,
    pattern_state: 0,
    speed_decimal: 0,
    squares: [SquareState { angle: 0, radius: 0 }; SQ_COUNT],
    target_left: 0,
    hop: 0,
    direction: X_RIGHT,
    pillar_time: [0; PILLAR_COUNT],
    pillar_center_x: [0; PILLAR_COUNT],
    pillar_bottom: [0; PILLAR_COUNT],
    missile_angle: 0,
    pellet_angle: 0,
    laser_corners: Corners { x: [0; SQUARE_POINTS], y: [0; SQUARE_POINTS] },
};

static mut s: State = STATE_INIT;
// -----

pub fn mima_phase() -> i8 {
    unsafe { s.boss_phase }
}

pub fn mima_hp() -> i16 {
    unsafe { s.boss_hp }
}

pub fn mima_pattern() -> i16 {
    unsafe { s.pattern_cur }
}

unsafe fn mima_center() -> (screen_x_t, screen_y_t) {
    (
        boss_entity_0.cur_left + (MIMA_W / 2),
        boss_entity_0.cur_top + (MIMA_H / 2),
    )
}

pub fn mima_load() {
    unsafe {
        // The original gets all of this from being a freshly started process.
        s = STATE_INIT;
        boss_entity_0 = CBossEntity::new();
        boss_entity_1 = CBossEntity::new();

        boss_entity_0.load("boss3_1.bos", 0);
        boss_entity_1.load("boss3_2.bos", 1);
        grp_palette_load_show("boss3.grp");
        boss_post_defeat_palette = z_Palettes;
    }
    mima_setup();
    ptn_new(
        PTN_SLOT_BG_ENT,
        ((MIMA_W / PTN_W) * (MIMA_H / PTN_H)) + BG_ENT_OFFSET + 1,
    );
    unsafe {
        Missiles.load(PTN_SLOT_MISSILE);
        Missiles.reset();
    }
}

pub fn mima_setup() {
    unsafe {
        boss_palette_snap();
        boss_entity_0.set_image(0);
        boss_entity_1.set_image(C_METEOR);

        // Since we always come here with VRAM fully set to color #0, this is
        // always a flash from white back to color #0 in boss3.grp.
        z_palette_white_in();

        boss_entity_0.pos_set(PLAYFIELD_CENTER_X - (MIMA_W / 2), PLAYFIELD_TOP, 48);
        boss_entity_0.hitbox_orb_set(
            (MIMA_W / 8) * 1,
            (MIMA_H / 10) * 1,
            (MIMA_W / 8) * 7,
            (MIMA_H / 10) * 9,
        );
        boss_entity_0.hitbox_orb_inactive = false;
        s.boss_phase_frame = 0;
        s.boss_phase = 0;
        s.boss_hp = HP_TOTAL;
        hud_hp_first_white = HP_PHASE_1_END as u16;
        hud_hp_first_redwhite = 2; // fully arbitrary
    }
    particles_unput_update_render(PO_INITIALIZE, V_WHITE);
}

pub fn mima_free() {
    bos_entity_free(0);
    bos_entity_free(1);
    ptn_free(PTN_SLOT_BG_ENT);
    ptn_free(PTN_SLOT_MISSILE);
}

// Sprite helpers
// --------------

unsafe fn ent_anim_sync_with_still() {
    boss_entity_1.cur_left = boss_entity_0.cur_left;
    boss_entity_1.cur_top = boss_entity_0.cur_top + MIMA_ANIM_TOP;
}

unsafe fn ent_anim_sync_with_still_and_put_both(cel: i16) {
    ent_anim_sync_with_still();
    boss_entity_1.set_image(cel);
    let (left, top) = (boss_entity_1.cur_left, boss_entity_1.cur_top);
    graph_accesspage_func(1);
    boss_entity_1.put_8_at(left, top, cel);
    graph_accesspage_func(0);
    boss_entity_1.put_8_at(left, top, cel);
}

unsafe fn meteor_put() {
    if s.meteor_active && (s.boss_phase_frame % 8) == 0 {
        ent_anim_sync_with_still();
        let cel = C_METEOR + ((s.boss_phase_frame / 8) % METEOR_CELS);
        boss_entity_1.set_image(cel);
        let (left, top) = (boss_entity_1.cur_left, boss_entity_1.cur_top);
        boss_entity_1.unput_and_put_8(left, top, cel);
    }
}

unsafe fn mima_put_cast_both() {
    // ZUN bug: Does not unblit the meteor if `true`, and C_CAST does not
    // completely overlap any C_METEOR cel.
    s.meteor_active = false;

    ent_anim_sync_with_still_and_put_both(C_CAST);
}

unsafe fn meteor_activate() {
    if !s.meteor_active {
        s.meteor_active = true;
        ent_anim_sync_with_still_and_put_both(C_METEOR);
    }
}

unsafe fn mima_put_still_both() {
    graph_accesspage_func(1);
    boss_entity_0.put_8();
    graph_accesspage_func(0);
    boss_entity_0.put_8();
}

unsafe fn mima_bg_snap() {
    let mut image = BG_ENT_OFFSET;
    ptn_snap_rect_from_1_8(
        boss_entity_0.cur_left,
        boss_entity_0.cur_top,
        MIMA_W,
        MIMA_H,
        PTN_SLOT_BG_ENT,
        &mut image,
    );
}

/// (The original also has a branch for unblitting just the animated part,
/// which is never executed.)
unsafe fn mima_unput() {
    let mut image = BG_ENT_OFFSET;
    ptn_put_rect_noalpha_8(
        boss_entity_0.cur_left,
        boss_entity_0.cur_top,
        MIMA_W,
        MIMA_H,
        PTN_SLOT_BG_ENT,
        &mut image,
    );
}

unsafe fn mima_unput_both() {
    graph_accesspage_func(1);
    mima_unput();
    graph_accesspage_func(0);
    mima_unput();
}

const KEYFRAME_SPREADIN_START: i16 = 10;

/// Renders a frame of the spread-in animation that ultimately ends in a full
/// Mima at the given position. Sets [boss_phase_frame] to 0 to indicate that
/// the animation completed.
unsafe fn phase_spreadin(final_left: screen_x_t, final_top: screen_y_t) {
    if s.boss_phase_frame < KEYFRAME_SPREADIN_START {
        return;
    } else if s.boss_phase_frame == KEYFRAME_SPREADIN_START {
        boss_entity_0.cur_left = final_left;
        boss_entity_0.cur_top = final_top;
        mima_bg_snap();
        return;
    } else if (s.boss_phase_frame % s.spreadin_interval) != 0 {
        return;
    }

    let bottom_cur: pixel_t = (s.spreadin_speed / s.spreadin_interval)
        * (s.boss_phase_frame - KEYFRAME_SPREADIN_START);
    let line_on_top: pixel_t = (MIMA_H / 2) - bottom_cur;
    if line_on_top < 0 {
        s.boss_phase_frame = 0;
        mima_put_still_both();
        return;
    }
    for row in 0..bottom_cur {
        let image = boss_entity_0.image();
        boss_entity_0.unput_and_put_1line(
            final_left,
            final_top + line_on_top + row,
            image,
            row,
        );
        boss_entity_0.unput_and_put_1line(
            final_left,
            (final_top + MIMA_H) - line_on_top - row,
            image,
            (MIMA_H - 1) - row,
        );
    }
}

/// Only called while Mima isn't visible anyway.
unsafe fn mima_vertical_sprite_transition_broken() {
    if s.boss_phase_frame < 10 || (s.boss_phase_frame % 4) != 0 {
        return;
    }
    let half_h: pixel_t = (s.boss_phase_frame - 10) * 2;
    if half_h >= (MIMA_H / 2) {
        s.boss_phase_frame = 0;
        return;
    }
    // And besides, *VRAM width*?! This is completely broken.
    egc_copy_rect_1_to_0_16(
        boss_entity_0.cur_left,
        boss_entity_0.cur_top + half_h,
        boss_entity_0.vram_w,
        8,
    );
    egc_copy_rect_1_to_0_16(
        boss_entity_0.cur_left,
        boss_entity_0.cur_top + (MIMA_H - 8) - half_h,
        boss_entity_0.vram_w,
        8,
    );
}
// --------------

// Phase 1 patterns
// ----------------

unsafe fn fire_static_from_corner(
    center: (screen_x_t, screen_y_t),
    corner_x: screen_x_t,
    corner_y: screen_y_t,
    speed: subpixel_t,
) {
    let angle = iatan2(corner_y - center.1, corner_x - center.0) as u8;
    Pellets.add_single(corner_x, corner_y, angle, speed, PM_REGULAR, 0, 0, 0);
}

unsafe fn pattern_aimed_then_static_pellets_from_square_corners() {
    if s.boss_phase_frame < 100 {
        return;
    }
    if s.boss_phase_frame == 100 {
        s.squares[SQ_STATIC].init();
        s.pattern_state = select_subpixel_for_rank(4.0, 4.5, 5.0, 5.5);
        mdrv2_se_play(8);
    }
    if (s.boss_phase_frame % SQUARE_INTERVAL) == 0 {
        let center = mima_center();
        let mut sq = s.squares[SQ_STATIC];
        let corners = Corners::new(center, sq.radius, sq.angle);
        corners.unput();
        sq.angle = if s.boss_phase_frame < 260 {
            sq.angle.wrapping_add(0x0C)
        } else {
            sq.angle.wrapping_sub(0x0C)
        };
        if sq.radius < SEAL_CIRCUMSQUARE_RADIUS {
            sq.radius += SQUARE_RADIUS_STEP;
        } else if s.boss_phase_frame > 280 {
            // Recurring quirk with all of these patterns: They spawn their
            // bullets at the *previous* corner positions.
            for i in 0..SQUARE_POINTS {
                fire_static_from_corner(center, corners.x[i], corners.y[i], s.pattern_state);
                mdrv2_se_play(7);
            }
        } else {
            for i in 0..SQUARE_POINTS {
                let angle = iatan2(
                    player_center_y() - corners.y[i],
                    player_center_x() - (PELLET_W / 2) - corners.x[i],
                ) as u8;
                Pellets.add_single(
                    corners.x[i],
                    corners.y[i],
                    angle,
                    s.pattern_state / 2,
                    PM_REGULAR,
                    0,
                    0,
                    0,
                );
                mdrv2_se_play(7);
            }
        }
        s.squares[SQ_STATIC] = sq;
        Corners::new(center, sq.radius, sq.angle).put();
    }
    if s.boss_phase_frame > 360 {
        let sq = s.squares[SQ_STATIC];
        Corners::new(mima_center(), sq.radius, sq.angle).unput();
        s.boss_phase_frame = 0;
    }
}

unsafe fn pattern_aimed_missiles_from_square_corners() {
    if s.boss_phase_frame < 100 {
        return;
    }
    if s.boss_phase_frame == 100 {
        s.squares[SQ_MISSILES].init();
        s.pattern_state = select_subpixel_for_rank(6.0, 6.5, 7.0, 7.375);
        mdrv2_se_play(8);
    }
    if (s.boss_phase_frame % SQUARE_INTERVAL) == 0 {
        let center = mima_center();
        let mut sq = s.squares[SQ_MISSILES];
        let corners = Corners::new(center, sq.radius, sq.angle);
        corners.unput();
        sq.angle = sq.angle.wrapping_sub(0x0C);
        if sq.radius < SEAL_RADIUS {
            sq.radius += SQUARE_RADIUS_STEP;
        } else if s.boss_phase_frame == 224 {
            s.target_left = player_left;
        } else if s.boss_phase_frame > 240 {
            // Same corner coordinate quirk as seen in the first pattern.
            let mut velocity_x: subpixel_t = 0;
            let mut velocity_y: subpixel_t = 0;
            vector2_between(
                center.0,
                center.1,
                s.target_left + (PLAYER_W / 2) - (MISSILE_W / 2),
                player_center_y(),
                &mut velocity_x,
                &mut velocity_y,
                s.pattern_state,
            );
            for i in 0..SQUARE_POINTS {
                Missiles.add(
                    corners.x[i],
                    corners.y[i],
                    TO_PIXEL(velocity_x),
                    TO_PIXEL(velocity_y),
                );
            }
            mdrv2_se_play(6);
        }
        s.squares[SQ_MISSILES] = sq;
        Corners::new(center, sq.radius, sq.angle).put();
    }
    if s.boss_phase_frame > 320 {
        let sq = s.squares[SQ_MISSILES];
        Corners::new(mima_center(), sq.radius, sq.angle).unput();
        s.boss_phase_frame = 0;
    }
}

unsafe fn pattern_static_pellets_from_corners_of_two_squares() {
    if s.boss_phase_frame == 50 {
        mima_put_cast_both();
    }
    if s.boss_phase_frame < 100 {
        return;
    }
    if s.boss_phase_frame == 100 {
        s.squares[SQ_TWO].init();
        s.pattern_state = select_subpixel_for_rank(4.0, 4.5, 5.0, 5.5);
        mdrv2_se_play(8);
    }
    if (s.boss_phase_frame % SQUARE_INTERVAL) == 0 {
        let center = mima_center();
        let mut sq = s.squares[SQ_TWO];
        let ccw = Corners::new(center, sq.radius, sq.angle);
        let cw = Corners::new(center, sq.radius, 0u8.wrapping_sub(sq.angle));
        ccw.unput();
        cw.unput();

        sq.angle = sq.angle.wrapping_sub(0x06);
        Pellets.spawn_with_cloud = true;

        if sq.radius < SEAL_CIRCUMSQUARE_RADIUS {
            sq.radius += SQUARE_RADIUS_STEP;
        } else {
            // Same corner coordinate quirk as seen in the first pattern.
            for i in 0..SQUARE_POINTS {
                fire_static_from_corner(center, ccw.x[i], ccw.y[i], s.pattern_state);
                fire_static_from_corner(center, cw.x[i], cw.y[i], s.pattern_state);
                mdrv2_se_play(7);
            }
        }
        s.squares[SQ_TWO] = sq;
        Corners::new(center, sq.radius, sq.angle).put();
        Corners::new(center, sq.radius, 0u8.wrapping_sub(sq.angle)).put();
        Pellets.spawn_with_cloud = false;
    }
    if s.boss_phase_frame > 320 {
        let center = mima_center();
        let sq = s.squares[SQ_TWO];
        Corners::new(center, sq.radius, sq.angle).unput();
        Corners::new(center, sq.radius, 0u8.wrapping_sub(sq.angle)).unput();
        s.boss_phase_frame = 0;
        meteor_activate();
    }
}

const HOP_NONE: u8 = 0xFF;

unsafe fn pattern_hop_and_fire_chase_pellets(do_not_initialize: bool) {
    const HOP_DISTANCE: pixel_t = PLAYFIELD_W / 5;
    const SPREADIN_INTERVAL: i16 = 4;
    const SPREADIN_FRAMES: i16 = 20;

    const KEYFRAME_HOP: i16 = 1;
    const KEYFRAME_TELEPORT: i16 = 4;
    const KEYFRAME_HITBOX_ACTIVE: i16 = 12;

    if !do_not_initialize {
        s.hop = HOP_NONE;
        s.spreadin_interval = SPREADIN_INTERVAL;
        s.direction = irand() % 2;
        s.spreadin_speed = (MIMA_H / 2) / (SPREADIN_FRAMES / SPREADIN_INTERVAL);
        return;
    }

    if s.hop == HOP_NONE {
        mima_unput_both();
        s.meteor_active = false;
        s.hop = 0;
        s.boss_phase_frame = KEYFRAME_HOP;
    }
    if s.hop == 0 {
        boss_entity_0.hitbox_orb_inactive = true;
        mima_vertical_sprite_transition_broken();
    } else {
        if s.boss_phase_frame == KEYFRAME_TELEPORT {
            let hop = s.hop as pixel_t;
            boss_entity_0.cur_left = if s.direction == X_RIGHT {
                PLAYFIELD_LEFT + ((hop - 1) * HOP_DISTANCE)
            } else {
                PLAYFIELD_RIGHT - (hop * HOP_DISTANCE)
            };
            boss_entity_0.cur_top = BASE_TOP - (PLAYFIELD_H / 14); // Yup, not centered!
            mima_bg_snap();
        }
        boss_entity_0.hitbox_orb_inactive = s.boss_phase_frame < KEYFRAME_HITBOX_ACTIVE;
        let (left, top) = (boss_entity_0.cur_left, boss_entity_0.cur_top);
        phase_spreadin(left, top);
    }

    // Spread-in animation done?
    if s.boss_phase_frame != 0 {
        return;
    }

    if s.hop != 0 {
        if s.hop != 4 {
            mima_unput_both();
        }

        s.pattern_state = select_subpixel_for_rank(1.875, 2.1875, 2.5, 2.8125);
        let pellet_count: i16 = select_for_rank(5, 8, 10, 12);

        let mut angle: u8 = 0x00;
        for _ in 0..pellet_count {
            let (center_x, center_y) = mima_center();
            Pellets.add_single(
                center_x,
                center_y,
                angle,
                s.pattern_state,
                PM_CHASE,
                s.pattern_state,
                0,
                0,
            );
            angle = angle.wrapping_add((0x100 / pellet_count) as u8);
        }
    }
    if s.hop >= 4 {
        mima_put_still_both();

        let pal = stage_palette;
        z_palette_set_all_show(&pal);

        // Prepare a potential next run of this pattern
        s.hop = HOP_NONE;
        s.direction = X_LEFT - s.direction;

        s.meteor_active = true;
        s.boss_phase_frame = 0;
    } else {
        // Subtract #444 from every palette color for every new hop.
        for col in 0..COLOR_COUNT {
            let c = z_Palettes[col];
            z_palette_set_show(
                col as vc2,
                c.r as svc_comp2 - 0x4,
                c.g as svc_comp2 - 0x4,
                c.b as svc_comp2 - 0x4,
            );
        }
        s.hop += 1;
        s.boss_phase_frame = KEYFRAME_HOP;
    }
}
// ----------------

// Phase 3 patterns
// ----------------

fn pillar_sprite_row(y: pixel_t) -> usize {
    ((PILLAR_SEGMENT_H - 1) - (y % PILLAR_SEGMENT_H)) as usize
}

// ZUN bug: Called with non-byte-aligned X positions, creating a discrepancy
// between the on-screen sprite and the hitbox.
fn pillar_put_8(left: screen_x_t, bottom: vram_y_t, h: pixel_t) {
    let mut vo: vram_offset_t = vram_offset_shift(left, bottom);

    grcg_setcolor_rmw(COL_PILLAR);

    // Segments
    let mut y: pixel_t = 0;
    while y < (h - PILLAR_SEGMENT_H) {
        grcg_put(vo, sPILLAR[0][pillar_sprite_row(y)]);
        y += 1;
        vo = vo.wrapping_sub(ROW_SIZE as i16);
    }

    // Top part
    y = 0;
    while y < PILLAR_SEGMENT_H {
        grcg_put(vo, sPILLAR[1][pillar_sprite_row(y)]);
        y += 1;
        vo = vo.wrapping_sub(ROW_SIZE as i16);
    }
    grcg_off_func();
}

unsafe fn pattern_pillars_and_aimed_spreads() {
    const DELAY_PER_CIRCLE: i16 = 20;
    const CIRCLE_ANGLE_STEP: u8 = 0x04;

    const PILLAR_FRAMES: i16 = 16;
    const PILLAR_SEGMENTS_PER_FRAME: i16 = 2; // (Only rendered every 8 though.)
    const PILLAR_SEGMENTS_INITIAL: i16 = 4;

    const PILLAR_SEGMENTS_TOTAL: i16 = PILLAR_SEGMENTS_INITIAL - PILLAR_COUNT as i16
        + (PILLAR_FRAMES * PILLAR_SEGMENTS_PER_FRAME);
    const PILLAR_UNBLIT_H: pixel_t = PILLAR_SEGMENTS_TOTAL * PILLAR_SEGMENT_H;

    const KEYFRAME_PREPARE: i16 = 50;
    const KEYFRAME_CIRCLES: i16 = 100;
    const KEYFRAME_CIRCLE_LAST: i16 =
        KEYFRAME_CIRCLES + ((PILLAR_COUNT as i16 - 1) * DELAY_PER_CIRCLE);

    const TIME_CIRCLES: i16 = 128; // doubles as the circle radius until...
    const TIME_PILLARS: i16 = 32;
    const TIME_PILLARS_DONE: i16 = TIME_PILLARS - PILLAR_FRAMES;

    let is_circle_frame_for = |frame: i16, i: usize| {
        (frame % PILLAR_COUNT as i16) == i as i16
            && frame > (KEYFRAME_CIRCLES + (i as i16 * DELAY_PER_CIRCLE))
    };

    if s.boss_phase_frame == KEYFRAME_PREPARE {
        mima_put_cast_both();
    }
    if s.boss_phase_frame < KEYFRAME_CIRCLES {
        return;
    }
    if s.boss_phase_frame == KEYFRAME_CIRCLES {
        for i in 0..PILLAR_COUNT {
            s.pillar_time[i] = TIME_CIRCLES;
            s.pillar_bottom[i] = PLAYFIELD_BOTTOM;
        }

        s.pillar_center_x[0] = playfield_rand_x(0.025, 0.100);

        // Keeps the rightmost pillar inside VRAM.
        s.pillar_center_x[1] = (PLAYFIELD_RIGHT - PILLAR_W) - playfield_rand_x(0.0, 0.075)
            + (PILLAR_W / 2);

        s.pillar_center_x[2] = playfield_rand_x(0.100, 0.450);
        s.pillar_center_x[3] = playfield_rand_x(0.525, 0.875);
        s.pillar_center_x[4] = playfield_rand_x(0.200, 0.450);
        s.pillar_center_x[5] = playfield_rand_x(0.525, 0.775);
        s.pillar_center_x[6] = playfield_rand_x(0.100, 0.450);
        s.pillar_center_x[7] = playfield_rand_x(0.525, 0.875);

        s.pattern_state = select_for_rank(40, 45, 50, 55); // unused
        mdrv2_se_play(8);
    }

    // Unblit and update
    for i in 0..PILLAR_COUNT {
        if is_circle_frame_for(s.boss_phase_frame, i) && s.pillar_time[i] > TIME_PILLARS {
            shape_circle_sloppy_unput(
                s.pillar_center_x[i],
                s.pillar_bottom[i],
                s.pillar_time[i],
                CIRCLE_ANGLE_STEP,
            );
            s.pillar_time[i] -= PILLAR_COUNT as i16;
        }
    }

    if (s.boss_phase_frame <= KEYFRAME_CIRCLE_LAST)
        && ((s.boss_phase_frame - KEYFRAME_CIRCLES) % DELAY_PER_CIRCLE) == 0
    {
        mdrv2_se_play(12);
    }
    if s.boss_phase_frame == KEYFRAME_CIRCLE_LAST {
        meteor_activate();
    }

    // Render and detect collisions
    for i in 0..PILLAR_COUNT {
        if !is_circle_frame_for(s.boss_phase_frame, i) {
            continue;
        }
        let center_x = s.pillar_center_x[i];
        let bottom = s.pillar_bottom[i];
        if s.pillar_time[i] > TIME_PILLARS {
            shape_circle_put(center_x, bottom, s.pillar_time[i], V_WHITE, CIRCLE_ANGLE_STEP);
            graph_r_line(BASE_CENTER_X, BASE_CENTER_Y, center_x, bottom, COL_SPAWNRAY);
        } else if s.pillar_time[i] > TIME_PILLARS_DONE {
            if s.pillar_time[i] == TIME_PILLARS {
                mdrv2_se_play(7);
                graph_r_line_unput(BASE_CENTER_X, BASE_CENTER_Y, center_x, bottom);
            }
            let h: pixel_t = PILLAR_SEGMENT_H
                * PILLAR_SEGMENTS_PER_FRAME
                * ((TIME_PILLARS + (PILLAR_SEGMENTS_INITIAL / 2)) - s.pillar_time[i]);
            pillar_put_8(center_x - (PILLAR_W / 2), bottom, h);

            // Reimu's center point has to be at least 24 pixels away from the
            // pillar's center.
            if !player_invincible
                && player_left > (center_x - PLAYER_W - (PILLAR_W / 4))
                && player_left < (center_x + (PILLAR_W / 4))
            {
                player_is_hit = true;
            }
            s.pillar_time[i] -= PILLAR_COUNT as i16;
        } else if s.pillar_time[i] != PIXEL_NONE {
            let (mima_x, mima_y) = mima_center();
            Pellets.add_group(mima_x, mima_y, PG_3_SPREAD_WIDE_AIMED, to_sp(2.25));
            egc_copy_rect_1_to_0_16(
                center_x - (PILLAR_W / 2),
                PLAYFIELD_BOTTOM - PILLAR_UNBLIT_H,
                PILLAR_W,
                PILLAR_UNBLIT_H,
            );
            s.pillar_time[i] = PIXEL_NONE;
        }
    }
    if s.pillar_time == [PIXEL_NONE; PILLAR_COUNT] {
        s.boss_phase_frame = 0;
    }
}

unsafe fn pattern_halfcircle_missiles_downwards_from_corners() {
    if s.boss_phase_frame < 100 {
        return;
    }
    if s.boss_phase_frame == 100 {
        s.squares[SQ_HALFCIRCLE].init();
        s.missile_angle = 0x00;

        // The actual speeds are (4, 4, 5, 5).
        s.speed_decimal = select_for_rank(to_dsp(4.0), to_dsp(4.5), to_dsp(5.0), to_dsp(5.5));
        mdrv2_se_play(8);
    }
    if (s.boss_phase_frame % SQUARE_INTERVAL) == 0 {
        let center = mima_center();
        let mut sq = s.squares[SQ_HALFCIRCLE];
        let corners = Corners::new(center, sq.radius, sq.angle);
        corners.unput();
        sq.angle = sq.angle.wrapping_sub(0x0C);
        if sq.radius < SEAL_RADIUS {
            sq.radius += SQUARE_RADIUS_STEP;
        } else if s.boss_phase_frame > 180 && (s.boss_phase_frame % 16) == 8 {
            // Same corner coordinate quirk as seen in the first pattern.
            let mut velocity_x: pixel_t = 0;
            let mut velocity_y: pixel_t = 0;
            vector2(
                &mut velocity_x,
                &mut velocity_y,
                DecimalSubpixel { v: s.speed_decimal }.to_pixel(),
                s.missile_angle,
            );
            for i in 0..SQUARE_POINTS {
                Missiles.add(corners.x[i], corners.y[i], velocity_x, velocity_y);
            }
            mdrv2_se_play(6);
            s.missile_angle = s.missile_angle.wrapping_add(0x0D);
        }
        s.squares[SQ_HALFCIRCLE] = sq;
        Corners::new(center, sq.radius, sq.angle).put();
    }
    if s.boss_phase_frame > 340 {
        let sq = s.squares[SQ_HALFCIRCLE];
        Corners::new(mima_center(), sq.radius, sq.angle).unput();
        s.boss_phase_frame = 0;
    }
}

unsafe fn pattern_slow_pellet_spray_from_corners() {
    const KEYFRAME_SQUARE: i16 = 100;
    const KEYFRAME_FIRE_LEFT_TO_RIGHT: i16 = 180;
    const KEYFRAME_FIRE_RIGHT_TO_LEFT: i16 = 270;
    const KEYFRAME_DONE: i16 = 370;

    if s.boss_phase_frame < KEYFRAME_SQUARE {
        return;
    }
    if s.boss_phase_frame == KEYFRAME_SQUARE {
        s.squares[SQ_SPRAY].init();
        s.pellet_angle = 0x80;
        s.pattern_state = select_subpixel_for_rank(2.0, 2.5, 3.0, 3.5);
        mdrv2_se_play(8);
    }
    if (s.boss_phase_frame % SQUARE_INTERVAL) == 0 {
        let center = mima_center();
        let mut sq = s.squares[SQ_SPRAY];
        let corners = Corners::new(center, sq.radius, sq.angle);
        corners.unput();
        sq.angle = if s.boss_phase_frame > KEYFRAME_FIRE_RIGHT_TO_LEFT {
            sq.angle.wrapping_add(0x0C)
        } else {
            sq.angle.wrapping_sub(0x0C)
        };
        if sq.radius < SEAL_RADIUS {
            sq.radius += SQUARE_RADIUS_STEP;
        } else if s.boss_phase_frame > KEYFRAME_FIRE_LEFT_TO_RIGHT {
            // Same corner coordinate quirk as seen in the first pattern.
            s.pellet_angle = if s.boss_phase_frame > KEYFRAME_FIRE_RIGHT_TO_LEFT {
                s.pellet_angle.wrapping_add(0x0C)
            } else {
                s.pellet_angle.wrapping_sub(0x0C) // slightly overshooting the half circle
            };
            for i in 0..SQUARE_POINTS {
                Pellets.add_single(
                    corners.x[i],
                    corners.y[i],
                    s.pellet_angle,
                    s.pattern_state,
                    PM_REGULAR,
                    0,
                    0,
                    0,
                );
            }
            mdrv2_se_play(6);
        }
        s.squares[SQ_SPRAY] = sq;
        Corners::new(center, sq.radius, sq.angle).put();
    }
    if s.boss_phase_frame > KEYFRAME_DONE {
        let sq = s.squares[SQ_SPRAY];
        Corners::new(mima_center(), sq.radius, sq.angle).unput();
        s.boss_phase_frame = 0;
    }
}

unsafe fn pattern_aimed_lasers_from_corners() {
    const LASER_W: pixel_t = 4;

    if s.boss_phase_frame == 50 {
        mima_put_cast_both();
    }
    if s.boss_phase_frame < 100 {
        return;
    }
    if s.boss_phase_frame == 100 {
        s.squares[SQ_LASERS].init();
        s.pattern_state = select_laser_speed_for_rank(6.25, 6.75, 7.25, 7.75);
        mdrv2_se_play(8);
    }
    if (s.boss_phase_frame % SQUARE_INTERVAL) == 0 {
        let center = mima_center();
        let mut sq = s.squares[SQ_LASERS];
        Corners::new(center, sq.radius, sq.angle).unput();
        sq.angle = sq.angle.wrapping_add(0x03);
        if sq.radius < SEAL_RADIUS {
            sq.radius += SQUARE_RADIUS_STEP;
        }
        s.squares[SQ_LASERS] = sq;

        // Remembering the coordinates for future frames is exactly what fixes
        // the corner coordinate quirk in this pattern.
        s.laser_corners = Corners::new(center, sq.radius, sq.angle);
        s.laser_corners.put();
    }
    if s.boss_phase_frame > 180 && s.boss_phase_frame < 300 {
        let i = (s.boss_phase_frame % SQUARE_POINTS as i16) as usize;
        let corners = s.laser_corners;
        shootout_lasers[i].spawn(
            corners.x[i],
            corners.y[i],
            player_center_x() - (LASER_W / 2),
            player_bottom(),
            s.pattern_state,
            V_WHITE,
            20,
            LASER_W,
        );
    }
    if s.boss_phase_frame > 300 {
        let sq = s.squares[SQ_LASERS];
        s.laser_corners = Corners::new(mima_center(), sq.radius, sq.angle);
        s.laser_corners.unput();
        s.boss_phase_frame = 0;
    }
}
// ----------------

// Phases
// ------

unsafe fn frame_common() {
    s.boss_phase_frame += 1;
    s.invincibility_frame += 1;
}

unsafe fn pattern_next(total: i16) {
    s.pattern_cur = if s.pattern_cur == (total - 1) { 0 } else { s.pattern_cur + 1 };
}

unsafe fn phase_next(phase_new: i8) {
    s.boss_phase = phase_new;
    s.boss_phase_frame = 0;
    s.invincibility_frame = 0;
    s.pattern_cur = 0;
}

unsafe fn hit_update_and_render() {
    let shot_hitbox = (
        (boss_entity_0.cur_left + MIMA_W) - HITBOX_SHOT_W,
        boss_entity_0.cur_top + (MIMA_H / 2) - (HITBOX_SHOT_H / 2),
        HITBOX_SHOT_W,
        HITBOX_SHOT_H,
    );
    let colliding = boss_entity_0.hittest_orb();
    boss_hit_update_and_render(
        &mut s.invincibility_frame,
        &mut s.invincible,
        &mut s.boss_hp,
        &FLASH_COLORS,
        5000,
        boss_nop,
        colliding,
        shot_hitbox,
    );
}

/// Entrance animation. Blocks until done.
unsafe fn entrance() {
    graph_accesspage_func(0);
    s.boss_phase_frame = 0;
    boss_entity_0.hitbox_orb_inactive = false;
    s.spreadin_interval = 1;
    s.spreadin_speed = 2;
    s.meteor_active = true; // (redundant)
    loop {
        s.boss_phase_frame += 1;
        phase_spreadin(BASE_LEFT, BASE_TOP);
        if s.boss_phase_frame == 0 {
            break;
        }
        frame_delay(2);
    }
    s.boss_phase = 1;
    s.pattern_cur = 0;
    s.initial_hp_rendered = false;
    let pal = z_Palettes;
    stage_palette_set(&pal);
    boss_palette_snap();

    // Doing some static initialization that wouldn't have been necessary if
    // this function was coded properly...
    pattern_hop_and_fire_chase_pellets(false);
}

/// Runs one frame of the fight. The first call plays the entrance animation.
pub fn mima_main() {
    unsafe {
        Missiles.unput_update_render();
        particles_unput_update_render(PO_TOP_RIGHT, V_WHITE);

        match s.boss_phase {
            0 => entrance(),
            1 => {
                // ZUN bug: See the original for how debug mode damage can
                // corrupt the heap here.
                hud_hp_increment_render(
                    &mut s.initial_hp_rendered,
                    s.boss_hp,
                    s.boss_phase_frame,
                );

                frame_common();
                meteor_put();
                match s.pattern_cur {
                    0 => pattern_aimed_then_static_pellets_from_square_corners(),
                    1 => pattern_aimed_missiles_from_square_corners(),
                    2 => pattern_static_pellets_from_corners_of_two_squares(),
                    3 => pattern_hop_and_fire_chase_pellets(true),
                    _ => {}
                }

                // Delay the end of the phase until the current pattern is done
                // to make sure that everything is cleaned up.
                if s.boss_phase_frame == 0 {
                    pattern_next(4);
                    if s.boss_hp <= HP_PHASE_1_END {
                        s.pattern_cur = 99;
                    }
                }

                hit_update_and_render();
                if s.pattern_cur == 99 && !s.invincible {
                    mima_unput_both();
                    s.spreadin_interval = 4;
                    s.spreadin_speed = 8;

                    // ZUN bloat: Already done by phase_spreadin() in phase 2.
                    boss_entity_0.cur_left = BASE_LEFT;
                    boss_entity_0.cur_top = BASE_TOP;
                    mima_bg_snap();

                    phase_next(2);
                }
            }
            2 => {
                frame_common();
                phase_spreadin(BASE_LEFT, BASE_TOP);
                if s.boss_phase_frame == 0 {
                    phase_next(3);
                }
            }
            3 => {
                frame_common();
                meteor_put();
                match s.pattern_cur {
                    0 => pattern_pillars_and_aimed_spreads(),
                    1 => pattern_halfcircle_missiles_downwards_from_corners(),
                    2 => pattern_slow_pellet_spray_from_corners(),
                    3 => pattern_aimed_lasers_from_corners(),
                    _ => {}
                }

                if s.boss_phase_frame == 0 {
                    pattern_next(4);
                }

                hit_update_and_render();
                if s.boss_hp <= HP_PHASE_3_END {
                    graph_accesspage_func(1);
                    mima_unput();
                    graph_accesspage_func(0);

                    mdrv2_bgm_fade_out_nonblock();
                    Pellets.unput_and_reset_nonclouds();
                    Missiles.reset();
                    shootout_lasers_unput_and_reset_broken(5); // 5? Doubly broken...
                    boss_defeat_animate();

                    // ZUN bloat: REIIDEN.EXE restarts after the end of a
                    // scene anyway.
                    scene_init_and_load(4);
                }
            }
            _ => {}
        }
    }
}
