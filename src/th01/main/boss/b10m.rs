//! Port of th01/main/boss/b10m.cpp: Makai Stage 10 Boss - YuugenMagan
//!
//! (The unused unused_formula() is not ported.)

use super::boss::boss_nop;
use super::defeat::boss_defeat_animate;
use super::entity_a::*;
use super::hit::boss_hit_update_and_render;
use super::palette::*;
use crate::libs::master_lib::atan::iatan2;
use crate::libs::master_lib::random::irand;
use crate::pc98::*;
use crate::planar::dots16_t;
use crate::th01::formats::grp::grp_palette_load_show;
use crate::th01::formats::ptn::ptn_free;
use crate::th01::hardware::graph::{
    graph_r_line_unput, graph_r_vline, z_Palettes, z_palette_set_all_show,
};
use crate::th01::hardware::input_mf::player_is_hit;
use crate::th01::main::bullet::laser_s::shootout_lasers_unput_and_reset_broken;
use crate::th01::main::bullet::line::*;
use crate::th01::main::bullet::missile::*;
use crate::th01::main::bullet::pellet::*;
use crate::th01::main::hud::hp::*;
use crate::th01::main::particle::*;
use crate::th01::main::player::player::*;
use crate::th01::main::playfld::*;
use crate::th01::main::select_r::select_for_rank;
use crate::th01::main::stage::palette::stage_palette;
use crate::th01::main::stage::stageobj::scene_init_and_load;
use crate::th01::math::dir::{
    clock_direction_t, x_direction_t, CLOCKWISE, COUNTERCLOCKWISE, X_LEFT, X_RIGHT,
};
use crate::th01::math::overlap::overlap_low_center_lt_gt;
use crate::th01::math::polar::{polar_x, polar_y};
use crate::th01::math::subpixel::to_sp;
use crate::th01::math::vector::{vector2, vector2_between};
use crate::th01::rank::{RANK_HARD, RANK_LUNATIC, RANK_NORMAL};
use crate::th01::resident::rank;
use crate::th01::snd::mdrv2::mdrv2_bgm_fade_out_nonblock;
use crate::th01::sprites::main_ptn::*;
use crate::th01::sprites::pellet::{PELLET_H, PELLET_W};
use crate::th01::v_colors::V_WHITE;

// Coordinates
// -----------

const EYE_W: pixel_t = 64;
const EYE_H: pixel_t = 48;
const PUPIL_H: pixel_t = 12;
const IRIS_H: pixel_t = 7;

const EYE_LATERAL_CENTER_DISTANCE_X: pixel_t = 224;
const EYE_SOUTH_CENTER_DISTANCE_X: pixel_t = 96;
const EYE_NORTH_LATERAL_DISTANCE_Y: pixel_t = 64;
const EYE_LATERAL_SOUTH_DISTANCE_Y: pixel_t = 48;

/// Center of the kimono figure
const PENTAGRAM_REGULAR_CENTER_Y: screen_y_t = 189;

const EYE_WEST_LEFT: screen_x_t =
    PLAYFIELD_CENTER_X - EYE_LATERAL_CENTER_DISTANCE_X - (EYE_W / 2);
const EYE_EAST_LEFT: screen_x_t =
    PLAYFIELD_CENTER_X + EYE_LATERAL_CENTER_DISTANCE_X - (EYE_W / 2);
const EYE_SOUTHWEST_LEFT: screen_x_t =
    PLAYFIELD_CENTER_X - EYE_SOUTH_CENTER_DISTANCE_X - (EYE_W / 2);
const EYE_SOUTHEAST_LEFT: screen_x_t =
    PLAYFIELD_CENTER_X + EYE_SOUTH_CENTER_DISTANCE_X - (EYE_W / 2);
const EYE_NORTH_LEFT: screen_x_t = PLAYFIELD_CENTER_X - (EYE_W / 2);

const EYE_NORTH_TOP: screen_y_t = PLAYFIELD_TOP;
const EYE_LATERAL_TOP: screen_y_t = EYE_NORTH_TOP + EYE_NORTH_LATERAL_DISTANCE_Y;
const EYE_SOUTH_TOP: screen_y_t = EYE_LATERAL_TOP + EYE_LATERAL_SOUTH_DISTANCE_Y;
// -----------

/// The big 邪 in the background
const COL_YOKOSHIMA: usize = 15;

// Always denotes the last phase that ends with that amount of HP.
const HP_TOTAL: i16 = 16;
const HP_PHASE_1_END: i16 = 15;
const HP_PHASE_3_END: i16 = 12;
const HP_PHASE_5_END: i16 = 10;
const HP_PHASE_7_END: i16 = 8;
const HP_PHASE_9_END: i16 = 2;
const HP_PHASE_13_END: i16 = 0;

const FLASH_COLORS: [vc2; 2] = [1, 11];

// Entities
// --------

const EYE_COUNT: usize = 5;

const C_HIDDEN: i16 = 0;
const C_CLOSED: i16 = 1;
const C_HALFOPEN: i16 = 2;
const C_DOWN: i16 = 3;
const C_LEFT: i16 = 4;
const C_RIGHT: i16 = 5;
const C_AHEAD: i16 = 6;

// Eye indices, matching the order of the [boss_entity_*] instances
const WEST: usize = 0;
const EAST: usize = 1;
const SOUTHWEST: usize = 2;
const SOUTHEAST: usize = 3;
const NORTH: usize = 4;

// Eye flags
const EF_NONE: i16 = 0;
const EF_WEST: i16 = 1 << 0;
const EF_EAST: i16 = 1 << 1;
const EF_SOUTHWEST: i16 = 1 << 2;
const EF_SOUTHEAST: i16 = 1 << 3;
const EF_NORTH: i16 = 1 << 4;
const EF_RESET: i16 = 1 << 5;
const EF_ALL: i16 = EF_WEST | EF_EAST | EF_SOUTHWEST | EF_SOUTHEAST | EF_NORTH;

unsafe fn eye(i: usize) -> &'static mut CBossEntity {
    match i {
        WEST => &mut boss_entity_0,
        EAST => &mut boss_entity_1,
        SOUTHWEST => &mut boss_entity_2,
        SOUTHEAST => &mut boss_entity_3,
        _ => &mut boss_entity_4,
    }
}

unsafe fn cur_center_x(i: usize) -> screen_x_t {
    eye(i).cur_left + (EYE_W / 2)
}

unsafe fn cur_center_y(i: usize) -> screen_y_t {
    eye(i).cur_top + (EYE_H / 2)
}

// ZUN quirk: Doesn't really correspond to any precise feature of any eye cel.
unsafe fn offcenter_x(i: usize) -> screen_x_t {
    cur_center_x(i) - 4
}

// Correct for C_LEFT and C_RIGHT, off by 1 pixel for C_DOWN (same for the two
// functions below).
unsafe fn iris_top(i: usize) -> screen_y_t {
    cur_center_y(i) + 4
}

unsafe fn iris_center_y(i: usize) -> screen_y_t {
    iris_top(i) + (IRIS_H / 2) + 1
}

unsafe fn pupil_bottom(i: usize) -> screen_y_t {
    cur_center_y(i) + PUPIL_H
}

unsafe fn track_player(i: usize) {
    if (cur_center_x(i) - player_left) > (EYE_W / 2) {
        eye(i).set_image(C_LEFT);
    } else if (player_left - cur_center_x(i)) > (EYE_W / 2) {
        eye(i).set_image(C_RIGHT);
    } else {
        eye(i).set_image(C_DOWN);
    }
}

unsafe fn downwards_laser_put(i: usize) {
    graph_r_vline(offcenter_x(i), iris_top(i), PLAYFIELD_BOTTOM - 2, V_WHITE);
}

unsafe fn downwards_laser_unput(i: usize) {
    graph_r_line_unput(offcenter_x(i), iris_top(i), offcenter_x(i), PLAYFIELD_BOTTOM);
}

unsafe fn fire_from_iris_center(i: usize, group: pellet_group_t, speed_base: f32) {
    Pellets.add_group(
        cur_center_x(i) - (PELLET_W / 2),
        iris_center_y(i) - (PELLET_H / 2),
        group,
        to_sp(speed_base),
    );
}

unsafe fn fire_from_bottom_center(i: usize, group: pellet_group_t, speed_base: f32) {
    Pellets.add_group(
        cur_center_x(i) - (PELLET_W / 2),
        pupil_bottom(i) - (PELLET_H / 2),
        group,
        to_sp(speed_base),
    );
}

