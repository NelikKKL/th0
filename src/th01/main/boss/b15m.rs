//! Port of th01/main/boss/b15m.cpp: Makai Stage 15 Boss - Elis

use super::boss::boss_nop;
use super::defeat::boss_defeat_animate;
use super::entity_a::*;
use super::hit::boss_hit_update_and_render;
use super::palette::*;
use crate::libs::borlandc::dos::delay;
use crate::libs::master_lib::random::{irand, irand_init};
use crate::pc98::*;
use crate::th01::formats::grc::{grc_free, grc_load, grc_put_8, grc_sloppy_unput};
use crate::th01::formats::ptn::{
    ptn_free, ptn_new, ptn_put_rect_noalpha_8, ptn_snap_rect_from_1_8,
};
use crate::th01::formats::ptn_data::{PTN_H, PTN_W};
use crate::th01::hardware::egcrect::{egc_copy_rect_1_to_0_16, egc_copy_rect_1_to_0_16_word_w};
use crate::th01::hardware::egcwave::egc_wave_unput;
use crate::th01::hardware::frmdelay::frame_delay;
use crate::th01::hardware::graph::{graph_accesspage_func, graph_r_line, graph_r_line_unput};
use crate::th01::hardware::input_mf::player_is_hit;
use crate::th01::hardware::scrollup::z_vsync_wait_and_scrollup;
use crate::th01::main::bullet::laser_s::*;
use crate::th01::main::bullet::missile::*;
use crate::th01::main::bullet::pellet::*;
use crate::th01::main::hud::hp::*;
use crate::th01::main::particle::*;
use crate::th01::main::player::player::*;
use crate::th01::main::player::shot::SHOT_W;
use crate::th01::main::playfld::*;
use crate::th01::main::select_r::*;
use crate::th01::main::shape::*;
use crate::th01::main::stage::stageobj::scene_init_and_load;
use crate::th01::math::dir::{x_direction_t, X_LEFT, X_RIGHT};
use crate::th01::math::polar::{polar_x, polar_y};
use crate::th01::math::subpixel::*;
use crate::th01::math::vector::{vector2, vector2_between};
use crate::th01::rank::{rank_t, RANK_LUNATIC};
use crate::th01::resident::{frame_rand, rank};
use crate::th01::snd::mdrv2::{mdrv2_bgm_fade_out_nonblock, mdrv2_se_play};
use crate::th01::sprites::main_grc::*;
use crate::th01::sprites::main_ptn::*;
use crate::th01::sprites::pellet::{PELLET_H, PELLET_W};
use crate::th01::v_colors::V_WHITE;

// Coordinates
// -----------

const GIRL_W: pixel_t = 128;
const GIRL_H: pixel_t = 96;
const BAT_W: pixel_t = 48;
const BAT_H: pixel_t = 32;

const BASE_CENTER_X: screen_x_t = PLAYFIELD_CENTER_X;
const BASE_CENTER_Y: screen_y_t = PLAYFIELD_TOP + ((PLAYFIELD_H / 21) * 5);

const BASE_LEFT: screen_x_t = BASE_CENTER_X - (GIRL_W / 2);
const BASE_TOP: screen_y_t = BASE_CENTER_Y - (GIRL_H / 2);
// -----------

const COL_FX: vc2 = 4;
const COL_ENTRANCE_SPHERE: vc2 = 8;
const FLASH_COLORS: [vc2; 4] = [3, 6, 8, 2];

// Always denotes the last phase that ends with that amount of HP.
const HP_TOTAL: i16 = 14;
const HP_PHASE_1_END: i16 = 10;
const HP_PHASE_3_END: i16 = 6;
const HP_PHASE_5_END: i16 = 0;

// Entities
// --------

const F_GIRL: i16 = 0;
const F_BAT: i16 = 1;

const BAT_CELS: i16 = 3;
const BAT_FRAMES_PER_CEL: i16 = 3;
const BAT_CYCLE_FRAMES: i16 = BAT_CELS * BAT_FRAMES_PER_CEL;
const BAT_SPEED_DIVISOR: i16 = 3;

// ENT_STILL_OR_WAVE
const C_STILL: i16 = 0;
const C_HAND: i16 = 1;
const C_WAVE_1: i16 = 2;
const C_WAVE_2: i16 = 3;
const C_WAVE_3: i16 = 4;

// ENT_ATTACK
const C_PREPARE: i16 = 0;
const C_ATTACK_1: i16 = 1;
const C_ATTACK_2: i16 = 2;

// ENT_BAT
const C_BAT: i16 = 0;

// ENT_STILL_OR_WAVE is [boss_entity_0], ENT_ATTACK is [boss_entity_1], and
// ENT_BAT is [boss_entity_2].
const ENT_STILL: i16 = 0;
const ENT_ATTACK: i16 = 1;

unsafe fn still() -> &'static mut CBossEntity {
    &mut boss_entity_0
}

unsafe fn attack() -> &'static mut CBossEntity {
    &mut boss_entity_1
}

unsafe fn bat() -> &'static mut CBossEntity {
    &mut boss_entity_2
}

/// ENT_STILL or ENT_ATTACK. Passed as an index, since girl_bg_put() accesses
/// the same entities.
unsafe fn entity(ent: i16) -> &'static mut CBossEntity {
    if ent == ENT_STILL {
        still()
    } else {
        attack()
    }
}

/// Which of the two forms' dimensions to use
#[derive(Clone, Copy)]
enum Rel {
    Girl,
    Bat,
}

// Form-relative coordinates
// -------------------------

unsafe fn form_center_x(form: i16) -> screen_x_t {
    if form == F_GIRL {
        still().cur_left + (GIRL_W / 2)
    } else {
        bat().cur_left + (BAT_W / 2)
    }
}

unsafe fn form_center_y(form: i16) -> screen_y_t {
    if form == F_GIRL {
        still().cur_top + (GIRL_H / 2)
    } else {
        bat().cur_top + (BAT_H / 2)
    }
}

/// (left, top, w, h), already converted to the format of
/// CShots::hittest_boss()
unsafe fn form_shot_hitbox(form: i16) -> (screen_x_t, screen_y_t, pixel_t, pixel_t) {
    if form == F_GIRL {
        (
            still().cur_left + (GIRL_W / 4),
            still().cur_top + (GIRL_H / 3),
            ((GIRL_W / 8) * 5) - SHOT_W,
            ((GIRL_H / 3) * 2) - SHOT_W,
        )
    } else {
        (
            bat().cur_left,
            bat().cur_left, // ZUN quirk: Should be cur_top
            BAT_W - SHOT_W,
            ((BAT_H * 3) / 2) - SHOT_W,
        )
    }
}

unsafe fn girl_lefteye_x() -> screen_x_t {
    still().cur_left + 60
}

unsafe fn girl_lefteye_y() -> screen_y_t {
    still().cur_top + 28
}

unsafe fn girl_wing_left_center_x() -> screen_x_t {
    form_center_x(F_GIRL) - 38
}

unsafe fn girl_wing_right_center_x() -> screen_x_t {
    form_center_x(F_GIRL) + 40
}

unsafe fn girl_wing_center_y() -> screen_y_t {
    form_center_y(F_GIRL) - 4
}

unsafe fn form_fire_group(form: i16, group: pellet_group_t, speed: f32) {
    Pellets.add_group(
        form_center_x(form) - (PELLET_W / 2),
        form_center_y(form) - (PELLET_H / 2),
        group,
        to_sp(speed),
    );
}
// -------------------------

// Surround area
// -------------
// Common bullet spawn area around Elis.

const SURROUND_AREA_W: pixel_t = (PLAYFIELD_W * 3) / 10;
const SURROUND_AREA_H: pixel_t = (PLAYFIELD_H * 8) / 21;

unsafe fn surround_random_left(rel: Rel) -> screen_x_t {
    let (left, w) = match rel {
        Rel::Girl => (still().cur_left, GIRL_W),
        Rel::Bat => (bat().cur_left, BAT_W),
    };
    (left + (irand() % SURROUND_AREA_W)) - ((SURROUND_AREA_W - w) / 2)
}

unsafe fn surround_random_top(rel: Rel) -> screen_y_t {
    let (top, offset_y) = match rel {
        // Not centered
        Rel::Girl => (still().cur_top, -(SURROUND_AREA_H - GIRL_H)),
        // Centered
        Rel::Bat => (bat().cur_top, -((SURROUND_AREA_H - BAT_H) / 2)),
    };
    (top + (irand() % SURROUND_AREA_H)) + offset_y
}
// -------------

// Random teleport and bat movement coordinates
// --------------------------------------------

fn elis_playfield_random_left() -> screen_x_t {
    PLAYFIELD_LEFT + (irand() % (PLAYFIELD_W - GIRL_W))
}

fn elis_playfield_random_top() -> screen_y_t {
    playfield_rand_y(0.0, 17.0 / 42.0)
}
// --------------------------------------------

// .GRC entities
// -------------