unsafe fn fire_single_from_bottom_center(
    i: usize,
    mirror_angle_horizontally: bool,
    angle: u8,
    speed_base: f32,
    motion_type: pellet_motion_t,
    speed_for_motion_fixed: f32,
) {
    Pellets.add_single(
        cur_center_x(i) - (PELLET_W / 2),
        pupil_bottom(i) - (PELLET_H / 2),
        if mirror_angle_horizontally { 0x80u8.wrapping_sub(angle) } else { angle },
        to_sp(speed_base),
        motion_type,
        to_sp(speed_for_motion_fixed),
        0,
        0,
    );
}

/// `eyes_set_image()`
unsafe fn eyes_set_image(eye_flag: i16, cel: i16) {
    for i in 0..EYE_COUNT {
        if (eye_flag & (1 << i)) != 0 {
            eye(i).set_image(cel);
        }
    }
}

/// Renders first, and *then* tracks the player.
unsafe fn eyes_locked_unput_and_put_then_track(eye_flag: i16) {
    for i in 0..EYE_COUNT {
        if (eye_flag & (1 << i)) != 0 {
            eye(i).locked_unput_and_put_8();
        }
    }
    for i in 0..EYE_COUNT {
        if (eye_flag & (1 << i)) != 0 {
            track_player(i);
        }
    }
}

pub fn yuugenmagan_free() {
    bos_entity_free(0);
    ptn_free(PTN_SLOT_MISSILE);
}

const PTN_SLOT_MISSILE: main_ptn_slot_t = PTN_SLOT_BOSS_1;
// --------

// Pentagram
// ---------

const PENTAGRAM_INTERVAL: i16 = 4;
const PENTAGRAM_POINTS: usize = 5;

/// Lines between these pairs of corners make up the star.
const PENTAGRAM_LINES: [(usize, usize); PENTAGRAM_POINTS] =
    [(0, 2), (2, 4), (4, 1), (1, 3), (3, 0)];

#[derive(Clone, Copy)]
struct PentagramShape {
    // Corners, arranged in counterclockwise order.
    x: [screen_x_t; PENTAGRAM_POINTS],
    y: [screen_y_t; PENTAGRAM_POINTS],
    radius: pixel_t,
    center_x: screen_x_t,
    center_y: screen_y_t,
    velocity_y: pixel_t,
    velocity_x: pixel_t,
}

impl PentagramShape {
    const fn new() -> PentagramShape {
        PentagramShape {
            x: [0; PENTAGRAM_POINTS],
            y: [0; PENTAGRAM_POINTS],
            radius: 0,
            center_x: 0,
            center_y: 0,
            velocity_y: 0,
            velocity_x: 0,
        }
    }

    fn unput(&self) {
        for (a, b) in PENTAGRAM_LINES {
            linebullet_unput(self.x[a], self.y[a], self.x[b], self.y[b]);
        }
    }

    fn put_and_hittest(&self) {
        for (a, b) in PENTAGRAM_LINES {
            linebullet_put_and_hittest(self.x[a], self.y[a], self.x[b], self.y[b], V_WHITE);
        }
    }

    fn aim(&mut self, target_x: screen_x_t, target_y: screen_y_t) {
        vector2_between(
            self.center_x,
            self.center_y,
            target_x,
            target_y,
            &mut self.velocity_x,
            &mut self.velocity_y,
            4,
        );
    }

    fn move_if(&mut self, dumb_workaround_for_different_call_positions: bool) {
        if dumb_workaround_for_different_call_positions {
            self.center_y += self.velocity_y;
            self.center_x += self.velocity_x;
        }
    }

    /// `pentagram_corners_set_regular()`
    fn corners_set_regular(&mut self, angle_offset: i32) {
        for i in 0..PENTAGRAM_POINTS {
            let angle = angle_offset + (i as i32 * (0x100 / PENTAGRAM_POINTS as i32));
            self.x[i] = polar_x(self.center_x, self.radius, angle);
            self.y[i] = polar_y(self.center_y, self.radius, angle);
        }
    }
}

// Attack phases, independent of [boss_phase]
const PAP_PREPARE_1: i16 = 0;
const PAP_SPIN_CLOCKWISE_1: i16 = 1;
const PAP_SPIN_COUNTERCLOCKWISE_1: i16 = 2;
const PAP_SPIN_CLOCKWISE_2: i16 = 3;
const PAP_SPIN_COUNTERCLOCKWISE_2: i16 = 4;
const PAP_SPIN_CLOCKWISE_3: i16 = 5;
const PAP_SLAM_INTO_PLAYER_1: i16 = 6;
const PAP_PREPARE_2: i16 = 7;
const PAP_GROW: i16 = 8;
const PAP_SLAM_INTO_PLAYER_2: i16 = 9;

const PENTAGRAM_SHRINK_TARGET_CENTER_Y: screen_y_t = PLAYFIELD_CENTER_Y;
const PENTAGRAM_RADIUS_FINAL: pixel_t = 64;
const PENTAGRAM_ANGLE_INITIAL: i32 = 0xC0; // (-0x40)
const PENTAGRAM_SHRINK_DISTANCE: pixel_t =
    EYE_LATERAL_CENTER_DISTANCE_X - PENTAGRAM_RADIUS_FINAL;

fn pentagram_shrink_divisor_x() -> pixel_t {
    let distance_south: pixel_t = (EYE_SOUTH_CENTER_DISTANCE_X as f32
        - (PENTAGRAM_RADIUS_FINAL as f32 * 0.587)) as pixel_t;
    (PENTAGRAM_SHRINK_DISTANCE / distance_south) + 1
}

unsafe fn pentagram_shrink_x(i: usize, distance: pixel_t) -> screen_x_t {
    match i {
        WEST => offcenter_x(WEST) + distance,
        EAST => offcenter_x(EAST) - distance,
        SOUTHWEST => offcenter_x(SOUTHWEST) + (distance / pentagram_shrink_divisor_x()),
        SOUTHEAST => offcenter_x(SOUTHEAST) - (distance / pentagram_shrink_divisor_x()),
        _ => offcenter_x(NORTH),
    }
}

unsafe fn pentagram_shrink_y(i: usize, distance: pixel_t) -> screen_y_t {
    const TARGET_CENTER_Y: f32 = PENTAGRAM_SHRINK_TARGET_CENTER_Y as f32;
    const RADIUS: f32 = PENTAGRAM_RADIUS_FINAL as f32;

    let target_north = (TARGET_CENTER_Y - RADIUS) as pixel_t;
    let target_lateral = (TARGET_CENTER_Y + (RADIUS * -0.309)) as pixel_t;
    let target_south = (TARGET_CENTER_Y + (RADIUS * 0.809)) as pixel_t;

    let distance_north = target_north - (EYE_NORTH_TOP + (EYE_H / 2));
    let distance_lateral = target_lateral - (EYE_LATERAL_TOP + (EYE_H / 2));
    let distance_south = target_south - (EYE_LATERAL_TOP + (EYE_H / 2));

    let divisor_north = PENTAGRAM_SHRINK_DISTANCE / distance_north;
    let divisor_lateral = (PENTAGRAM_SHRINK_DISTANCE / distance_lateral) + 1;
    let divisor_south = (PENTAGRAM_SHRINK_DISTANCE / distance_south) + 1;

    match i {
        WEST | EAST => iris_top(i) + (distance / divisor_lateral),
        SOUTHWEST | SOUTHEAST => iris_top(i) + (distance / divisor_south),
        _ => iris_top(NORTH) + (distance / divisor_north),
    }
}

/// The star in the order of the shrink animation
const SHRINK_LINES: [(usize, usize); 5] = [
    (NORTH, SOUTHWEST),
    (SOUTHWEST, EAST),
    (EAST, WEST),
    (WEST, SOUTHEAST),
    (SOUTHEAST, NORTH),
];

unsafe fn pentagram_shrink_unput(distance: pixel_t) {
    for (a, b) in SHRINK_LINES {
        linebullet_unput(
            pentagram_shrink_x(a, distance),
            pentagram_shrink_y(a, distance),
            pentagram_shrink_x(b, distance),
            pentagram_shrink_y(b, distance),
        );
    }
}

unsafe fn pentagram_shrink_put(distance: pixel_t) {
    for (a, b) in SHRINK_LINES {
        linebullet_put_and_hittest(
            pentagram_shrink_x(a, distance),
            pentagram_shrink_y(a, distance),
            pentagram_shrink_x(b, distance),
            pentagram_shrink_y(b, distance),
            V_WHITE,
        );
    }
}

/// Initial position of the pentagram, with corners in eyes
unsafe fn pentagram_between_eyes_put() {
    for (a, b) in SHRINK_LINES {
        linebullet_put_and_hittest(
            offcenter_x(a),
            iris_top(a),
            offcenter_x(b),
            iris_top(b),
            V_WHITE,
        );
    }
}

/// Also performs collision detection.
unsafe fn pentagram_regular_unput_update_render(angle_offset: i32) {
    s.pentagram.unput();
    s.pentagram.corners_set_regular(angle_offset);
    s.pentagram.put_and_hittest();
}

unsafe fn pentagram_spin(dir: clock_direction_t) {
    let step = (s.boss_phase_frame / 64) + 0x02;
    if dir == CLOCKWISE {
        s.angle_pentagram = s.angle_pentagram.wrapping_add(step);
    } else {
        s.angle_pentagram = s.angle_pentagram.wrapping_sub(step);
    }
}

unsafe fn pentagram_unput_update_render_at_current_angle() {
    pentagram_regular_unput_update_render((s.angle_pentagram & 0xFF) as i32);
}
// ---------

// State
// -----

/// Everything the original keeps in global or `static` variables.
#[derive(Clone, Copy)]
struct State {
    boss_phase: i8,
    boss_phase_frame: i16,
    boss_hp: i16,
    invincibility_frame: i16,
    invincible: bool,
    initial_hp_rendered: bool,
    pattern_interval: i16,
    /// `missile_pairs_fired_in_subphase`, `subphase_frame`, `x_edge_offset`,
    /// `distance`, or `unused`
    u1: i16,
    /// `subphase`, `yokoshima_comp_dec`, or `unused`
    u2: i16,
    /// `iterations_done`, `yokoshima_comp_inc`, `eyes_open`, or `unused`
    u3: i16,
    target_left: screen_x_t,
    /// Compared to just reusing [invincibility_frame], this "copy" isn't reset
    /// every 40 frames.
    after_hit_frame: i16,
    /// `pentagram_.phase` and `pentagram_.angle`
    pap: i16,
    angle_pentagram: i16,
    pentagram: PentagramShape,
    /// `missile_southwest`, `pellet_east`, or `tmp`
    angle: u8,
    angle_missile_southeast: u8,
}

const STATE_INIT: State = State {
    boss_phase: 0,
    boss_phase_frame: 0,
    boss_hp: 0,
    invincibility_frame: 0,
    invincible: false,
    initial_hp_rendered: false,
    pattern_interval: 0,
    u1: 0,
    u2: 0,
    u3: 0,
    target_left: 0,
    after_hit_frame: 0,
    pap: PAP_PREPARE_1,
    angle_pentagram: 0,
    pentagram: PentagramShape::new(),
    angle: 0,
    angle_missile_southeast: 0,
};

static mut s: State = STATE_INIT;
// -----

pub fn yuugenmagan_phase() -> i8 {
    unsafe { s.boss_phase }
}

pub fn yuugenmagan_hp() -> i16 {
    unsafe { s.boss_hp }
}

pub fn yuugenmagan_load() {
    unsafe {
        // The original gets all of this from being a freshly started process.
        s = STATE_INIT;
        for i in 0..EYE_COUNT {
            *eye(i) = CBossEntity::new();
        }

        boss_entity_0.load("boss2.bos", 0);
        let west = boss_entity_0;
        for i in EAST..EYE_COUNT {
            eye(i).metadata_assign(&west);
        }
    }
    yuugenmagan_setup();
    unsafe {
        Missiles.load(PTN_SLOT_MISSILE);
        Missiles.reset();
    }
}

pub fn yuugenmagan_setup() {
    unsafe {
        grp_palette_load_show("boss2.grp");
        boss_palette_snap();

        eyes_set_image(EF_ALL, C_HIDDEN);

        boss_post_defeat_palette = z_Palettes;

        // These exactly correspond to the yellow boxes in BOSS2.GRP.
        eye(WEST).pos_set(EYE_WEST_LEFT, EYE_LATERAL_TOP, 48);
        eye(EAST).pos_set(EYE_EAST_LEFT, EYE_LATERAL_TOP, 48);
        eye(SOUTHWEST).pos_set(EYE_SOUTHWEST_LEFT, EYE_SOUTH_TOP, 48);
        eye(SOUTHEAST).pos_set(EYE_SOUTHEAST_LEFT, EYE_SOUTH_TOP, 48);
        eye(NORTH).pos_set(EYE_NORTH_LEFT, EYE_NORTH_TOP, 48);

        for i in 0..EYE_COUNT {
            eye(i).hitbox_orb_set(-4, -4, EYE_W + 4, EYE_H);
            eye(i).hitbox_orb_inactive = true;
        }

        s.boss_phase_frame = 0;
        s.boss_phase = 0;
        s.boss_hp = HP_TOTAL;
        hud_hp_first_white = HP_PHASE_3_END as u16;
        hud_hp_first_redwhite = HP_PHASE_7_END as u16;
    }
    // ZUN bloat: Redundant, no particles are shown in this fight.
    particles_unput_update_render(PO_INITIALIZE, V_WHITE);
}

// Phase 0
// -------

const EYE_OPENING_FRAMES: i16 = 60;
const EYE_TOGGLE_FRAMES: i16 = EYE_OPENING_FRAMES + 10;
const SUBPHASE_PREPARE_FRAMES: i16 = 100;
const SUBPHASE_TIMEOUT_FRAMES: i16 = 200;

const KEYFRAME_LATERAL_OPENING: i16 = SUBPHASE_PREPARE_FRAMES;
const KEYFRAME_SOUTH_OPENING: i16 = 120;
const KEYFRAME_NORTH_OPENING: i16 = 140;
const KEYFRAME_LATERAL_OPEN: i16 = KEYFRAME_LATERAL_OPENING + EYE_OPENING_FRAMES;
const KEYFRAME_SOUTH_OPEN: i16 = KEYFRAME_SOUTH_OPENING + EYE_OPENING_FRAMES;
const KEYFRAME_NORTH_OPEN: i16 = KEYFRAME_NORTH_OPENING + EYE_OPENING_FRAMES;
const KEYFRAME_CLOSING: i16 = 240;
const KEYFRAME_CLOSED: i16 = 260;
const KEYFRAME_HIDDEN: i16 = 280;
const KEYFRAME_LATERAL_LASER_DONE: i16 = 300;
const KEYFRAME_SOUTH_LASER_DONE: i16 = 320;
const KEYFRAME_NORTH_LASER_DONE: i16 = 330;

/// Matches the animation in eyes_toggle_and_yokoshima_recolor().
unsafe fn phase_0_eye_open(i: usize, frame: i16, frame_first: i16) {
    let elapsed = frame - frame_first;
    eye(i).set_image(if elapsed < ((EYE_OPENING_FRAMES / 3) * 1) {
        C_CLOSED
    } else if elapsed < ((EYE_OPENING_FRAMES / 3) * 2) {
        C_HALFOPEN
    } else if elapsed < ((EYE_OPENING_FRAMES / 3) * 3) {
        C_AHEAD
    } else {
        C_DOWN
    });
}

unsafe fn phase_0_eyes_open(frame: i16) {
    if frame >= KEYFRAME_LATERAL_OPENING && frame <= KEYFRAME_LATERAL_OPEN {
        phase_0_eye_open(WEST, frame, KEYFRAME_LATERAL_OPENING);
        phase_0_eye_open(EAST, frame, KEYFRAME_LATERAL_OPENING);
    }
    if frame >= KEYFRAME_SOUTH_OPENING && frame <= KEYFRAME_SOUTH_OPEN {
        phase_0_eye_open(SOUTHWEST, frame, KEYFRAME_SOUTH_OPENING);
        phase_0_eye_open(SOUTHEAST, frame, KEYFRAME_SOUTH_OPENING);
    }
    if frame >= KEYFRAME_NORTH_OPENING && frame <= KEYFRAME_NORTH_OPEN {
        phase_0_eye_open(NORTH, frame, KEYFRAME_NORTH_OPENING);
    }
}

unsafe fn phase_0_eyes_close(frame: i16) {
    let cel = if frame == KEYFRAME_CLOSING {
        C_HALFOPEN
    } else if frame == KEYFRAME_CLOSED {
        C_CLOSED
    } else {
        C_HIDDEN
    };
    eyes_set_image(EF_ALL, cel);
}

unsafe fn laser_hittest(i: usize, player_w: pixel_t) -> bool {
    overlap_low_center_lt_gt(player_left, player_w, offcenter_x(i), EYE_W - (EYE_W / 4))
}