const RIFT_CELS: i16 = 2;
const C_SPHERE_SMALL: i16 = 1;
const C_SPHERE_MEDIUM: i16 = 2;
const C_SPHERE_LARGE: i16 = 3;
const C_RIFT: i16 = 4;

/// `EntitiesTopleft<N>`
#[derive(Clone, Copy)]
struct Topleft<const N: usize> {
    left: [screen_x_t; N],
    top: [screen_y_t; N],
}

impl<const N: usize> Topleft<N> {
    const fn new() -> Self {
        Topleft { left: [0; N], top: [0; N] }
    }
}

fn grc_entity_put(left: screen_x_t, top: screen_y_t, cel: i16, col: vc2) {
    grc_put_8(left, top, GRC_SLOT_BOSS_1, cel, col);
}

fn sphere_put(left: screen_x_t, top: screen_y_t, cel: i16) {
    grc_entity_put(left, top, cel, COL_ENTRANCE_SPHERE);
}

unsafe fn rifts_update_and_render(
    rifts: &mut Topleft<5>,
    ent: Rel,
    frame: i16,
    start_frame: i16,
    end_frame: i16,
    col: impl Fn() -> vc2,
) {
    if !(frame >= start_frame && frame <= end_frame && (frame % 4) == 0) {
        return;
    }
    for i in 0..5 {
        // Unblit
        if frame > start_frame {
            grc_sloppy_unput(rifts.left[i], rifts.top[i]);
        }

        // Initialize
        if (frame % 16) == ((i as i16 * 4) % 16) || frame == start_frame {
            rifts.left[i] = surround_random_left(ent);
            rifts.top[i] = surround_random_top(ent);
        }

        // Render
        if frame < end_frame {
            let cel = irand() % RIFT_CELS;
            grc_entity_put(rifts.left[i], rifts.top[i], C_RIFT + cel, col());
        }
    }
    mdrv2_se_play(7);
}
// -------------

// Shared big circle
// -----------------

const BIGCIRCLE_RADIUS: pixel_t = (GIRL_W * 2) / 2;

/// `StarCircle`
#[derive(Clone, Copy)]
struct Circle {
    angle: u8,
    frame: i16,
}

const CIRCLE_INIT: Circle = Circle { angle: 0, frame: 0 };

unsafe fn starcircle_center() -> (screen_x_t, screen_y_t) {
    (form_center_x(F_GIRL), form_center_y(F_GIRL))
}

fn bigcircle_sloppy_unput(center: (screen_x_t, screen_y_t)) {
    shape_circle_sloppy_unput(center.0, center.1, BIGCIRCLE_RADIUS, 0x01);
}

fn bigcircle_put_arc(
    center: (screen_x_t, screen_y_t),
    angle_start: u8,
    angle_end: u8,
    col: vc2,
) {
    shape_ellipse_arc_put(
        center.0,
        center.1,
        BIGCIRCLE_RADIUS,
        BIGCIRCLE_RADIUS,
        col,
        0x01,
        angle_start,
        angle_end,
    );
}

fn bigcircle_put(center: (screen_x_t, screen_y_t), col: vc2) {
    bigcircle_put_arc(center, 0x00, 0xFF, col);
}

fn bigcircle_summon_update_and_render(
    circle: &mut Circle,
    center: (screen_x_t, screen_y_t),
    q4_offset_end: u8,
) {
    for (start, end) in [(0x00, q4_offset_end), (0x40, 0x42), (0x80, 0x82), (0xC0, 0xC2)] {
        bigcircle_put_arc(
            center,
            circle.angle.wrapping_add(start),
            circle.angle.wrapping_add(end),
            V_WHITE,
        );
    }
    circle.angle = circle.angle.wrapping_add(0x02);
}

fn bigcircle_summon_done(circle: &Circle) -> bool {
    circle.angle >= (0x100 / 4) as u8
}

/// Renders a frame of the summon and flash animation. Returns true once it is
/// done.
unsafe fn bigcircle_summon_and_flash(
    circle: &mut Circle,
    start_frame: i16,
    q4_offset_end: u8,
) -> bool {
    let frame = s.boss_phase_frame;
    if frame >= start_frame && (frame % 2) == 0 && circle.frame == 0 {
        if frame == start_frame {
            mdrv2_se_play(8);
        }
        bigcircle_summon_update_and_render(circle, starcircle_center(), q4_offset_end);
        if bigcircle_summon_done(circle) {
            bigcircle_sloppy_unput(starcircle_center()); // ZUN bloat

            // Also looks redundant, but we might have unblitted parts of the
            // circle during the summon animation…
            bigcircle_put(starcircle_center(), V_WHITE);

            circle.frame = 1;
            ent_unput_and_put_both(ENT_STILL, 1, C_STILL, true);
        }
    } else if circle.frame != 0 && circle.frame < 40 {
        circle.frame += 1;
        if (circle.frame % 8) == 0 {
            bigcircle_sloppy_unput(starcircle_center()); // ZUN bloat
            bigcircle_put(starcircle_center(), COL_FX);
        } else if (circle.frame % 8) == 4 {
            bigcircle_sloppy_unput(starcircle_center()); // ZUN bloat
            bigcircle_put(starcircle_center(), V_WHITE);
        }
    } else {
        return circle.frame != 0;
    }
    false
}
// -----------------

// .PTN
// ----

const PTN_SLOT_BG_ENT: main_ptn_slot_t = PTN_SLOT_BOSS_1;
const PTN_SLOT_MISSILE: main_ptn_slot_t = PTN_SLOT_BOSS_2;
// ----

/// `bg_func_init()`. [u] is 1 for ENT_STILL_OR_WAVE, and 2 for ENT_ATTACK.
unsafe fn bg_func_init(u: i16) -> (screen_x_t, screen_y_t) {
    attack().pos_cur_set(still().cur_left, still().cur_top);
    if u == 1 {
        (still().cur_left, still().cur_top)
    } else {
        (attack().cur_left, attack().cur_top)
    }
}

unsafe fn girl_bg_snap(u: i16) {
    let (left, top) = bg_func_init(u);
    let mut image = 0;
    ptn_snap_rect_from_1_8(left, top, GIRL_W, GIRL_H, PTN_SLOT_BG_ENT, &mut image);
}

unsafe fn girl_bg_put(u: i16) {
    let mut image = 0;
    let (left, top) = bg_func_init(u);
    ptn_put_rect_noalpha_8(left, top, GIRL_W, GIRL_H, PTN_SLOT_BG_ENT, &mut image);
}

// [unput_0] should theoretically always be `true`. Making sure that both VRAM
// pages are identical avoids visual glitches from blitting cels with different
// transparent areas on top of each other…
unsafe fn ent_unput_and_put_both(ent: i16, u: i16, cel: i16, unput_0: bool) {
    graph_accesspage_func(1);
    girl_bg_put(u);
    entity(ent).unlock_put_image_lock_8(cel);
    graph_accesspage_func(0);
    if unput_0 {
        girl_bg_put(u);
    }
    entity(ent).unlock_put_image_lock_8(cel);
}

unsafe fn ent_put_both(ent: i16, cel: i16) {
    graph_accesspage_func(1);
    entity(ent).unlock_put_image_lock_8(cel);
    graph_accesspage_func(0);
    entity(ent).unlock_put_image_lock_8(cel);
}

unsafe fn ent_wave_put(ent: &CBossEntity, cel: i16, len: i16, amp: pixel_t, phase: i16) {
    ent.wave_put(ent.cur_left, ent.cur_top, cel, len, amp, phase);
}

unsafe fn ent_wave_sloppy_unput(ent: &CBossEntity, len: i16, amp: pixel_t, phase: i16) {
    egc_wave_unput(ent.cur_left, ent.cur_top, len, amp, phase, ent.w_aligned(), ent.h);
}

unsafe fn ent_attack_render() {
    if (s.boss_phase_frame % 8) == 0 {
        ent_unput_and_put_both(ENT_ATTACK, 2, C_ATTACK_1, true);
    } else if (s.boss_phase_frame % 8) == 4 {
        ent_put_both(ENT_ATTACK, C_ATTACK_2);
    }
}

// State
// -----

const CHOOSE_NEW: i16 = 0;

// Return values of the Star of David phases
const SP_STAR_OF_DAVID: i16 = 0;
const SP_PATTERN: i16 = 1;

const P5_PATTERN: bool = false;
const P5_TRANSFORM: bool = true;

const SPHERE_COUNT: usize = 10;

/// Everything the original keeps in global or `static` variables.
#[derive(Clone, Copy)]
struct State {
    boss_phase: i8,
    boss_phase_frame: i16,
    boss_hp: i16,
    invincibility_frame: i16,
    invincible: bool,
    /// `phase.cur.pattern` or `phase.cur.form`
    cur: i16,
    teleport_done: bool,
    form: i16,
    bat_velocity_x: pixel_t,
    bat_velocity_y: pixel_t,
    initial_hp_rendered: bool,

    // `pattern_state`
    pattern_state: i16,
    pattern_group: pellet_group_t,