unsafe fn phase_0_downwards_lasers() {
    if s.boss_phase_frame > KEYFRAME_LATERAL_OPEN {
        if s.boss_phase_frame < KEYFRAME_LATERAL_LASER_DONE {
            downwards_laser_put(WEST);
            downwards_laser_put(EAST);

            // ZUN quirk: The hitbox for the rightmost eye is much larger than
            // the other ones?!
            if laser_hittest(WEST, PLAYER_W) || laser_hittest(EAST, PLAYER_W / 4) {
                player_is_hit = true;
            }
        }
        if s.boss_phase_frame > KEYFRAME_SOUTH_OPEN {
            if s.boss_phase_frame < KEYFRAME_SOUTH_LASER_DONE {
                downwards_laser_put(SOUTHWEST);
                downwards_laser_put(SOUTHEAST);
                if laser_hittest(SOUTHWEST, PLAYER_W) || laser_hittest(SOUTHEAST, PLAYER_W) {
                    player_is_hit = true;
                }
            }
            if s.boss_phase_frame > KEYFRAME_NORTH_OPEN {
                downwards_laser_put(NORTH);
                if laser_hittest(NORTH, PLAYER_W) {
                    player_is_hit = true;
                }
            }
        }
    }
    if player_invincible {
        player_is_hit = false;
    }
}

unsafe fn phase_0_fire(i: usize) {
    fire_from_iris_center(i, PG_5_SPREAD_WIDE_AIMED, 3.375);
}

unsafe fn eyes_hitbox_orb_set_active(eye_flag: i16, active: bool) {
    for i in 0..EYE_COUNT {
        if (eye_flag & (1 << i)) != 0 {
            eye(i).hitbox_orb_inactive = !active;
        }
    }
}

/// Downwards lasers from every eye, in a symmetric sequence from the left and
/// right edges of the playfield towards the center
unsafe fn phase_0() {
    hud_hp_increment_render(&mut s.initial_hp_rendered, s.boss_hp, s.boss_phase_frame);

    s.boss_phase_frame += 1;

    for i in 0..EYE_COUNT {
        eye(i).locked_unput_and_put_8();
    }

    phase_0_downwards_lasers();

    if (s.boss_phase_frame % 40) == 0 {
        // Target color: (13, 13, 5) → #DD5
        for pal in [&mut z_Palettes, &mut stage_palette] {
            pal.colors[COL_YOKOSHIMA].r = pal.colors[COL_YOKOSHIMA].r.wrapping_add(1);
            pal.colors[COL_YOKOSHIMA].g = pal.colors[COL_YOKOSHIMA].g.wrapping_add(1);
        }
        let pal = stage_palette;
        z_palette_set_all_show(&pal);
    }

    let frame = s.boss_phase_frame;
    if frame == KEYFRAME_LATERAL_OPENING {
        phase_0_eyes_open(frame);

        // ZUN bloat: Without a call to hit.update_and_render(), any hitbox
        // manipulation in this phase is doubly redundant...
        eyes_hitbox_orb_set_active(EF_WEST | EF_EAST, true);
    } else if frame == KEYFRAME_SOUTH_OPENING {
        phase_0_eyes_open(frame);
        eyes_hitbox_orb_set_active(EF_SOUTHWEST | EF_SOUTHEAST, true);
    } else if frame == KEYFRAME_NORTH_OPENING {
        phase_0_eyes_open(frame);
        eyes_hitbox_orb_set_active(EF_NORTH, true);
    } else if frame == KEYFRAME_LATERAL_OPEN
        || frame == KEYFRAME_SOUTH_OPEN
        || frame == KEYFRAME_NORTH_OPEN
    {
        phase_0_eyes_open(frame);
    } else if frame == KEYFRAME_CLOSING {
        phase_0_eyes_close(frame);
        eyes_hitbox_orb_set_active(EF_ALL, false);

        // ZUN quirk: Did you mean ">= RANK_HARD"? Because the Lunatic version
        // of this subpattern is effectively unused.
        if rank as i16 == RANK_HARD {
            phase_0_fire(NORTH);
            phase_0_fire(SOUTHEAST);
            phase_0_fire(SOUTHWEST);
        }
    } else if frame == KEYFRAME_CLOSED {
        phase_0_eyes_close(frame);

        if rank as i16 == RANK_LUNATIC {
            phase_0_fire(NORTH);
            phase_0_fire(SOUTHEAST);
            phase_0_fire(SOUTHWEST);
            phase_0_fire(WEST);
            phase_0_fire(EAST);
        }
    } else if frame == KEYFRAME_HIDDEN {
        phase_0_eyes_close(frame);
    } else if frame == KEYFRAME_LATERAL_LASER_DONE {
        eyes_set_image(EF_WEST | EF_EAST, C_CLOSED);

        downwards_laser_unput(WEST);
        downwards_laser_unput(EAST);
    } else if frame == KEYFRAME_SOUTH_LASER_DONE {
        eyes_set_image(EF_WEST | EF_EAST, C_HALFOPEN);
        eyes_hitbox_orb_set_active(EF_WEST | EF_EAST, true);

        downwards_laser_unput(SOUTHWEST);
        downwards_laser_unput(SOUTHEAST);
    } else if frame > KEYFRAME_NORTH_LASER_DONE {
        s.boss_phase = 1;
        s.invincible = false;
        s.boss_phase_frame = 0;
        let pal = stage_palette;
        z_palette_set_all_show(&pal);
        boss_palette_snap();
        s.initial_hp_rendered = false; // ZUN bloat

        // ZUN bloat: These won't be visible at all.
        eye(WEST).set_image(C_LEFT);
        eye(EAST).set_image(C_DOWN);

        s.pattern_interval = select_for_rank(350, 300, 200, 130);

        downwards_laser_unput(NORTH);
    }
}
// -------

// Slow pellets from the lateral eyes
// ----------------------------------

unsafe fn fire_from_lateral(group: pellet_group_t, speed_base: f32) {
    fire_from_bottom_center(WEST, group, speed_base);
    fire_from_bottom_center(EAST, group, speed_base);
}

unsafe fn phase_1_pellets_from_lateral() {
    let frame = s.boss_phase_frame % s.pattern_interval;
    if frame == 10 {
        fire_from_lateral(PG_2_SPREAD_WIDE_AIMED, 1.5);
    } else if frame == 25 {
        fire_from_lateral(PG_2_SPREAD_WIDE_AIMED, 1.75);
    } else if frame == 40 {
        fire_from_lateral(PG_2_SPREAD_WIDE_AIMED, 2.0);
    } else if frame == 60 {
        fire_from_lateral(PG_2_SPREAD_WIDE_AIMED, 2.75);
    } else if frame == 80 {
        fire_from_lateral(PG_2_SPREAD_WIDE_AIMED, 3.125);
    } else if frame == 110 {
        fire_from_lateral(PG_1_AIMED, 4.25);
    }
}
// ----------------------------------

// Aimed missiles
// --------------

const MISSILE_INTERVAL: i16 = 8;

// (cur_center_x() + 4) kind of corresponds to the right edge of C_DOWN.
const MISSILE_OFFSET_LEFT: pixel_t = (EYE_W / 2) + 4 - (MISSILE_W / 2);
// (pupil_bottom() - (MISSILE_H / 2))
const MISSILE_OFFSET_TOP: pixel_t = (EYE_H / 2) + PUPIL_H - (MISSILE_H / 2);

unsafe fn missile_angle(i: usize, target_x: screen_x_t) -> u8 {
    iatan2(
        player_bottom() - eye(i).cur_top + MISSILE_OFFSET_TOP,
        target_x - eye(i).cur_left + MISSILE_OFFSET_LEFT,
    ) as u8
}

unsafe fn fire_missile_pair_from_south() {
    for (i, angle) in [(SOUTHWEST, s.angle), (SOUTHEAST, s.angle_missile_southeast)] {
        let mut velocity_x: pixel_t = 0;
        let mut velocity_y: pixel_t = 0;
        vector2(&mut velocity_x, &mut velocity_y, 8, angle);
        Missiles.add(
            eye(i).cur_left + MISSILE_OFFSET_LEFT,
            eye(i).cur_top + MISSILE_OFFSET_TOP,
            velocity_x,
            velocity_y,
        );
    }
}

const MSP_PREPARE: i16 = 0;
const MSP_AIM_AND_FIRE_AROUND: i16 = 1;
const MSP_SHIFT_ANGLE_1: i16 = 2;
const MSP_SHIFT_ANGLE_2: i16 = 3;
const MSP_COUNT: i16 = 4;

const fn missile_subphase_variation(variation: i16, msp: i16) -> i16 {
    (variation * MSP_COUNT) + msp
}

fn missile_subphase_is(subphase: i16, msp: i16, variations_max: i16) -> bool {
    (0..3).any(|variation| {
        (variations_max >= (variation + 1))
            && (subphase == missile_subphase_variation(variation, msp))
    })
}

/// Either shifts the angles away from the player (phase 3), or in one clock
/// direction (phase 7).
unsafe fn missile_pairs_shift_angle_1(clock: bool) {
    let (sw, se) = if !clock {
        (0x02u8.wrapping_neg(), 0x02u8)
    } else if s.u2 == missile_subphase_variation(0, MSP_SHIFT_ANGLE_1) {
        (0x02u8.wrapping_neg(), 0x02u8.wrapping_neg())
    } else {
        (0x02u8, 0x02u8)
    };
    s.angle = s.angle.wrapping_add(sw);
    s.angle_missile_southeast = s.angle_missile_southeast.wrapping_add(se);
}

unsafe fn missile_pairs_shift_angle_2(clock: bool) {
    let v0 = s.u2 == missile_subphase_variation(0, MSP_SHIFT_ANGLE_2);
    let v1 = s.u2 == missile_subphase_variation(1, MSP_SHIFT_ANGLE_2);
    let v2 = s.u2 == missile_subphase_variation(2, MSP_SHIFT_ANGLE_2);
    if !clock {
        // Towards the player
        if v0 {
            s.angle = s.angle.wrapping_add(0x04);
        } else if v1 {
            s.angle_missile_southeast = s.angle_missile_southeast.wrapping_sub(0x04);
        } else if v2 {
            s.angle = s.angle.wrapping_add(0x02);
            s.angle_missile_southeast = s.angle_missile_southeast.wrapping_sub(0x02);
        }
    } else if v0 {
        s.angle = s.angle.wrapping_add(0x03);
        s.angle_missile_southeast = s.angle_missile_southeast.wrapping_add(0x03);
    } else if v1 {
        s.angle = s.angle.wrapping_sub(0x03);
        s.angle_missile_southeast = s.angle_missile_southeast.wrapping_sub(0x03);
    }
}

/// Processes a single frame of the missile pair pattern. The subphase ([u2])
/// cycles between the MSP_* values, offset by randomly selected variations.
unsafe fn pattern_missile_pairs_from_south(variations_max: i16, clock: bool) {
    eyes_locked_unput_and_put_then_track(EF_SOUTHWEST | EF_SOUTHEAST);

    if s.boss_phase_frame >= (SUBPHASE_PREPARE_FRAMES - 10)
        && missile_subphase_is(s.u2, MSP_PREPARE, 2)
    {
        eyes_set_image(EF_SOUTHWEST | EF_SOUTHEAST, C_CLOSED);
    }
    if s.boss_phase_frame == SUBPHASE_PREPARE_FRAMES
        || missile_subphase_is(s.u2, MSP_AIM_AND_FIRE_AROUND, variations_max)
    {
        if s.u2 == missile_subphase_variation(0, MSP_PREPARE) {
            s.u2 = missile_subphase_variation(irand() % variations_max, MSP_AIM_AND_FIRE_AROUND);
            s.target_left = player_left - (MISSILE_W / 2);
            s.angle = missile_angle(SOUTHWEST, s.target_left);
            s.angle_missile_southeast = missile_angle(SOUTHEAST, s.target_left);
            s.angle = s.angle.wrapping_sub(0x10);
            s.angle_missile_southeast = s.angle_missile_southeast.wrapping_add(0x10);
        }
        if (s.boss_phase_frame % MISSILE_INTERVAL) == 0 {
            fire_missile_pair_from_south();
        }
        if s.boss_phase_frame == SUBPHASE_TIMEOUT_FRAMES {
            s.u2 += 1;
            s.u1 = 0;
        }
    }
    if missile_subphase_is(s.u2, MSP_SHIFT_ANGLE_1, variations_max) {
        if (s.boss_phase_frame % MISSILE_INTERVAL) == 1 {
            s.u1 += 1;
            missile_pairs_shift_angle_1(clock);
            fire_missile_pair_from_south();
            if s.u1 > 10 {
                s.u2 += 1;
                s.u1 = 0;
            }
        }
    } else if missile_subphase_is(s.u2, MSP_SHIFT_ANGLE_2, variations_max)
        && (s.boss_phase_frame % MISSILE_INTERVAL) == 1
    {
        s.u1 += 1;
        missile_pairs_shift_angle_2(clock);
        fire_missile_pair_from_south();
        if s.u1 > 10 {
            // Yup, always resetting to variation 0, which will in turn select
            // a new random one.
            s.u2 = missile_subphase_variation(0, MSP_PREPARE);

            s.u1 = 0;
            s.boss_phase_frame = 0;
            s.u3 += 1;
        }
    }
}
// --------------

// Lasers across the playfield
// ---------------------------

const LASER_VELOCITY: pixel_t = 4;
const LASER_INTERVAL: i16 = 4;
const LASER_VELOCITY_STEP: pixel_t = LASER_VELOCITY * LASER_INTERVAL;
/// A 3-pixel-wide laser: (***_____)
const LASER_DOTS: dots16_t = 0x00E0;

const LSP_PREPARE: i16 = 0;
const LSP_ACTIVE: i16 = 1;
const LSP_DONE: i16 = 2;

const fn laser_subphase(iteration: i16, lsp: i16) -> i16 {
    (iteration * LSP_DONE) + lsp
}

unsafe fn laser_pattern_should_run(iteration: i16) -> bool {
    (s.boss_phase_frame == 40 && s.u2 == laser_subphase(iteration, LSP_PREPARE))
        || s.u2 == laser_subphase(iteration, LSP_ACTIVE)
}

fn laser_right(x_edge_offset: pixel_t, dir: x_direction_t) -> screen_x_t {
    if dir == X_LEFT {
        PLAYFIELD_RIGHT - x_edge_offset
    } else {
        PLAYFIELD_LEFT + x_edge_offset
    }
}

unsafe fn laser_unput_render_hittest(x_edge_offset: pixel_t, dir: x_direction_t) {
    let cur_right = laser_right(x_edge_offset, dir);
    let cur_left = offcenter_x(NORTH);
    let cur_top = iris_top(NORTH);
    let prev_right = cur_right
        - if dir != X_RIGHT { -LASER_VELOCITY_STEP } else { LASER_VELOCITY_STEP };

    linebullet_unput(cur_left, cur_top, prev_right, PLAYFIELD_BOTTOM);
    linebullet_put_patterned_and_hittest(
        cur_left,
        cur_top,
        cur_right,
        PLAYFIELD_BOTTOM,
        V_WHITE,
        LASER_DOTS,
    );
}

unsafe fn laser_unput(x_edge_offset: pixel_t, dir: x_direction_t) {
    linebullet_unput(
        offcenter_x(NORTH),
        iris_top(NORTH),
        laser_right(x_edge_offset, dir),
        PLAYFIELD_BOTTOM,
    );
}

unsafe fn pattern_single_laser_across_playfield(iteration: i16, right_to_left: x_direction_t) {
    if s.u2 == laser_subphase(iteration, LSP_PREPARE) {
        s.u2 = laser_subphase(iteration, LSP_ACTIVE);
        s.angle_pentagram = 0; // ZUN bloat
        if right_to_left != X_RIGHT {
            s.u1 = 0;
        }
    }
    if (s.boss_phase_frame % LASER_INTERVAL) != 1 {
        return;
    }
    // Track the laser target
    let right_to_left_bool = right_to_left != X_RIGHT;
    if s.u1 <= (PLAYFIELD_CENTER_X - EYE_W) {
        eye(NORTH).set_image(if right_to_left_bool { C_RIGHT } else { C_LEFT });
    } else if s.u1 >= (PLAYFIELD_CENTER_X + EYE_W) {
        eye(NORTH).set_image(if right_to_left_bool { C_LEFT } else { C_RIGHT });
    } else {
        eye(NORTH).set_image(C_DOWN);
    }

    laser_unput_render_hittest(s.u1, right_to_left);
    if s.u1 >= (PLAYFIELD_W - (PLAYER_W + (PLAYER_W / 2))) {
        laser_unput(s.u1, right_to_left);
        s.u2 = laser_subphase(iteration + 1, LSP_PREPARE);
        s.boss_phase_frame = 0;

        // ZUN bloat: Done after LSP_PREPARE, where it's much more appropriate.
        s.u1 = 0;

        if (rank as i16) > RANK_NORMAL {
            fire_from_iris_center(NORTH, PG_3_SPREAD_NARROW_AIMED, 0.1875);
        }
    }
    s.u1 += LASER_VELOCITY_STEP;
}