    teleport_stars: Topleft<5>,
    laser_circle_radius: pixel_t,
    laser_direction: x_direction_t,
    missile_rifts: Topleft<5>,
    circle_pellets: Circle,
    circle_star_of_david: Circle,
    phase_3_cur: i16,
    spheres: Topleft<SPHERE_COUNT>,
    random_rifts: Topleft<5>,
    rifts_to_bat: Topleft<5>,
    rifts_to_girl: Topleft<5>,
    bat_target_left: screen_x_t,
    bat_target_top: screen_y_t,
    bat_frames_until_target: i16,
    safety_circle: Circle,
    safety_target_left: screen_x_t,
    circle_lasers: Circle,
    girl_pattern_cur: i16,
    girl_subphase: i16,
    subphase_5: bool,
    bat_pattern_cur: i16,
}

const STATE_INIT: State = State {
    boss_phase: 0,
    boss_phase_frame: 0,
    boss_hp: 0,
    invincibility_frame: 0,
    invincible: false,
    cur: CHOOSE_NEW,
    teleport_done: false,
    form: F_GIRL,
    bat_velocity_x: 0,
    bat_velocity_y: 0,
    initial_hp_rendered: false,
    pattern_state: 0,
    pattern_group: PG_NONE,
    teleport_stars: Topleft::new(),
    laser_circle_radius: 0,
    laser_direction: X_RIGHT,
    missile_rifts: Topleft::new(),
    circle_pellets: CIRCLE_INIT,
    circle_star_of_david: CIRCLE_INIT,
    phase_3_cur: CHOOSE_NEW,
    spheres: Topleft::new(),
    random_rifts: Topleft::new(),
    rifts_to_bat: Topleft::new(),
    rifts_to_girl: Topleft::new(),
    bat_target_left: 0,
    bat_target_top: 0,
    bat_frames_until_target: 0,
    safety_circle: CIRCLE_INIT,
    safety_target_left: 0,
    circle_lasers: CIRCLE_INIT,
    girl_pattern_cur: CHOOSE_NEW,
    girl_subphase: SP_STAR_OF_DAVID,
    subphase_5: P5_PATTERN,
    bat_pattern_cur: CHOOSE_NEW,
};

static mut s: State = STATE_INIT;
// -----

pub fn elis_phase() -> i8 {
    unsafe { s.boss_phase }
}

pub fn elis_hp() -> i16 {
    unsafe { s.boss_hp }
}

pub fn elis_load() {
    unsafe {
        // The original gets all of this from being a freshly started process.
        s = STATE_INIT;
        boss_entity_0 = CBossEntity::new();
        boss_entity_1 = CBossEntity::new();
        boss_entity_2 = CBossEntity::new();

        pellet_interlace = true;
        Pellets.unknown_seven = 7;

        still().load("boss5.bos", 0);
        attack().load("boss5_2.bos", 1);
        bat().load("boss5_3.bos", 2);
    }
    grc_load(GRC_SLOT_BOSS_1, "boss5_gr.grc");
    ptn_new(PTN_SLOT_BG_ENT, (GIRL_W / PTN_W) * (GIRL_H / PTN_H));
    unsafe {
        Missiles.load(PTN_SLOT_MISSILE);
        Missiles.reset();
    }

    // ZUN bloat: The actual palette is captured later on in elis_main().
    boss_palette_snap();

    elis_setup();

    // ZUN bloat: Redundant, no particles are shown in this fight.
    particles_unput_update_render(PO_INITIALIZE, V_WHITE);
}

pub fn elis_setup() {
    unsafe {
        still().pos_set(BASE_LEFT, BASE_TOP, 48);
        // ZUN bloat: These two are redundant.
        attack().pos_set(BASE_LEFT, BASE_TOP, 48);
        bat().pos_set(BASE_LEFT, BASE_TOP, 48);

        still().hitbox_orb_set((GIRL_W / 8) * 1, -4, (GIRL_W / 8) * 7, (GIRL_H / 6) * 5);
        // Note that [ent_attack] doesn't receive a hitbox!
        bat().hitbox_orb_set(-8, -8, BAT_W + 8, BAT_H + 8);

        s.boss_phase = 0;
        s.boss_phase_frame = 0;

        // Same HP and phase settings as Kikuri.
        s.boss_hp = HP_TOTAL;
        hud_hp_first_white = HP_PHASE_1_END as u16;
        hud_hp_first_redwhite = HP_PHASE_3_END as u16;

        irand_init(frame_rand);
        boss_post_defeat_palette = Palette4 {
            colors: [RGB4 { r: 0, g: 0, b: 0 }; COLOR_COUNT],
        };
    }
}

pub fn elis_free() {
    bos_entity_free(0);
    bos_entity_free(1);
    bos_entity_free(2);
    grc_free(GRC_SLOT_BOSS_1);
    ptn_free(PTN_SLOT_BG_ENT);
    ptn_free(PTN_SLOT_MISSILE);
}

/// Returns true once the teleport to the target position is done.
unsafe fn wave_teleport(target_left: screen_x_t, target_top: screen_y_t) -> bool {
    attack().pos_cur_set(still().cur_left, still().cur_top);

    // Wave sprite
    let frame = s.boss_phase_frame;
    if frame == 20 {
        graph_accesspage_func(1);
        girl_bg_put(1);
        graph_accesspage_func(0);
        still().unlock_put_image_lock_8(C_WAVE_1);
        still().hitbox_orb_inactive = true;
    } else if frame == 28 {
        girl_bg_put(1);
        still().unlock_put_image_lock_8(C_WAVE_2);
        still().hitbox_orb_inactive = true;
    } else if frame == 36 {
        still().hitbox_orb_inactive = true;
        girl_bg_put(1);
        still().unlock_put_image_lock_8(C_WAVE_3);
    } else if frame == 44 {
        still().hitbox_orb_inactive = true;
        egc_copy_rect_1_to_0_16(still().cur_left, still().cur_top, GIRL_W, GIRL_H);
    } else if frame == 52 {
        still().hitbox_orb_inactive = true;
        still().pos_cur_set(target_left, target_top);
        girl_bg_snap(1);
        girl_bg_put(1); // unnecessary
        still().unlock_put_image_lock_8(C_WAVE_3);
    } else if frame == 60 {
        still().hitbox_orb_inactive = true;
        girl_bg_put(1);
        still().unlock_put_image_lock_8(C_WAVE_2);
    } else if frame == 68 {
        still().hitbox_orb_inactive = true;
        girl_bg_put(1);
        still().unlock_put_image_lock_8(C_WAVE_1);
    } else if frame == 76 {
        still().hitbox_orb_inactive = false;
        graph_accesspage_func(1);
        still().unlock_put_image_lock_8(C_STILL);
        graph_accesspage_func(0);
        still().unlock_put_image_lock_8(C_STILL);
    } else if frame > 80 {
        s.boss_phase_frame = 0;
        return true;
    }

    // Stars
    if (frame % 4) != 0 {
        return false;
    }

    for i in 0..5 {
        let mut left = s.teleport_stars.left[i];
        let mut top = s.teleport_stars.top[i];
        if frame > 4 {
            egc_copy_rect_1_to_0_16_word_w(left, top, 8, 8);
        }
        if frame < 40 || frame > 52 {
            left = surround_random_left(Rel::Girl);
            top = surround_random_top(Rel::Girl);
        } else {
            left += (surround_random_left(Rel::Girl) - left) / 3;
            top += (surround_random_top(Rel::Girl) - top) / 3;
        }
        if frame < 68 {
            shape8x8_star_put(left, top, 2);
        }
        s.teleport_stars.left[i] = left;
        s.teleport_stars.top[i] = top;
    }
    false
}

// Phase 1 patterns
// ----------------