unsafe fn pattern_dual_lasers_across_playfield(iteration: i16) {
    if s.u2 == laser_subphase(iteration, LSP_PREPARE) {
        s.u2 = laser_subphase(iteration, LSP_ACTIVE);
        s.angle_pentagram = 0; // ZUN bloat
        s.u1 = 0;
    }
    if (s.boss_phase_frame % LASER_INTERVAL) != 1 {
        return;
    }
    eye(NORTH).set_image(C_AHEAD);

    // ZUN bug: These really should be both unblitted and *then* both rendered.
    laser_unput_render_hittest(s.u1, X_RIGHT);
    laser_unput_render_hittest(s.u1, X_LEFT);
    if s.u1 >= (PLAYFIELD_CENTER_X - PLAYER_W) {
        laser_unput(s.u1, X_RIGHT);
        laser_unput(s.u1, X_LEFT);
        s.u2 = laser_subphase(iteration, LSP_DONE);
        s.boss_phase_frame = 0;
        s.u1 = 0;
        if rank as i16 == RANK_HARD {
            fire_from_iris_center(NORTH, PG_3_SPREAD_NARROW_AIMED, 0.1875);
        }
        if rank as i16 == RANK_LUNATIC {
            fire_from_iris_center(NORTH, PG_5_SPREAD_NARROW_AIMED, 0.25);
        }
    }
    s.u1 += LASER_VELOCITY_STEP;
}
// ---------------------------

// Opens and closes the given eyes, and changes the 邪 color in [stage_palette]
// (and, via transferring it to [z_Palettes], also the hardware color) by
// gradually incrementing and decrementing the given components on 9 out of 10
// frames. To keep the 邪 color unchanged, set [comp_inc] and [comp_dec] to a
// value ≥ COMPONENT_COUNT.
//
// ZUN quirk: The [comp_inc] component in the [stage_palette] is *not* clamped to
// 0xF after incrementing. This overflow can (and does) affect the final color on
// successive recoloring operations.
unsafe fn eyes_toggle_and_yokoshima_recolor(
    eyes_to_close: i16,
    eyes_to_open: i16,
    comp_dec: i16,
    comp_inc: i16,
    frame: &mut i16,
) {
    for i in 0..EYE_COUNT {
        if ((eyes_to_close | eyes_to_open) & (1 << i)) != 0 {
            eye(i).locked_unput_and_put_8();
        }
    }
    *frame += 1;

    // ZUN quirk: That's a color change on every frame *except* the 10th one...
    if (*frame % 10) != 0 {
        if (comp_dec as usize) < COMPONENT_COUNT {
            let comp = comp_dec as usize;
            // This clamping condition is actually rather important to keep
            // [stage_palette] from running into negative numbers.
            if z_Palettes.colors[COL_YOKOSHIMA].v(comp) > 0 {
                for pal in [&mut z_Palettes, &mut stage_palette] {
                    let v = pal.colors[COL_YOKOSHIMA].v(comp);
                    pal.colors[COL_YOKOSHIMA].set_v(comp, v.wrapping_sub(1));
                }
            }
        }
        if (comp_inc as usize) < COMPONENT_COUNT {
            let comp = comp_inc as usize;
            for pal in [&mut z_Palettes, &mut stage_palette] {
                let v = pal.colors[COL_YOKOSHIMA].v(comp);
                pal.colors[COL_YOKOSHIMA].set_v(comp, v.wrapping_add(1));
            }
        }
        let pal = stage_palette;
        z_palette_set_all_show(&pal);
    }

    // Matches the animation in phase_0_eye_open().
    if *frame == ((EYE_OPENING_FRAMES / 3) * 1) {
        eyes_set_image(eyes_to_close, C_HALFOPEN);
        eyes_set_image(eyes_to_open, C_CLOSED);
        eyes_hitbox_orb_set_active(eyes_to_open, true);
    } else if *frame == ((EYE_OPENING_FRAMES / 3) * 2) {
        eyes_set_image(eyes_to_close, C_CLOSED);
        eyes_set_image(eyes_to_open, C_HALFOPEN);
        eyes_hitbox_orb_set_active(eyes_to_close, false);
    } else if *frame == ((EYE_OPENING_FRAMES / 3) * 3) {
        eyes_set_image(eyes_to_close, C_HIDDEN);
        eyes_set_image(eyes_to_open, C_AHEAD);
    }
}

// Phases
// ------

unsafe fn frame_common() {
    s.boss_phase_frame += 1;
    s.invincibility_frame += 1;
}

unsafe fn phase_next(phase_new: i8) {
    s.boss_phase = phase_new;
    s.boss_phase_frame = 0;
    s.invincibility_frame = 0;
}

/// The end of each eye toggle phase
unsafe fn show_stage_palette_and_snap() {
    let pal = stage_palette;
    z_palette_set_all_show(&pal);
    boss_palette_snap();
}

/// Respawns the pentagram.
unsafe fn back_from_13_to_10(pap_new: i16) {
    s.pap = pap_new;
    s.boss_phase_frame = 0;
    s.boss_phase = 10;
    s.u2 = COMPONENT_COUNT as i16;
    s.u3 = COMPONENT_COUNT as i16;
    s.invincibility_frame = 0;
    s.u1 = 0;
    s.pentagram.unput();
}

unsafe fn hit_update_and_render() {
    let colliding =
        (0..EYE_COUNT).any(|i| eye(i).hittest_orb() && eye(i).image() != C_HIDDEN);
    boss_hit_update_and_render(
        &mut s.invincibility_frame,
        &mut s.invincible,
        &mut s.boss_hp,
        &FLASH_COLORS,
        5000,
        boss_nop,
        colliding,
        (0, 0, 0, 0),
    );
}

unsafe fn defeat_if_hp_depleted(reset_missiles: bool) {
    if s.boss_hp > HP_PHASE_13_END {
        return;
    }
    mdrv2_bgm_fade_out_nonblock();
    Pellets.unput_and_reset_nonclouds();
    if reset_missiles {
        Missiles.reset();
    }

    // 5? Triply broken, since this fight doesn't even use lasers...
    shootout_lasers_unput_and_reset_broken(5);
    boss_defeat_animate();

    // ZUN bloat: The REIIDEN.EXE process restarts after the end of a scene
    // anyway, making this load doubly pointless.
    scene_init_and_load(3);
}

/// Circular pellets sprayed from the lateral eyes
unsafe fn phase_5() {
    const P5_PREPARE_1: i16 = 0;
    const P5_SPRAY_1: i16 = 1;
    const P5_PREPARE_2: i16 = 2;
    const P5_SPRAY_2: i16 = 3;

    frame_common();

    // ZUN bloat: Redundant and confusing.
    s.u1 += 1;

    s.angle = s.angle.wrapping_sub(1);

    eyes_locked_unput_and_put_then_track(EF_WEST | EF_EAST);

    if s.boss_phase_frame == SUBPHASE_PREPARE_FRAMES && s.u2 == P5_PREPARE_1 {
        s.u1 = 0;
        s.u2 = P5_SPRAY_1;
    }
    if s.u2 == P5_SPRAY_1 {
        if (s.u1 % s.pattern_interval) == 0 {
            fire_single_from_bottom_center(WEST, true, s.angle, 4.0, PM_REGULAR, 0.0);
            fire_single_from_bottom_center(EAST, false, s.angle, 4.0, PM_REGULAR, 0.0);
        }
        if (s.u1 / 5) >= 36 {
            s.u2 = P5_PREPARE_2;
            s.boss_phase_frame = 0;
        }
    }
    if s.u2 == P5_PREPARE_2 && s.boss_phase_frame > (SUBPHASE_PREPARE_FRAMES / 2) {
        s.u1 = -15;
        s.u2 = P5_SPRAY_2;
        s.angle = 0x80;
    }
    if s.u2 == P5_SPRAY_2 {
        if (s.u1 % s.pattern_interval) == 0 {
            // Since these pellets don't reach the top of the playfield before
            // this subphase ends, they don't actually move differently
            // compared to the first subphase.
            let motion = PM_FALL_STRAIGHT_FROM_TOP_THEN_REGULAR;
            fire_single_from_bottom_center(WEST, true, s.angle, 4.0, motion, 4.0);
            fire_single_from_bottom_center(EAST, false, s.angle, 4.0, motion, 4.0);
        }
        if (s.u1 / 5) >= 20 {
            s.u2 = P5_PREPARE_1;
            s.boss_phase_frame = 0;
            s.u3 += 1;
            s.angle = 0x00;
        }
    }
    hit_update_and_render();
    if s.boss_hp <= HP_PHASE_5_END || s.u3 > 4 {
        phase_next(6);
    }
}

/// 3-pixel 3-laser sequence from the northern eye
unsafe fn phase_9() {
    frame_common();
    eye(NORTH).locked_unput_and_put_8();

    if s.boss_phase_frame >= 30
        && (s.u2 == laser_subphase(0, LSP_PREPARE)
            || s.u2 == laser_subphase(1, LSP_PREPARE)
            || s.u2 == laser_subphase(2, LSP_PREPARE))
    {
        eye(NORTH).set_image(C_CLOSED);
    }
    if laser_pattern_should_run(0) {
        pattern_single_laser_across_playfield(0, X_RIGHT);
    } else if laser_pattern_should_run(1) {
        pattern_single_laser_across_playfield(1, X_LEFT);
    } else if laser_pattern_should_run(2) {
        pattern_dual_lasers_across_playfield(2);
    }
    hit_update_and_render();
    if s.boss_hp <= HP_PHASE_9_END || s.u2 == laser_subphase(2, LSP_DONE) {
        // ZUN bug: We can get here with a laser still on screen.
        s.boss_phase = 10;
        s.boss_phase_frame = 0;
        s.invincibility_frame = 0;
        s.u2 = COMPONENT_G as i16;
        s.u3 = COMPONENT_R as i16;

        // Must be done here, as phase 13 loops back into phase 10 with this
        // phase variable set to PAP_PREPARE_2.
        s.pap = PAP_PREPARE_1;
    }
}

/// Spawns the pentagram with one corner out of every eye, then gradually
/// shrinks and moves it towards the center of the playfield.
unsafe fn phase_11() {
    const P11_PREPARE: i16 = 0;
    const P11_CORNERS_IN_EYES: i16 = 1;
    const P11_MOVE: i16 = 2;
    const P11_DONE: i16 = 3;

    frame_common();
    eyes_locked_unput_and_put_then_track(EF_ALL);
    if s.boss_phase_frame == SUBPHASE_PREPARE_FRAMES || s.u2 == P11_CORNERS_IN_EYES {
        if s.u2 == P11_PREPARE {
            s.u2 = P11_CORNERS_IN_EYES;
            s.target_left = player_left; // unused
        }

        // Every frame, for a change? No unblitting glitches here, then. :P
        pentagram_between_eyes_put();

        if s.boss_phase_frame == 140 {
            s.u2 = P11_MOVE;
            s.u1 = 0;
        }
    }

    if s.u2 == P11_MOVE && (s.boss_phase_frame % PENTAGRAM_INTERVAL) == 1 {
        // ZUN bug: Doing this after blitting the eyes is guaranteed to rip
        // holes into them for at least one frame.
        pentagram_shrink_unput(s.u1);

        s.u1 += PENTAGRAM_SHRINK_DISTANCE / 20;
        pentagram_shrink_put(s.u1);

        // ZUN quirk: Should be >=. With >, the shrink animation lasts for one
        // step longer than it should.
        if s.u1 > PENTAGRAM_SHRINK_DISTANCE {
            // (Only [0] is read later. The original also stores the other
            // corners in a wrong order.)
            let order = [NORTH, SOUTHWEST, EAST, WEST, SOUTHEAST];
            for (corner, i) in order.into_iter().enumerate() {
                s.pentagram.x[corner] = pentagram_shrink_x(i, s.u1);
                s.pentagram.y[corner] = pentagram_shrink_y(i, s.u1);
            }
            s.u2 = P11_DONE;
        }
    }
    hit_update_and_render();
    defeat_if_hp_depleted(false);
    if (s.boss_hp <= HP_PHASE_13_END || s.u2 == P11_DONE) && !s.invincible {
        phase_next(12);
        s.u2 = 0;
        s.u3 = EF_WEST;
        s.u1 = 0;
        s.pentagram.center_y = s.pentagram.y[0] + PENTAGRAM_RADIUS_FINAL;
        s.pentagram.center_x = s.pentagram.x[0];
        s.pentagram.radius = PENTAGRAM_RADIUS_FINAL;

        // ZUN bug: This sets the coordinates for the first unblitting call in
        // phase 12. Which are wrong, because PENTAGRAM_ANGLE_INITIAL is
        // different.
        s.pentagram.corners_set_regular(0x00);

        // Work around the inaccuracies of 8-bit angles.
        s.pentagram.y[1] = s.pentagram.y[4];

        // Used in phase 13.
        s.pattern_interval = select_for_rank(24, 14, 10, 8);
    }
}

/// Moves the pentagram on top of the kimono figure
unsafe fn phase_12() {
    // Fixing the 8 pixels we've overshot above.
    const DISTANCE_Y: pixel_t =
        (PENTAGRAM_SHRINK_TARGET_CENTER_Y - PENTAGRAM_REGULAR_CENTER_Y) + 8;
    const STEPS: pixel_t = EYE_TOGGLE_FRAMES / PENTAGRAM_INTERVAL;
    const Y_STEP: pixel_t = DISTANCE_Y / STEPS;

    s.invincibility_frame += 1;

    // ZUN quirk: Stays on red for the first iteration of the phase. On the
    // second one, the red component overflows into negative numbers.
    eyes_toggle_and_yokoshima_recolor(
        EF_EAST | EF_SOUTHWEST | EF_SOUTHEAST | EF_NORTH,
        EF_WEST,
        COMPONENT_G as i16,
        COMPONENT_R as i16,
        &mut s.boss_phase_frame,
    );
    if (s.invincibility_frame % PENTAGRAM_INTERVAL) == 0 {
        // ZUN bug: Missing an unblitting call for the final appearance of the
        // shrunk pentagram from the previous phase.
        s.pentagram.center_y -= Y_STEP;
        pentagram_regular_unput_update_render(PENTAGRAM_ANGLE_INITIAL);
    }
    if s.boss_phase_frame >= EYE_TOGGLE_FRAMES {
        phase_next(13);
        s.u2 = 0;
        s.u3 = EF_WEST;
        s.u1 = 0;

        // ZUN quirk: Should *maybe* have been PENTAGRAM_ANGLE_INITIAL.
        s.angle_pentagram = 0x00;

        s.after_hit_frame = 0;
        show_stage_palette_and_snap();
    }
}

unsafe fn pentagram_in_slam_phase() -> bool {
    s.pap == PAP_SLAM_INTO_PLAYER_1 || s.pap == PAP_SLAM_INTO_PLAYER_2
}

// ZUN bug: The pentagram is not rendered in the preparation phases.
unsafe fn pentagram_prepare_update(phase_id: i16) {
    if s.boss_phase_frame == SUBPHASE_PREPARE_FRAMES && s.pap == phase_id {
        s.pap = phase_id + 1;
        s.boss_phase_frame = 0;
    }
}

/// One frame of a slam into the player. Returns true once it's done.
unsafe fn pentagram_slam(homing_threshold_from_bottom: pixel_t, move_first: bool) -> bool {
    if (s.boss_phase_frame % PENTAGRAM_INTERVAL) == 0 {
        if s.pentagram.center_y < (PLAYFIELD_BOTTOM - homing_threshold_from_bottom) {
            s.pentagram.aim(player_left, player_bottom());
        }
        s.pentagram.move_if(move_first);
        pentagram_spin(CLOCKWISE);
        s.pentagram.move_if(!move_first);
        pentagram_unput_update_render_at_current_angle();
    }
    s.pentagram.center_y >= (PLAYFIELD_BOTTOM + ((PLAYFIELD_H / 84) * 5))
}