unsafe fn pattern_11_lasers_across() -> i16 {
    const INTERVAL: i16 = 10;

    let circle_x = form_center_x(F_GIRL);
    let circle_y = still().cur_top + (GIRL_H / 3);

    let frame = s.boss_phase_frame;
    if frame == 50 {
        s.laser_direction = irand() % 2;
        ent_unput_and_put_both(ENT_STILL, 1, C_HAND, false);
        s.pattern_state = select_laser_speed_for_rank(6.25, 6.875, 7.5, 8.125);
    } else if frame == 60 {
        shape_circle_put(circle_x, circle_y, GIRL_W / 4, COL_FX, 0x02);
        s.laser_circle_radius = GIRL_W / 4;
    } else if frame < 120 && frame > 60 && (frame % 2) == 0 {
        shape_circle_sloppy_unput(circle_x, circle_y, s.laser_circle_radius, 0x02);
        s.laser_circle_radius += 8;
        let angle_step = if frame < 100 {
            0x02
        } else if frame < 110 {
            0x08
        } else {
            0x20
        };
        shape_circle_put(circle_x, circle_y, s.laser_circle_radius, COL_FX, angle_step);
    } else if frame == 120 {
        shape_circle_sloppy_unput(circle_x, circle_y, s.laser_circle_radius, 0x20);
    } else if frame == 150 {
        ent_unput_and_put_both(ENT_STILL, 1, C_STILL, false);
    }

    if frame >= 70 && (frame % INTERVAL) == 0 {
        let offset = ((frame - 70) / INTERVAL).wrapping_mul(PLAYFIELD_W / 10);
        let target_left = if s.laser_direction == X_RIGHT {
            PLAYFIELD_LEFT + offset
        } else {
            PLAYFIELD_RIGHT - offset
        };
        shootout_lasers[(frame / INTERVAL) as usize % SHOOTOUT_LASER_COUNT].spawn(
            girl_lefteye_x(),
            girl_lefteye_y(),
            target_left,
            PLAYFIELD_BOTTOM,
            s.pattern_state,
            V_WHITE,
            25,
            4,
        );
        mdrv2_se_play(6);

        // <= instead of < is why this pattern actually fires 11 lasers rather
        // than the 10 you might guess from looking at the target calculation
        // above.
        if (s.laser_direction == X_RIGHT && target_left >= PLAYFIELD_RIGHT)
            || (s.laser_direction == X_LEFT && target_left <= PLAYFIELD_LEFT)
        {
            s.boss_phase_frame = 0;
            return CHOOSE_NEW;
        }
    }
    1
}

unsafe fn pattern_random_downwards_missiles() -> i16 {
    if s.boss_phase_frame == 50 {
        ent_unput_and_put_both(ENT_STILL, 1, C_HAND, false);
        s.pattern_state = select_for_rank(0x0F, 0x15, 0x19, 0x1D); // angle range
    }

    // That's quite the brave placement for this branch...
    if s.boss_phase_frame > 60 && (s.boss_phase_frame % 3) == 0 {
        let i = (irand() % 5) as usize;
        let angle = ((irand() % s.pattern_state) - ((s.pattern_state - 0x01) / 2) + 0x40) as u8;
        let mut velocity_x: pixel_t = 0;
        let mut velocity_y: pixel_t = 0;
        vector2(&mut velocity_x, &mut velocity_y, 7, angle);
        Missiles.add(
            s.missile_rifts.left[i],
            s.missile_rifts.top[i],
            velocity_x,
            velocity_y,
        );
    }

    rifts_update_and_render(
        &mut s.missile_rifts,
        Rel::Girl,
        s.boss_phase_frame,
        60,
        160,
        || COL_FX,
    );

    if s.boss_phase_frame > 170 {
        s.boss_phase_frame = 0;
        return CHOOSE_NEW;
    }
    2
}

unsafe fn pattern_pellets_along_circle() -> i16 {
    let mut circle = s.circle_pellets;
    if s.boss_phase_frame < 10 {
        circle.frame = 0;
    }
    if s.boss_phase_frame == 50 {
        ent_unput_and_put_both(ENT_STILL, 1, C_HAND, false);
        circle.angle = 0x00;
        s.pattern_group = select_for_rank(
            PG_1_AIMED,
            PG_1_RANDOM_NARROW_AIMED,
            PG_3_SPREAD_WIDE_AIMED,
            // This will spawn (32 * 5) = 160 pellets, which is 60 more than
            // the original PELLET_COUNT.
            PG_5_SPREAD_NARROW_AIMED,
        );
    }

    // ZUN quirk: The original passes 0.05 as the end offset of quadrant IV,
    // which truncates to 0, so nothing is drawn there.
    if bigcircle_summon_and_flash(&mut circle, 60, 0) {
        bigcircle_sloppy_unput(starcircle_center());
        circle.angle = 0x00;
        for _ in 0..32 {
            // lefteye?!
            let left = polar_x(girl_lefteye_x(), BIGCIRCLE_RADIUS, circle.angle as i32);
            let top = polar_y(form_center_y(F_GIRL), BIGCIRCLE_RADIUS, circle.angle as i32);
            Pellets.add_group(left, top, s.pattern_group, to_sp(0.25));
            circle.angle = circle.angle.wrapping_add((0x100 / 32) as u8);
        }
        s.boss_phase_frame = 0;
        circle.frame = 0;
        s.circle_pellets = circle;
        return CHOOSE_NEW;
    }
    s.circle_pellets = circle;
    3
}

unsafe fn phase_1(id: i16) -> i16 {
    match id {
        // Note that this includes [CHOOSE_NEW]. Due to how
        // phase_frame_common() switches between patterns and teleporting,
        // this adds a 25% chance of Elis skipping an attack cycle and
        // teleporting again.
        CHOOSE_NEW => irand() % 4,
        1 => pattern_11_lasers_across(),
        2 => pattern_random_downwards_missiles(),
        3 => pattern_pellets_along_circle(),
        _ => CHOOSE_NEW,
    }
}
// ----------------

// Star of David
// -------------

// Lines between these angles on the star circle
const STAR_OF_DAVID_LINES: [(i16, i16); 6] = [
    (-0x40, 0x16),
    (-0x40, 0x6A),
    (0x16, 0x6A),
    (0x40, -0x6A),
    (0x40, -0x16),
    (-0x6A, -0x16),
];

unsafe fn starcircle_point(angle: i16) -> (screen_x_t, screen_y_t) {
    let angle = (angle as u8) as i32;
    (
        polar_x(form_center_x(F_GIRL), BIGCIRCLE_RADIUS, angle),
        polar_y(form_center_y(F_GIRL), BIGCIRCLE_RADIUS, angle),
    )
}

unsafe fn star_of_david_put(col: vc2) {
    for (a, b) in STAR_OF_DAVID_LINES {
        let p1 = starcircle_point(a);
        let p2 = starcircle_point(b);
        graph_r_line(p1.0, p1.1, p2.0, p2.1, col);
    }
}

unsafe fn star_of_david_unput() {
    for (a, b) in STAR_OF_DAVID_LINES {
        let p1 = starcircle_point(a);
        let p2 = starcircle_point(b);
        graph_r_line_unput(p1.0, p1.1, p2.0, p2.1);
    }
}

/// Renders a frame of the Star of David summon/flash animation in front of a
/// danmaku pattern.
unsafe fn star_of_david() -> i16 {
    let mut circle = s.circle_star_of_david;
    if s.boss_phase_frame < 5 {
        circle.frame = 0;
        circle.angle = 0x00;
    }

    if s.boss_phase_frame < 10 {
        s.circle_star_of_david = circle;
        return SP_STAR_OF_DAVID;
    }
    if s.boss_phase_frame == 10 {
        ent_unput_and_put_both(ENT_ATTACK, 2, C_PREPARE, true);
        circle.angle = 0x00;
        circle.frame = 0;
    }
    if s.boss_phase_frame >= 10 && (s.boss_phase_frame % 2) == 0 && circle.frame == 0 {
        if s.boss_phase_frame == 10 {
            mdrv2_se_play(8);
        }
        bigcircle_summon_update_and_render(&mut circle, starcircle_center(), 0x02);
        if bigcircle_summon_done(&circle) {
            circle.frame = 1;
            bigcircle_sloppy_unput(starcircle_center()); // ZUN bloat
            bigcircle_put(starcircle_center(), V_WHITE);
        }
    } else if bigcircle_summon_done(&circle) {
        circle.frame += 1;
        if circle.frame == 10 {
            star_of_david_put(V_WHITE);
        }
        if circle.frame > 20 && (circle.frame % 4) == 0 {
            star_of_david_put(COL_FX);
            bigcircle_put(starcircle_center(), COL_FX);
        } else if circle.frame > 20 && (circle.frame % 4) == 2 {
            star_of_david_put(V_WHITE);
            bigcircle_put(starcircle_center(), V_WHITE);
        }
        if circle.frame > 60 {
            star_of_david_unput();
            bigcircle_sloppy_unput(starcircle_center());
            s.boss_phase_frame = 0;
            circle.angle = 0x00;
            circle.frame = 0;
            s.circle_star_of_david = circle;
            return SP_PATTERN;
        }
    }
    s.circle_star_of_david = circle;
    SP_STAR_OF_DAVID
}
// -------------

// Phase 3 patterns
// ----------------

unsafe fn fire_ring(angle_offset: u8, speed: f32) {
    let ring = s.pattern_state;
    for i in 0..ring {
        Pellets.add_single(
            form_center_x(F_GIRL) - (PELLET_W / 2),
            form_center_y(F_GIRL) - (PELLET_H / 2),
            (((0x100 / ring) * i) as u8).wrapping_add(angle_offset),
            to_sp(speed),
            PM_REGULAR,
            0,
            0,
            0,
        );
    }
}

unsafe fn pattern_curved_5_stack_rings() -> i16 {
    ent_attack_render();
    let frame = s.boss_phase_frame;
    if frame == 10 {
        s.pattern_state = select_for_rank(14, 16, 18, 20); // ring size
        fire_ring(0x00, 3.0);
    } else if frame == 16 {
        fire_ring(0x02, 3.375);
    } else if frame == 24 {
        fire_ring(0x04, 4.0);
    } else if frame == 32 {
        fire_ring(0x06, 4.5);
    } else if frame == 40 {
        fire_ring(0x08, 5.0);
    } else if frame > 60 {
        s.boss_phase_frame = 0;

        // ZUN bug: A completely unnecessary unblitting call that doesn't even
        // switch back to VRAM page 0.
        graph_accesspage_func(1);
        girl_bg_put(2);

        return CHOOSE_NEW;
    }
    1
}

unsafe fn sphere_column_w(edge: screen_x_t) -> pixel_t {
    (edge - still().cur_left) / (SPHERE_COUNT as i16)
}

unsafe fn sphere_row_h(edge: screen_y_t) -> pixel_t {
    (((irand() % edge) + edge) - still().cur_top) / (SPHERE_COUNT as i16)
}

unsafe fn pattern_clusters_from_spheres() -> i16 {
    const INTERVAL: i16 = 10;
    const SPHERE_FRAMES: i16 = SPHERE_COUNT as i16 * INTERVAL;
    const SPHERE_W: pixel_t = 32;
    const SPHERE_H: pixel_t = 32;

    // Spheres spawned, start firing
    const KEYFRAME_FIRE: i16 = SPHERE_FRAMES;
    // Spheres start being removed
    const KEYFRAME_REMOVE: i16 = KEYFRAME_FIRE + 30;
    // All spheres fired
    const KEYFRAME_FIRE_DONE: i16 = KEYFRAME_FIRE + SPHERE_FRAMES;
    // All spheres removed
    const KEYFRAME_REMOVE_DONE: i16 = KEYFRAME_REMOVE + SPHERE_FRAMES;
    const KEYFRAME_DONE: i16 = KEYFRAME_REMOVE_DONE + 20;

    ent_attack_render();
    let frame = s.boss_phase_frame;
    if frame <= KEYFRAME_FIRE && (frame % INTERVAL) == 0 {
        let sphere_i = frame / INTERVAL;
        if sphere_i >= 1 {
            let i = (sphere_i - 1) as usize;
            let edge = if still().cur_left < BASE_LEFT {
                PLAYFIELD_RIGHT - SPHERE_W
            } else {
                PLAYFIELD_LEFT
            };
            s.spheres.left[i] = sphere_i.wrapping_mul(sphere_column_w(edge))
                + (form_center_x(F_GIRL) - (SPHERE_W / 2));
            s.spheres.top[i] = sphere_i
                .wrapping_mul(sphere_row_h(playfield_fraction_y(25.0 / 42.0)))
                + (form_center_y(F_GIRL) - (SPHERE_H / 2));
        }

        // We might have unblitted some of the earlier sprites during the
        // previous interval...
        for i in 0..sphere_i as usize {
            grc_entity_put(s.spheres.left[i], s.spheres.top[i], C_SPHERE_LARGE, COL_FX);
        }
    } else if frame > KEYFRAME_FIRE && frame <= KEYFRAME_REMOVE_DONE && (frame % INTERVAL) == 0
    {
        if frame <= KEYFRAME_FIRE_DONE {
            let sphere_i = ((frame - KEYFRAME_FIRE) / INTERVAL) as usize;

            mdrv2_se_play(7);

            // ZUN bug: This will only really be visible in the bad case where
            // the sphere has been accidentally unblitted before.
            grc_entity_put(
                s.spheres.left[sphere_i - 1],
                s.spheres.top[sphere_i - 1],
                C_RIFT,
                COL_FX,
            );

            for i in sphere_i..SPHERE_COUNT {
                grc_entity_put(s.spheres.left[i], s.spheres.top[i], C_SPHERE_LARGE, COL_FX);
            }

            s.pattern_state = select_for_rank(5, 7, 9, 13); // count
            for _ in 0..s.pattern_state {
                let angle = (irand() & 0x7F) as u8;
                let speed: subpixel_t =
                    irand().wrapping_add(to_sp(1.5)) & (to_sp(4.0) - 1);
                Pellets.add_single(
                    s.spheres.left[sphere_i - 1],
                    s.spheres.top[sphere_i - 1],
                    angle,
                    speed,
                    PM_REGULAR,
                    0,
                    0,
                    0,
                );
            }
        }
        if frame > KEYFRAME_REMOVE {
            let i = (((frame - KEYFRAME_REMOVE) / INTERVAL) - 1) as usize;
            grc_sloppy_unput(s.spheres.left[i], s.spheres.top[i]);
        }
    } else if frame > KEYFRAME_DONE {
        s.boss_phase_frame = 0;
        return CHOOSE_NEW;
    }
    2
}

unsafe fn pattern_random_from_rifts() -> i16 {
    const KEYFRAME_0: i16 = 60; // Firing down
    const KEYFRAME_1: i16 = 120; // Firing in all directions
    const KEYFRAME_2: i16 = 200; // No more firing
    const KEYFRAME_3: i16 = 220; // Pattern done

    ent_attack_render();
    let frame = s.boss_phase_frame;
    if frame == (KEYFRAME_0 / 2) {
        s.pattern_state = select_for_rank(6, 3, 2, 2); // interval
    }

    // That's quite the brave placement for this branch...
    if frame > KEYFRAME_0 && (frame % s.pattern_state) == 0 && frame < KEYFRAME_1 {
        let i = (irand() % 5) as usize;
        let angle = ((irand() % 0x15) + 0x36) as u8;
        Pellets.add_single(
            s.random_rifts.left[i],
            s.random_rifts.top[i],
            angle,
            to_sp(6.0),
            PM_REGULAR,
            0,
            0,
            0,
        );
    } else if frame >= KEYFRAME_1 && frame < KEYFRAME_2 {
        let i = (irand() % 5) as usize;
        let mut angle = ((irand() % 0x15) + 0x36) as u8;
        let angle_offset: u8 = if (irand() & 1) != 0 {
            (frame - KEYFRAME_1) as u8
        } else {
            (-(frame - KEYFRAME_1)) as u8
        };
        angle = angle.wrapping_mul(angle_offset / 2);
        Pellets.add_single(
            s.random_rifts.left[i],
            s.random_rifts.top[i],
            angle,
            to_sp(6.0),
            PM_REGULAR,
            0,
            0,
            0,
        );
    }

    rifts_update_and_render(
        &mut s.random_rifts,
        Rel::Girl,
        s.boss_phase_frame,
        KEYFRAME_0,
        KEYFRAME_2,
        || COL_FX,
    );

    if s.boss_phase_frame > KEYFRAME_3 {
        s.boss_phase_frame = 0;
        return CHOOSE_NEW;
    }
    3
}

/// Calls the Star of David animation first, then the pattern.
unsafe fn star_of_david_then(id: i16, pattern: unsafe fn() -> i16) -> i16 {
    if s.phase_3_cur == 0 {
        s.phase_3_cur = star_of_david(); // != SP_STAR_OF_DAVID
        return id;
    }
    s.phase_3_cur = pattern();
    s.phase_3_cur
}

unsafe fn phase_3(id: i16) -> i16 {
    if id == 99 {
        s.phase_3_cur = CHOOSE_NEW;
        return CHOOSE_NEW;
    }

    match id {
        // Same 25% chance of skipping an attack cycle as in phase 1.
        CHOOSE_NEW => irand() % 4,
        1 => star_of_david_then(1, pattern_curved_5_stack_rings),
        2 => star_of_david_then(2, pattern_clusters_from_spheres),
        3 => star_of_david_then(3, pattern_random_from_rifts),
        _ => CHOOSE_NEW,
    }
}
// ----------------

// Transformations
// ---------------

const TRANSFORM_START_FRAME: i16 = 20;
const TRANSFORM_END_FRAME: i16 = 100;

fn random_color() -> vc2 {
    (irand() as usize % COLOR_COUNT) as vc2
}

unsafe fn transform_shake() {
    if s.boss_phase_frame >= TRANSFORM_START_FRAME && (s.boss_phase_frame % 2) == 0 {
        z_vsync_wait_and_scrollup(RES_Y - ((s.boss_phase_frame % 4) * 2));
    }
}

/// Returns the new form.
unsafe fn transform_girl_to_bat() -> i16 {
    if s.boss_phase_frame == TRANSFORM_START_FRAME {
        ent_unput_and_put_both(ENT_ATTACK, 2, C_PREPARE, true);
    }

    rifts_update_and_render(
        &mut s.rifts_to_bat,
        Rel::Girl,
        s.boss_phase_frame,
        TRANSFORM_START_FRAME,
        TRANSFORM_END_FRAME,
        random_color,
    );
    transform_shake();

    if s.boss_phase_frame > TRANSFORM_END_FRAME {
        bat().pos_cur_set(
            still().cur_left + ((GIRL_W - BAT_W) / 2),
            still().cur_top + ((GIRL_H - BAT_H) / 2),
        );

        // ZUN bug: No bat sprite rendered this frame?
        bat().set_image(C_BAT);
        graph_accesspage_func(1);
        girl_bg_put(2);
        graph_accesspage_func(0);
        girl_bg_put(2);

        z_vsync_wait_and_scrollup(RES_Y);
        s.boss_phase_frame = 0;
        return F_BAT;
    }
    F_GIRL
}