/// The pentagram attacks
unsafe fn phase_13() {
    const GROW_RADIUS: pixel_t = SUBPHASE_TIMEOUT_FRAMES / PENTAGRAM_INTERVAL;
    const GROWN_RADIUS: pixel_t = PENTAGRAM_RADIUS_FINAL + GROW_RADIUS;

    frame_common();
    s.u1 = s.u1.wrapping_add(1);
    for i in 0..EYE_COUNT {
        if (s.u3 & (1 << i)) == (1 << i) {
            eye(i).locked_unput_and_put_8();
        }
    }
    if s.invincible && s.after_hit_frame == 0 {
        s.u3 <<= 1;
        s.after_hit_frame = 1;
        if s.u3 == EF_RESET {
            s.u3 = EF_WEST;
        }
    } else if s.after_hit_frame > 0 {
        let eyes_to_close = if s.u3 == EF_WEST { EF_NORTH } else { s.u3 >> 1 };
        eyes_toggle_and_yokoshima_recolor(
            eyes_to_close,
            s.u3,
            COMPONENT_COUNT as i16,
            COMPONENT_COUNT as i16,
            &mut s.after_hit_frame,
        );
        if s.after_hit_frame >= EYE_TOGGLE_FRAMES {
            s.after_hit_frame = 0;
            s.u1 = 0;
        }
    } else {
        for i in 0..EYE_COUNT {
            if (s.u3 & (1 << i)) != 0 {
                track_player(i);
            }
        }
    }

    if s.u2 == 0 && (s.boss_phase_frame % s.pattern_interval) == 0 && !pentagram_in_slam_phase() {
        for i in 0..PENTAGRAM_POINTS {
            s.angle = iatan2(
                s.pentagram.y[i] - s.pentagram.center_y,
                s.pentagram.x[i] - s.pentagram.center_x,
            ) as u8;
            Pellets.add_single(
                s.pentagram.x[i],
                s.pentagram.y[i],
                s.angle,
                to_sp(3.0),
                PM_REGULAR,
                0,
                0,
                0,
            );
        }
    }

    pentagram_prepare_update(PAP_PREPARE_1);
    pentagram_prepare_update(PAP_PREPARE_2);
    if s.pap == PAP_SPIN_CLOCKWISE_1
        || s.pap == PAP_SPIN_CLOCKWISE_2
        || s.pap == PAP_SPIN_CLOCKWISE_3
    {
        if (s.boss_phase_frame % PENTAGRAM_INTERVAL) == 0 {
            pentagram_spin(CLOCKWISE);
            pentagram_unput_update_render_at_current_angle();
        }
        if s.boss_phase_frame >= SUBPHASE_TIMEOUT_FRAMES {
            s.pap += 1;
            s.boss_phase_frame = 0;
        }
    }
    if s.pap == PAP_SPIN_COUNTERCLOCKWISE_1 || s.pap == PAP_SPIN_COUNTERCLOCKWISE_2 {
        if (s.boss_phase_frame % PENTAGRAM_INTERVAL) == 0 {
            pentagram_spin(COUNTERCLOCKWISE);
            pentagram_unput_update_render_at_current_angle();
        }
        if s.boss_phase_frame >= SUBPHASE_TIMEOUT_FRAMES {
            s.pap += 1;
            s.boss_phase_frame = 0;
            s.pentagram.aim(player_left, player_bottom());
        }
    } else if s.pap == PAP_SLAM_INTO_PLAYER_1 {
        if pentagram_slam(PLAYER_H + 4 + PENTAGRAM_RADIUS_FINAL, false) {
            back_from_13_to_10(PAP_PREPARE_2);
        }
    } else if s.pap == PAP_GROW {
        if (s.boss_phase_frame % PENTAGRAM_INTERVAL) == 0 {
            s.pentagram.radius += 1;
            pentagram_spin(CLOCKWISE);
            pentagram_unput_update_render_at_current_angle();
        }
        if s.boss_phase_frame >= SUBPHASE_TIMEOUT_FRAMES {
            s.pap = PAP_SLAM_INTO_PLAYER_2;
            s.boss_phase_frame = 0;
            s.pentagram.aim(player_left, player_bottom());
        }
    }
    if s.pap == PAP_SLAM_INTO_PLAYER_2 && pentagram_slam(GROWN_RADIUS + (PLAYER_H - 6), true) {
        back_from_13_to_10(PAP_PREPARE_1);
    }
    hit_update_and_render();
    defeat_if_hp_depleted(true);
}

/// Runs one frame of the fight.
pub fn yuugenmagan_main() {
    unsafe {
        Missiles.unput_update_render();

        match s.boss_phase {
            0 => phase_0(),
            1 => {
                // Slow pellets from the lateral eyes
                frame_common();
                eyes_locked_unput_and_put_then_track(EF_WEST | EF_EAST);

                phase_1_pellets_from_lateral();
                hit_update_and_render();
                if s.boss_hp <= HP_PHASE_1_END || s.boss_phase_frame > 1100 {
                    phase_next(2);
                }
            }
            2 => {
                // (13, 13, 5) → (0, 13, 68) → #0DF (cyan)
                eyes_toggle_and_yokoshima_recolor(
                    EF_WEST | EF_EAST,
                    EF_SOUTHWEST | EF_SOUTHEAST,
                    COMPONENT_R as i16,
                    COMPONENT_B as i16,
                    &mut s.boss_phase_frame,
                );
                if s.boss_phase_frame >= EYE_TOGGLE_FRAMES {
                    phase_next(3);
                    s.u2 = 0;
                    s.u3 = 0;
                    s.u1 = 0;
                    show_stage_palette_and_snap();
                    s.pattern_interval = select_for_rank(8, 12, 16, 20); // (unused)
                }
            }
            3 => {
                // Missiles from the southern eyes, whose angles first shift
                // away from Reimu's tracked position and then towards it
                frame_common();
                pattern_missile_pairs_from_south(3, false);
                hit_update_and_render();
                if s.boss_hp <= HP_PHASE_3_END || s.u3 >= 5 {
                    phase_next(4);
                }
            }
            4 => {
                // (0, 13, 68) → (63, 0, 68) → #F0F (magenta)
                eyes_toggle_and_yokoshima_recolor(
                    EF_SOUTHWEST | EF_SOUTHEAST,
                    EF_WEST | EF_EAST,
                    COMPONENT_G as i16,
                    COMPONENT_R as i16,
                    &mut s.boss_phase_frame,
                );
                if s.boss_phase_frame >= EYE_TOGGLE_FRAMES {
                    phase_next(5);
                    s.u2 = 0;
                    s.u3 = 0;
                    s.u1 = 0;
                    show_stage_palette_and_snap();
                    s.pattern_interval = select_for_rank(12, 8, 4, 2);
                    s.angle = 0x00;
                }
            }
            5 => phase_5(),
            6 => {
                // (63, 0, 68) → (0, 0, 68) → #00F (blue)
                eyes_toggle_and_yokoshima_recolor(
                    EF_WEST | EF_EAST,
                    EF_SOUTHWEST | EF_SOUTHEAST,
                    COMPONENT_R as i16,
                    COMPONENT_COUNT as i16,
                    &mut s.boss_phase_frame,
                );
                if s.boss_phase_frame >= EYE_TOGGLE_FRAMES {
                    phase_next(7);
                    s.u2 = 0;
                    s.u3 = 0;
                    s.u1 = 0;
                    s.angle_pentagram = 0x00; // ZUN bloat
                    show_stage_palette_and_snap();
                    s.pattern_interval = select_for_rank(10, 16, 20, 24); // (unused)
                }
            }
            7 => {
                // Missiles from the southern eyes, with (counter)clockwise
                // angle shifts
                frame_common();
                pattern_missile_pairs_from_south(2, true);
                hit_update_and_render();
                if s.boss_hp <= HP_PHASE_7_END || s.u3 > 4 {
                    phase_next(8);
                }
            }
            8 => {
                // (0, 0, 68) → (0, 63, 5) → #0F5 (green, via cyan)
                eyes_toggle_and_yokoshima_recolor(
                    EF_SOUTHWEST | EF_SOUTHEAST,
                    EF_NORTH,
                    COMPONENT_B as i16,
                    COMPONENT_G as i16,
                    &mut s.boss_phase_frame,
                );
                if s.boss_phase_frame >= EYE_TOGGLE_FRAMES {
                    phase_next(9);
                    s.u2 = 0;
                    s.u1 = 0;
                    s.angle_pentagram = 0x00;
                    show_stage_palette_and_snap();
                }
            }
            9 => phase_9(),
            10 => {
                // Prepare pentagram spawning by opening all eyes. Later
                // iterations don't change the color.
                eyes_toggle_and_yokoshima_recolor(
                    EF_NONE,
                    EF_ALL,
                    s.u2,
                    s.u3,
                    &mut s.boss_phase_frame,
                );
                if s.boss_phase_frame >= EYE_TOGGLE_FRAMES {
                    phase_next(11);
                    s.u2 = 0;
                    s.u3 = 31; // ZUN bloat
                    s.u1 = 0;
                    s.angle_pentagram = 0x00; // Finally not redundant.
                    show_stage_palette_and_snap();
                }
            }
            11 => phase_11(),
            12 => phase_12(),
            13 => phase_13(),
            _ => {}
        }
    }
}