/// Returns the new form.
unsafe fn transform_bat_to_girl() -> i16 {
    rifts_update_and_render(
        &mut s.rifts_to_girl,
        Rel::Bat,
        s.boss_phase_frame,
        TRANSFORM_START_FRAME,
        TRANSFORM_END_FRAME,
        random_color,
    );
    transform_shake();

    if s.boss_phase_frame > TRANSFORM_END_FRAME {
        // Doubly sloppy! CBossEntity has a function for that!
        egc_copy_rect_1_to_0_16(bat().cur_left, bat().cur_top, BAT_W, BAT_H);

        let mut left = form_center_x(F_BAT) - (GIRL_W / 2);
        let mut top = form_center_y(F_BAT) - (GIRL_H / 2);
        if left < PLAYFIELD_LEFT {
            left = PLAYFIELD_LEFT;
        } else if left > (PLAYFIELD_RIGHT - GIRL_W) {
            left = PLAYFIELD_RIGHT - GIRL_W;
        }
        if top < PLAYFIELD_TOP {
            top = PLAYFIELD_TOP;
        }
        still().pos_cur_set(left, top);

        girl_bg_snap(1);
        ent_unput_and_put_both(ENT_ATTACK, 2, C_ATTACK_1, true);
        z_vsync_wait_and_scrollup(RES_Y);
        s.boss_phase_frame = 0;
        return F_GIRL;
    }
    F_BAT
}
// ---------------

// Phase 5
// -------

// Like the flystep functions in later games, just without the "step" part, and
// with explicit pattern/transformation semantics.
unsafe fn bat_fly_random() -> bool {
    const SPEED: i16 = 2;

    if s.boss_phase_frame < BAT_SPEED_DIVISOR {
        s.bat_velocity_x = 0;
        s.bat_velocity_y = 0;
        return P5_PATTERN;
    }
    if s.boss_phase_frame == BAT_SPEED_DIVISOR {
        loop {
            s.bat_target_left = elis_playfield_random_left();
            s.bat_target_top = elis_playfield_random_top() + ((GIRL_H - BAT_H) / 2);
            if !((bat().cur_left - s.bat_target_left).abs() < (PLAYFIELD_W / 5)
                && (bat().cur_top - s.bat_target_top).abs() < ((PLAYFIELD_H * 4) / 21))
            {
                break;
            }
        }
        vector2_between(
            bat().cur_left,
            bat().cur_top,
            s.bat_target_left,
            s.bat_target_top,
            &mut s.bat_velocity_x,
            &mut s.bat_velocity_y,
            SPEED,
        );
        s.bat_frames_until_target = (s.bat_target_left - bat().cur_left).abs() / SPEED;
    }

    // What is something like "gravity" doing in a bat movement function?
    // (Always 0, but still consumes a random number.)
    s.bat_velocity_y += ((irand() % 5) - 2) / 10;

    if (s.boss_phase_frame / BAT_SPEED_DIVISOR) >= s.bat_frames_until_target {
        s.bat_velocity_x = 0;
        s.bat_velocity_y = 0;
        s.boss_phase_frame = 0;
        return P5_TRANSFORM;
    }
    P5_PATTERN
}

unsafe fn pattern_bat_slow_spreads() {
    if (s.boss_phase_frame % 16) == 0 {
        let group = select_for_rank(
            PG_3_SPREAD_WIDE_AIMED,
            PG_5_SPREAD_WIDE_AIMED,
            PG_5_SPREAD_NARROW_AIMED,
            // Not aimed on Lunatic?
            PG_5_SPREAD_NARROW,
        );
        form_fire_group(F_BAT, group, 3.5);
    }
}

unsafe fn pattern_bat_alternating_narrow_and_wide_2_spreads() {
    if (s.boss_phase_frame % 4) == 0 {
        if (irand() & 1) != 0 {
            form_fire_group(F_BAT, PG_2_SPREAD_NARROW_AIMED, 5.5);
        } else {
            form_fire_group(F_BAT, PG_2_SPREAD_WIDE_AIMED, 5.5);
        }
    }
}

unsafe fn pattern_bat_alternating_2_and_3_spreads() {
    let in_cycle = s.boss_phase_frame % 50;
    let interval = (s.boss_phase_frame % 4) == 0;
    if in_cycle < 10 && interval {
        form_fire_group(F_BAT, PG_2_SPREAD_NARROW_AIMED, 5.3125);
    }
    if in_cycle >= 25 && in_cycle < 35 && interval {
        form_fire_group(F_BAT, PG_3_SPREAD_NARROW_AIMED, 5.3125);
    }
}

unsafe fn pattern_bat_random_rain() {
    if (s.boss_phase_frame % 4) == 0 {
        pellets_add_single_rain(
            form_center_x(F_BAT) - (PELLET_W / 2),
            form_center_y(F_BAT) - (PELLET_H / 2),
            irand() as u8,
            0.125,
        );
    }
}

/// `fire_symmetric()`
unsafe fn fire_symmetric(angle_right: u8, speed: i16) {
    Pellets.add_single(
        form_center_x(F_GIRL) - (PELLET_W / 2) - 4,
        form_center_y(F_GIRL) - (PELLET_H / 2) - 4,
        0x80u8.wrapping_sub(angle_right),
        TO_SP(speed),
        PM_REGULAR,
        0,
        0,
        0,
    );
    Pellets.add_single(
        form_center_x(F_GIRL) - (PELLET_W / 2) + 4,
        form_center_y(F_GIRL) - (PELLET_H / 2) - 4,
        angle_right,
        TO_SP(speed),
        PM_REGULAR,
        0,
        0,
        0,
    );
}

unsafe fn pattern_three_symmetric_4_stacks_then_symmetric_arc() -> i16 {
    ent_attack_render();
    let frame = s.boss_phase_frame;
    if frame == 50 {
        s.pattern_state = select_for_rank(2, 3, 3, 4); // speed
        for i in 0..4 {
            fire_symmetric(0x40, i + s.pattern_state);
        }
    } else if frame == 60 {
        for i in 0..4 {
            fire_symmetric(0x30, i + s.pattern_state);
        }
        mdrv2_se_play(7);
    } else if frame == 70 {
        for i in 0..4 {
            fire_symmetric(0x18, i + s.pattern_state);
        }
        mdrv2_se_play(7);
    } else if frame == 80 {
        let mut angle: u8 = 0x00;
        for _ in 0..10 {
            fire_symmetric(angle, 2 + s.pattern_state);
            angle = angle.wrapping_add(0x06);
        }
        mdrv2_se_play(7);
    } else if frame >= 120 {
        s.boss_phase_frame = 0;
        return SP_STAR_OF_DAVID;
    }
    SP_PATTERN
}

unsafe fn safety_circle_center() -> (screen_x_t, screen_y_t) {
    (s.safety_target_left + (PLAYER_W / 2), player_center_y())
}

unsafe fn pattern_safety_circle_and_rain_from_top() -> i16 {
    const CIRCLE_FRAMES: i16 = 200;
    // A bit unfair, since the kill zone already starts in the transparent
    // parts of the non-moving player sprite.
    const SAFETY_OFFSET_LEFT: pixel_t = BIGCIRCLE_RADIUS;
    // Slightly less unfair.
    const SAFETY_OFFSET_RIGHT: pixel_t = BIGCIRCLE_RADIUS - (PLAYER_W / 2) - (PLAYER_W / 4);

    let mut circle = s.safety_circle;
    if s.boss_phase_frame < 10 {
        circle.frame = 0;
    }

    ent_attack_render();

    if s.boss_phase_frame < 60 {
        s.safety_circle = circle;
        return SP_PATTERN;
    }
    if s.boss_phase_frame == 60 {
        s.pattern_state = select_for_rank(4, 2, 2, 2); // interval
        circle.angle = 0x00;
    }
    if s.boss_phase_frame >= 60 && (s.boss_phase_frame % 2) == 0 && circle.frame == 0 {
        if s.boss_phase_frame == 60 {
            mdrv2_se_play(8);
            s.safety_target_left = player_left;
        }
        bigcircle_summon_update_and_render(&mut circle, safety_circle_center(), 0x02);
        if bigcircle_summon_done(&circle) {
            bigcircle_sloppy_unput(safety_circle_center()); // ZUN bloat
            bigcircle_put(safety_circle_center(), V_WHITE);

            circle.frame = 1;
            ent_unput_and_put_both(ENT_STILL, 1, C_STILL, true);
        }
    } else if circle.frame != 0 && circle.frame < CIRCLE_FRAMES {
        circle.frame += 1;

        // We only blit the circle to VRAM page 0, so any unblitting call for
        // any overlapping sprite will "cut a hole" into the circle.
        if (circle.frame % 4) == 0 {
            bigcircle_sloppy_unput(safety_circle_center()); // ZUN bloat
            bigcircle_put(safety_circle_center(), V_WHITE);
        }
        if !player_invincible
            && ((s.safety_target_left + SAFETY_OFFSET_RIGHT) <= player_left
                || (s.safety_target_left - SAFETY_OFFSET_LEFT) >= player_left)
        {
            delay(100);
            player_is_hit = true;
        }
        if player_is_hit {
            circle.frame = CIRCLE_FRAMES;
        }
        if (s.boss_phase_frame % s.pattern_state) == 0 {
            Pellets.add_group(
                PLAYFIELD_LEFT + (irand() % (PLAYFIELD_W - PELLET_W)),
                PLAYFIELD_TOP,
                if rank as rank_t == RANK_LUNATIC { PG_1_RANDOM_WIDE } else { PG_1 },
                to_sp(4.5),
            );
        }
        if circle.frame > (CIRCLE_FRAMES - 20) && (circle.frame % 4) == 0 {
            form_fire_group(F_GIRL, PG_1_AIMED, 4.5);
        }
    } else if circle.frame < CIRCLE_FRAMES {
        s.safety_circle = circle;
        return SP_PATTERN;
    } else {
        if circle.frame == CIRCLE_FRAMES {
            bigcircle_sloppy_unput(safety_circle_center());
        }
        circle.frame += 1;
        if (circle.frame % 8) == 0 {
            // ZUN quirk: Spawning pellets relative to the top-left corner of
            // the bat sprite rather than the girl one.
            Pellets.add_group(
                bat().cur_left + (GIRL_W / 2) - (PELLET_W / 2),
                bat().cur_top + (GIRL_H / 2) - (PELLET_H / 2),
                PG_1_AIMED,
                to_sp(4.5),
            );
        }
        if circle.frame > (CIRCLE_FRAMES + 60) {
            s.boss_phase_frame = 0;
            circle.frame = 0; // ZUN bloat
            circle.angle = 0x00; // ZUN bloat
            s.safety_circle = circle;
            return SP_STAR_OF_DAVID;
        }
    }
    s.safety_circle = circle;
    SP_PATTERN
}

unsafe fn pattern_aimed_5_spreads_and_lasers_followed_by_ring() -> i16 {
    const KEYFRAME_INIT: i16 = 50;
    const KEYFRAME_START: i16 = 60;

    let mut circle = s.circle_lasers;
    ent_attack_render();

    if s.boss_phase_frame < KEYFRAME_INIT {
        return SP_PATTERN;
    } else if s.boss_phase_frame == KEYFRAME_INIT {
        ent_unput_and_put_both(ENT_STILL, 1, C_HAND, false);
        circle.angle = 0x00;
        s.pattern_state = select_for_rank(40, 30, 20, 15); // interval
    }
    if bigcircle_summon_and_flash(&mut circle, KEYFRAME_START, 0x02) {
        bigcircle_sloppy_unput(starcircle_center());
        circle.angle = 0x00;

        // Depending on Elis' position, most of these pellets might be clipped.
        for _ in 0..32 {
            let left = polar_x(form_center_x(F_GIRL), BIGCIRCLE_RADIUS, circle.angle as i32);

            // lefteye?!
            let top = polar_y(girl_lefteye_y(), BIGCIRCLE_RADIUS, circle.angle as i32);

            Pellets.add_group(left, top, PG_1, to_sp(4.0));
            circle.angle = circle.angle.wrapping_add((0x100 / 32) as u8);
        }
        s.boss_phase_frame = 0;
        circle.frame = 0;
        s.circle_lasers = circle;
        return SP_STAR_OF_DAVID;
    }
    s.circle_lasers = circle;
    if (s.boss_phase_frame % s.pattern_state) == 0 {
        for wing_x in [girl_wing_left_center_x(), girl_wing_right_center_x()] {
            Pellets.add_group(
                wing_x - (PELLET_W / 2),
                girl_wing_center_y() - (PELLET_H / 2),
                PG_5_SPREAD_WIDE_AIMED,
                to_sp(4.0),
            );
        }
    }
    if (s.boss_phase_frame % (s.pattern_state * 2)) == 0 {
        shootout_lasers[(s.boss_phase_frame / 10) as usize % SHOOTOUT_LASER_COUNT].spawn(
            form_center_x(F_GIRL) - (8 / 2),
            girl_lefteye_y(),
            player_left,
            player_bottom(),
            to_sp(6.25) / 2,
            V_WHITE,
            20,
            8,
        );
        mdrv2_se_play(6);
    }
    SP_PATTERN
}

/// Returns P5_TRANSFORM once the current girl pattern is done.
unsafe fn phase_5_girl() -> bool {
    let pattern: unsafe fn() -> i16 = match s.girl_pattern_cur {
        CHOOSE_NEW => {
            // In contrast to phases 1 and 3, no pattern cycle is skipped here.
            s.girl_pattern_cur = (irand() % 3) + 1;
            return P5_PATTERN;
        }
        1 => pattern_three_symmetric_4_stacks_then_symmetric_arc,
        2 => pattern_safety_circle_and_rain_from_top,
        3 => pattern_aimed_5_spreads_and_lasers_followed_by_ring,
        _ => return P5_PATTERN,
    };

    if s.girl_subphase == SP_STAR_OF_DAVID {
        s.girl_subphase = star_of_david();
        return P5_PATTERN;
    }
    s.girl_subphase = pattern();
    if s.girl_subphase == SP_STAR_OF_DAVID {
        s.girl_pattern_cur = CHOOSE_NEW;
        return P5_TRANSFORM;
    }
    P5_PATTERN
}

unsafe fn phase_5_reset() {
    s.subphase_5 = P5_PATTERN;
    s.bat_pattern_cur = CHOOSE_NEW;
    s.girl_pattern_cur = CHOOSE_NEW;
    s.girl_subphase = SP_STAR_OF_DAVID;
}

unsafe fn phase_5() {
    if s.form == F_BAT {
        if s.subphase_5 == P5_PATTERN {
            s.subphase_5 = bat_fly_random();
            if s.bat_pattern_cur == CHOOSE_NEW {
                // In contrast to phases 1 and 3, no pattern cycle is skipped
                // here.
                s.bat_pattern_cur = (irand() % 4) + 1;
            }
            match s.bat_pattern_cur {
                1 => pattern_bat_slow_spreads(),
                2 => pattern_bat_alternating_narrow_and_wide_2_spreads(),
                3 => pattern_bat_random_rain(),
                4 => pattern_bat_alternating_2_and_3_spreads(),
                _ => {}
            }
        } else {
            s.form = transform_bat_to_girl();
            if s.form == F_GIRL {
                s.bat_pattern_cur = CHOOSE_NEW;
                s.subphase_5 = P5_PATTERN;
            }
        }
    } else if s.subphase_5 == P5_PATTERN {
        s.subphase_5 = phase_5_girl();
    } else {
        s.form = transform_girl_to_bat();
        if s.form == F_BAT {
            s.subphase_5 = P5_PATTERN;
        }
    }
}
// -------

// Phases
// ------

unsafe fn hit_update_and_render(form_inlined: i16) {
    let colliding = if s.form == F_GIRL { still().hittest_orb() } else { bat().hittest_orb() };
    let shot_hitbox = form_shot_hitbox(form_inlined);
    boss_hit_update_and_render(
        &mut s.invincibility_frame,
        &mut s.invincible,
        &mut s.boss_hp,
        &FLASH_COLORS,
        7000,
        boss_nop,
        colliding,
        shot_hitbox,
    );
}

unsafe fn frame_common(phase_id: i8) {
    s.boss_phase_frame += 1;
    s.invincibility_frame += 1;

    // ZUN bloat: Already done as part of ent_unput_and_put_both(), which is
    // the only function that reads from [ent_attack].
    if phase_id != 1 {
        attack().pos_cur_set(still().cur_left, still().cur_top);
    }
}

unsafe fn phase_frame_common(phase_id: i8, phase_func: unsafe fn(i16) -> i16) {
    frame_common(phase_id);

    if s.cur != CHOOSE_NEW {
        s.cur = phase_func(s.cur);
    } else if !s.teleport_done {
        let left = elis_playfield_random_left();
        let top = elis_playfield_random_top();
        s.teleport_done = wave_teleport(left, top);
    } else {
        s.cur = phase_func(s.cur);
        s.teleport_done = false;
    }
    hit_update_and_render(F_GIRL);
}

unsafe fn phase_done(end_hp: i16) -> bool {
    s.boss_hp <= end_hp && s.teleport_done
}

unsafe fn phase_next(phase_new: i8, pattern_new: i16) {
    s.boss_phase = phase_new;
    s.boss_phase_frame = 0;
    s.invincibility_frame = 0;
    s.cur = pattern_new;
    s.teleport_done = false;
}

/// Entrance animation. Blocks until done.
unsafe fn entrance() {
    const ENTRANCE_SPHERES: usize = 2;
    const TRAIL_COUNT: usize = 3;
    const SPHERE_W: pixel_t = 32;
    const SPHERE_H: pixel_t = 32;

    // Trail (i + 1) = position of trail (i) in the previous frame.
    // ZUN landmine: Uninitialized in the original.
    let mut trail_top = [[0 as screen_y_t; TRAIL_COUNT]; ENTRANCE_SPHERES];
    let mut trail_left = [[0 as screen_x_t; TRAIL_COUNT]; ENTRANCE_SPHERES];

    boss_palette_snap();
    girl_bg_snap(1);

    // Trailing rotation
    // -----------------

    // [invincibility_frame] is reused as the tick counter.
    let mut angle: u8 = 0x00;
    s.invincibility_frame = 0;
    loop {
        s.invincibility_frame += 1;
        let tick = s.invincibility_frame;
        for i in 0..ENTRANCE_SPHERES {
            let sphere_angle = angle.wrapping_add((i * (0x100 / ENTRANCE_SPHERES)) as u8) as i32;
            let head_left = polar_x(
                BASE_CENTER_X - (SPHERE_W / 2),
                (GIRL_H * 2) / 2,
                sphere_angle,
            );
            // Yup, slightly off-center.
            let head_top = polar_y(
                (BASE_CENTER_Y - (SPHERE_H / 2)) - 14,
                (GIRL_H * 2) / 2,
                sphere_angle,
            );

            // Head
            grc_sloppy_unput(trail_left[i][0], trail_top[i][0]);
            sphere_put(head_left, head_top, C_SPHERE_LARGE);

            if tick > 1 {
                grc_sloppy_unput(trail_left[i][1], trail_top[i][1]);
                sphere_put(trail_left[i][0], trail_top[i][0], C_SPHERE_MEDIUM);
                if tick > 2 {
                    grc_sloppy_unput(trail_left[i][2], trail_top[i][2]);
                    sphere_put(trail_left[i][1], trail_top[i][1], C_SPHERE_SMALL);
                }
            }

            // Forward copy
            trail_left[i] = [head_left, trail_left[i][0], trail_left[i][1]];
            trail_top[i] = [head_top, trail_top[i][0], trail_top[i][1]];
        }
        if tick >= 120 {
            break;
        }
        angle = angle.wrapping_add((0x300 / 32) as u8);
        frame_delay((((120 - tick) / 12) + 1) as u16);
    }
    // -----------------

    // Spheres move offscreen / wave-in effect
    // ---------------------------------------

    const MOVE_INTERVAL: i16 = 4;
    const MOVE_VELOCITY: pixel_t = PLAYFIELD_W / 40;

    const WAVE_INTERVAL: i16 = 4;
    const KEYFRAME_WAVE: i16 = 20;
    const KEYFRAME_WAVE_DONE: i16 = 100;
    const KEYFRAME_SLIGHT_RIPPLE: i16 = 128;
    const KEYFRAME_SLIGHT_RIPPLE_DONE: i16 = 130;
    const KEYFRAME_ENTRANCE_DONE: i16 = 140;

    // [invincibility_frame] is reused as the frame counter.
    s.invincibility_frame = 0;
    let mut trails_offscreen = false;
    loop {
        s.invincibility_frame += 1;
        let frame = s.invincibility_frame;
        if !trails_offscreen && (frame % MOVE_INTERVAL) == 0 {
            for i in 0..ENTRANCE_SPHERES {
                let head_left = (trail_left[i][0] + (MOVE_VELOCITY * MOVE_INTERVAL))
                    - (i as i16 * (MOVE_VELOCITY * MOVE_INTERVAL * 2));
                let head_top = trail_top[i][0];

                grc_sloppy_unput(trail_left[i][0], trail_top[i][0]);
                sphere_put(head_left, head_top, C_SPHERE_LARGE);
                grc_sloppy_unput(trail_left[i][1], trail_top[i][1]);
                sphere_put(trail_left[i][0], trail_top[i][0], C_SPHERE_MEDIUM);
                grc_sloppy_unput(trail_left[i][2], trail_top[i][2]);
                sphere_put(trail_left[i][1], trail_top[i][1], C_SPHERE_SMALL);

                if trail_left[0][2] > RES_X && trail_left[1][2] < (0 - SPHERE_W) {
                    trails_offscreen = true;
                }

                trail_left[i] = [head_left, trail_left[i][0], trail_left[i][1]];
                trail_top[i] = [head_top, trail_top[i][0], trail_top[i][1]];
            }
        }
        if frame > KEYFRAME_WAVE && frame < KEYFRAME_WAVE_DONE {
            if (frame % WAVE_INTERVAL) == 0 {
                if frame != (KEYFRAME_WAVE + WAVE_INTERVAL) {
                    // Amplitude should technically differ here, but this
                    // function is so sloppy that it actually makes no
                    // difference.
                    ent_wave_sloppy_unput(
                        still(),
                        (frame - WAVE_INTERVAL) + 2,
                        (KEYFRAME_WAVE_DONE + WAVE_INTERVAL) - frame,
                        (frame - WAVE_INTERVAL) * 6,
                    );
                }
                ent_wave_put(still(), C_STILL, frame + 2, KEYFRAME_WAVE_DONE - frame, frame * 6);
            }
        } else if frame == KEYFRAME_WAVE_DONE {
            ent_wave_sloppy_unput(still(), frame + 2, KEYFRAME_WAVE_DONE - frame, frame);
            // Unnecessary unblitting...
            still().unlock_unput_put_image_lock_8(C_STILL);
        } else if frame == KEYFRAME_SLIGHT_RIPPLE {
            girl_bg_put(1);
            ent_wave_put(still(), C_STILL, 3, 8, 64);
        } else if frame == KEYFRAME_SLIGHT_RIPPLE_DONE {
            ent_wave_sloppy_unput(still(), 3, 8, 64);
            // Unnecessary unblitting...
            still().unlock_unput_put_image_lock_8(C_STILL);
        } else if frame > KEYFRAME_ENTRANCE_DONE {
            break;
        }
        frame_delay(1);
    }
    // ---------------------------------------

    s.boss_phase_frame = 0;
    s.invincibility_frame = 0;
    s.boss_phase = 1;
    still().hitbox_orb_inactive = false;

    // Necessary, since the entire entrance animation was only played on VRAM
    // page 0...
    graph_accesspage_func(1);
    still().unlock_put_lock_8();

    // ... which makes this blitting call redundant, though.
    graph_accesspage_func(0);
    still().unlock_put_lock_8();

    s.teleport_done = false;
    s.cur = 1;
    s.initial_hp_rendered = false;
}

/// Runs one frame of the fight. The first call plays the entrance animation.
pub fn elis_main() {
    unsafe {
        Missiles.unput_update_render();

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

                phase_frame_common(1, phase_1);
                if !s.invincible && phase_done(HP_PHASE_1_END) {
                    phase_next(2, CHOOSE_NEW);
                }
            }
            2 => {
                s.boss_phase_frame += 1;
                s.teleport_done = wave_teleport(BASE_LEFT, BASE_TOP);
                if s.teleport_done {
                    phase_3(99);
                    phase_next(3, 1);
                }
            }
            3 => {
                phase_frame_common(3, phase_3);
                if !s.invincible && phase_done(HP_PHASE_3_END) {
                    phase_next(4, CHOOSE_NEW);
                    s.form = F_GIRL;
                }
            }
            4 => {
                s.boss_phase_frame += 1;
                if !s.teleport_done {
                    s.teleport_done = wave_teleport(BASE_LEFT, BASE_TOP);
                } else {
                    s.cur = transform_girl_to_bat();
                }
                if s.cur == F_BAT {
                    phase_next(5, CHOOSE_NEW);
                    s.form = F_BAT;
                    phase_5_reset();
                }
            }
            5 => {
                frame_common(5);
                if s.form != F_GIRL {
                    bat().locked_move_unput_and_put_8(
                        s.bat_velocity_x,
                        s.bat_velocity_y,
                        BAT_SPEED_DIVISOR - 1,
                    );

                    let cycle_frame = s.boss_phase_frame % BAT_CYCLE_FRAMES;
                    for cel in 0..BAT_CELS {
                        if cycle_frame == (BAT_FRAMES_PER_CEL * cel) {
                            bat().set_image(C_BAT + cel);
                        }
                    }
                }
                phase_5();
                hit_update_and_render(s.form);
                if s.boss_hp <= HP_PHASE_5_END {
                    mdrv2_bgm_fade_out_nonblock();
                    Pellets.unput_and_reset_nonclouds();
                    girl_bg_put(1);
                    Missiles.reset();
                    shootout_lasers_unput_and_reset_broken(SHOOTOUT_LASER_COUNT);
                    boss_defeat_animate();

                    // ZUN bloat: The REIIDEN.EXE process restarts after the
                    // end of a scene anyway.
                    scene_init_and_load(5);
                }
            }
            _ => {}
        }
    }
}
