//! Port of th01/main/boss/b05.cpp: Stage 5 Boss - SinGyoku

use super::boss::*;
use super::defeat::singyoku_defeat_animate_and_select_route;
use super::entity_a::*;
use super::hit::boss_hit_update_and_render;
use super::palette::*;
use crate::libs::master_lib::random::irand;
use crate::pc98::*;
use crate::th01::formats::grp::grp_palette_load_show_sane;
use crate::th01::hardware::egcrect::egc_copy_rect_1_to_0_16;
use crate::th01::hardware::frmdelay::frame_delay;
use crate::th01::hardware::graph::{z_Palettes, z_palette_set_all_show, z_palette_set_show};
use crate::th01::hardware::input_mf::player_is_hit;
use crate::th01::main::bullet::pellet::*;
use crate::th01::main::hud::hp::*;
use crate::th01::main::particle::*;
use crate::th01::main::player::player::*;
use crate::th01::main::player::shot::{SHOT_H, SHOT_W};
use crate::th01::main::playfld::*;
use crate::th01::main::stage::palette::{stage_palette, stage_palette_set};
use crate::th01::math::subpixel::*;
use crate::th01::math::vector::vector2_between;
use crate::th01::rank::*;
use crate::th01::resident::rank;
use crate::th01::snd::mdrv2::{mdrv2_bgm_fade_out_nonblock, mdrv2_se_play};
use crate::th01::sprites::pellet::{PELLET_H, PELLET_W};
use crate::th01::v_colors::V_WHITE;

const BASE_CENTER_X: screen_x_t = PLAYFIELD_CENTER_X;
const BASE_CENTER_Y: screen_y_t = PLAYFIELD_TOP + ((PLAYFIELD_H / 21) * 5);
const BASE_LEFT: screen_x_t = BASE_CENTER_X - (SINGYOKU_W / 2);
const BASE_TOP: screen_y_t = BASE_CENTER_Y - (SINGYOKU_H / 2);

// Always denotes the last phase that ends with that amount of HP.
const HP_TOTAL: i16 = 8;
const HP_PHASE_1_END: i16 = 6;
const HP_PHASE_2_END: i16 = 0;

const SPHERE_CELS: i8 = 8;
const WOMAN_HAND_DISTANCE_FROM_EDGE: pixel_t = 16;

// boss1_2.bos
const C_SPHERE: i16 = 0;
const C_FLASH_FORM: i16 = 1;

// boss1_3.bos
const C_STILL: i16 = 0;
const C_ATTACK_1: i16 = 1;
const C_ATTACK_2: i16 = 2;
const C_WOMAN_ATTACK_2: i16 = 2;
const C_MAN_ATTACK: i16 = 4;
const C_PERSON_FORM: i16 = 3;

const F_WOMAN: i16 = 0;
const F_MAN: i16 = 1;

/// Everything the original keeps in `static` variables.
struct State {
    boss_phase: i8,
    boss_phase_frame: i16,
    invincibility_frame: i16,
    boss_hp: i16,
    /// `pellet_count`, `speed_in_pixels` or `speed_in_subpixels`
    pattern_state: i16,
    // pattern_halfcircle_spray_downwards()
    angle: u8,
    direction: i8,
    // pattern_slam_into_player_and_back_up()
    velocity_x: pixel_t,
    velocity_y: pixel_t,
    // singyoku_main()
    pattern_cur: i16,
    invincible: bool,
    initial_hp_rendered: bool,
}

static mut s: State = State {
    boss_phase: 0,
    boss_phase_frame: 0,
    invincibility_frame: 0,
    boss_hp: 0,
    pattern_state: 0,
    angle: 0,
    direction: 0,
    velocity_x: 0,
    velocity_y: 0,
    pattern_cur: 0,
    invincible: false,
    initial_hp_rendered: false,
};

/// SinGyoku only uses a single set of coordinates, that of the sphere.
fn ent() -> CBossEntity {
    unsafe { boss_entity_0 }
}

fn ent_center_x() -> screen_x_t {
    ent().cur_left + (SINGYOKU_W / 2)
}

fn ent_center_y() -> screen_y_t {
    ent().cur_top + (SINGYOKU_H / 2)
}

/// Blits [cel] of the given entity at the sphere's position.
fn ent_unput_and_put(ent_with_cel: CBossEntity, cel: i16) {
    ent_with_cel.unput_and_put_8(ent().cur_left, ent().cur_top, cel);
}

fn select_for_rank(for_easy: i16, for_normal: i16, for_hard: i16, for_lunatic: i16) -> i16 {
    match unsafe { rank } as rank_t {
        RANK_EASY => for_easy,
        RANK_NORMAL => for_normal,
        RANK_HARD => for_hard,
        RANK_LUNATIC => for_lunatic,
        _ => for_normal,
    }
}

fn select_subpixel_for_rank(easy: f32, normal: f32, hard: f32, lunatic: f32) -> subpixel_t {
    select_for_rank(to_sp(easy), to_sp(normal), to_sp(hard), to_sp(lunatic))
}

pub fn singyoku_load() {
    unsafe {
        boss_entity_0.load("boss1.bos", 0);
        boss_entity_1.load("boss1_2.bos", 1);
        boss_entity_2.load("boss1_3.bos", 2);
    }
    grp_palette_load_show_sane("boss1.grp");
    unsafe {
        boss_post_defeat_palette = z_Palettes;
        let pal = boss_post_defeat_palette;
        stage_palette_set(&pal);
    }
    singyoku_setup();
}

pub fn singyoku_setup() {
    boss_palette_snap();
    let pal = unsafe { z_Palettes };
    z_palette_set_all_show(&pal);

    unsafe {
        boss_entity_0.pos_set(PLAYFIELD_RIGHT, PLAYFIELD_TOP, 32);
        boss_entity_0.hitbox_orb_set(
            SINGYOKU_W / 12,
            SINGYOKU_H / 12,
            (SINGYOKU_W / 12) * 11,
            (SINGYOKU_H / 12) * 11,
        );
        boss_entity_0.hitbox_orb_inactive = false;
        boss_entity_0.set_image(0);

        s.boss_hp = HP_TOTAL;
        hud_hp_first_white = HP_PHASE_1_END as u16;
        hud_hp_first_redwhite = 2; // fully arbitrary, doesn't indicate anything
        s.boss_phase = 0;
    }
    // ZUN bloat: Redundant, no particles are shown in this fight.
    particles_unput_update_render(PO_INITIALIZE, V_WHITE);
}

pub fn singyoku_free() {
    for slot in 0..3 {
        bos_entity_free(slot);
    }
}

/// Rotates the sphere by the given [cel_delta].
unsafe fn sphere_rotate_and_render(interval: i16, cel_delta: i8) {
    if (s.boss_phase_frame % interval) != 0 {
        return;
    }
    let mut image_new = (boss_entity_0.image() as i8).wrapping_add(cel_delta);
    if image_new > (SPHERE_CELS - 1) {
        image_new = 0;
    } else if image_new < 0 {
        image_new = SPHERE_CELS - 1;
    }
    boss_entity_0.set_image(image_new as i16);
    ent_unput_and_put(ent(), image_new as i16);
}

/// Renders a frame of the sphere rotation, starting from a rotational speed of
/// 0 and gradually speeding up.
unsafe fn sphere_accelerate_rotation_and_render(cel_delta: i8) {
    let frame = s.boss_phase_frame;
    if frame < 50 {
        boss_entity_0.set_image(0);
        if (frame % 4) == 0 {
            ent_unput_and_put(ent(), 0);
        }
        return;
    }
    if frame == 50 {
        mdrv2_se_play(8);
    }
    if frame < 100 && (frame % 4) == 0 {
        ent_unput_and_put(ent(), ent().image());

        // Only 60 and 68 are actually divisible by 4.
        if matches!(frame, 50 | 60 | 68 | 74 | 78 | 82) || frame > 82 {
            sphere_rotate_and_render(1, cel_delta);
        }
    }
}

unsafe fn sphere_move_rotate_and_render(delta_x: pixel_t, delta_y: pixel_t) {
    let e = ent();
    if delta_y < 0 {
        egc_copy_rect_1_to_0_16(e.cur_left, e.cur_top + delta_y + SINGYOKU_H, SINGYOKU_W, -delta_y);
    } else if delta_y > 0 {
        egc_copy_rect_1_to_0_16(e.cur_left, e.cur_top, SINGYOKU_W, delta_y);
    }

    if delta_x > 0 {
        egc_copy_rect_1_to_0_16(e.cur_left, e.cur_top, 8, SINGYOKU_H);
    } else if delta_x < 0 {
        // ZUN bug: Should be (+ delta_x) instead of (- delta_y).
        egc_copy_rect_1_to_0_16(e.cur_left + SINGYOKU_W - delta_y, e.cur_top, 8, SINGYOKU_H);
    }

    boss_entity_0.cur_top = e.cur_top + delta_y;
    boss_entity_0.cur_left = (e.cur_left + delta_x).max(0).min(PLAYFIELD_RIGHT - SINGYOKU_W);

    // ZUN bug: Unblits every frame, but only blits every second one.
    if (s.boss_phase_frame % 2) == 0 {
        sphere_rotate_and_render(1, 1);
    }
}

fn add_pellet_at_center(angle: u8, speed: subpixel_t) {
    unsafe {
        Pellets.add_single(
            ent_center_x() - (PELLET_W / 2),
            ent_center_y() - (PELLET_H / 2),
            angle,
            speed,
            PM_REGULAR,
            0,
            0,
            0,
        );
    }
}

unsafe fn pattern_halfcircle_spray_downwards() {
    const KEYFRAME_FIRE: i16 = 100;
    const KEYFRAME_FIRE_DONE: i16 = 160;
    const FIRE_FRAMES: i16 = KEYFRAME_FIRE_DONE - KEYFRAME_FIRE;

    let frame = s.boss_phase_frame;
    if frame == 10 {
        s.direction = if (irand() % 2) == 1 { 1 } else { -1 };
    }
    if frame < KEYFRAME_FIRE {
        sphere_accelerate_rotation_and_render(s.direction);
        return;
    }

    if frame == KEYFRAME_FIRE {
        s.pattern_state = select_for_rank(10, 15, 20, 30);
        s.angle = if s.direction == -1 { 0x00 } else { 0x80 };
    }
    if frame < KEYFRAME_FIRE_DONE {
        sphere_rotate_and_render(s.direction as i16, 1);

        if (frame % (FIRE_FRAMES / s.pattern_state)) == 0 {
            add_pellet_at_center(s.angle, to_sp(3.125));
            s.angle = s.angle.wrapping_sub(((s.direction as i16 * 0x80) / s.pattern_state) as u8);
        }
    } else {
        s.boss_phase_frame = 0;
    }
}

unsafe fn pattern_slam_into_player_and_back_up() {
    if s.boss_phase_frame < 100 {
        sphere_accelerate_rotation_and_render(1);
        return;
    }
    if s.boss_phase_frame == 100 {
        s.pattern_state = select_for_rank(4, 4, 5, 6);
        vector2_between(
            ent_center_x() - (PLAYER_W / 2),
            ent_center_y() - (PLAYER_H / 2),
            player_left,
            player_top,
            &mut s.velocity_x,
            &mut s.velocity_y,
            s.pattern_state,
        );
    }

    if s.velocity_x != -PIXEL_NONE {
        sphere_move_rotate_and_render(s.velocity_x, s.velocity_y);
        if ent().cur_top > (PLAYFIELD_BOTTOM - SINGYOKU_H) {
            s.velocity_x = -PIXEL_NONE;
            s.velocity_y = -4;
        }
    } else if s.velocity_y == -4 {
        sphere_move_rotate_and_render(0, s.velocity_y);
        // Overshoots the base position.
        if ent().cur_top < BASE_TOP {
            s.velocity_y = 0;
        }
    } else {
        s.boss_phase_frame = 0;
    }

    let e = ent();
    if !player_invincible
        && e.cur_left <= player_left
        && (e.cur_left + (SINGYOKU_W - PLAYER_W)) >= player_left
        && e.cur_top >= (player_top - SINGYOKU_H)
    {
        player_is_hit = true;
    }
}

const TKF_START: i16 = 100;
const TKF_TO_PERSON: i16 = 105;
const TKF_TO_PERSON_RERENDER: i16 = 110;
const TKF_TO_PERSON_DONE: i16 = 115;
const TKF_PERSON_ATTACK_1: i16 = 135;
const TKF_EXTERNAL_PATTERN_START: i16 = 140;
const TKF_PERSON_ATTACK_2: i16 = 160;
const TKF_PERSON_STILL: i16 = 185;
const TKF_EXTERNAL_PATTERN_DONE: i16 = 220;
const TKF_TO_SPHERE: i16 = 240;
const TKF_TO_SPHERE_RERENDER: i16 = 245;
const TKF_TO_SPHERE_DONE: i16 = 250;
const TKF_DONE: i16 = 260;

/// Ends its corresponding pattern at TKF_DONE.
unsafe fn transform_to_person_and_back_to_sphere(
    form: i16,
    on_attack_1: fn(),
    on_attack_2: fn(),
    on_still: fn(),
) {
    let person_cel = C_PERSON_FORM * form;
    let frame = s.boss_phase_frame;

    if frame < TKF_START {
        sphere_accelerate_rotation_and_render(1);
        return;
    }
    match frame {
        TKF_START | TKF_TO_SPHERE_DONE => ent_unput_and_put(boss_entity_1, C_SPHERE),
        TKF_TO_PERSON | TKF_TO_PERSON_RERENDER | TKF_TO_SPHERE | TKF_TO_SPHERE_RERENDER => {
            ent_unput_and_put(boss_entity_1, C_FLASH_FORM + form)
        }
        TKF_TO_PERSON_DONE => ent_unput_and_put(boss_entity_2, C_STILL + person_cel),
        TKF_PERSON_ATTACK_1 => {
            boss_entity_2.set_image(C_ATTACK_1 + person_cel);
            ent_unput_and_put(boss_entity_2, C_ATTACK_1 + person_cel);
            on_attack_1();
        }
        TKF_PERSON_ATTACK_2 => {
            boss_entity_2.set_image(C_ATTACK_2 + person_cel);
            let cel = if form == F_WOMAN { C_WOMAN_ATTACK_2 } else { C_MAN_ATTACK };
            ent_unput_and_put(boss_entity_2, cel);
            on_attack_2();
        }
        TKF_PERSON_STILL => {
            boss_entity_2.set_image(C_STILL + person_cel);
            ent_unput_and_put(boss_entity_2, C_STILL + person_cel);
            on_still();
        }
        TKF_DONE => {
            ent_unput_and_put(ent(), 0);
            s.boss_phase_frame = 0;
        }
        _ => {}
    }

    let frame = s.boss_phase_frame;
    if frame > TKF_PERSON_ATTACK_1 && frame < TKF_TO_SPHERE && (frame % 4) == 0 {
        ent_unput_and_put(boss_entity_2, boss_entity_2.image());
    }
}

fn fire_chasing_pellets() {
    let chase_speed = select_subpixel_for_rank(3.4375, 3.625, 3.875, 4.0625);
    for angle in [0x00u8.wrapping_sub(0x10), 0x80 + 0x10] {
        unsafe {
            Pellets.add_single(
                ent_center_x() - (PELLET_W / 2),
                ent_center_y() - (PELLET_H / 2),
                angle,
                to_sp(1.0),
                PM_CHASE,
                chase_speed,
                0,
                0,
            );
        }
    }
}

fn fire_crossing_pellets() {
    let speed = select_subpixel_for_rank(3.75, 4.375, 4.6875, 5.0);
    let hands = [
        (ent().cur_left + WOMAN_HAND_DISTANCE_FROM_EDGE - (PELLET_W / 2), 0x40 - 0x10),
        (
            ent().cur_left + SINGYOKU_W - WOMAN_HAND_DISTANCE_FROM_EDGE + (PELLET_W / 2),
            0x40 + 0x10,
        ),
    ];
    for (left, angle) in hands {
        unsafe {
            Pellets.add_single(
                left,
                ent_center_y() - (PELLET_H / 2),
                angle,
                speed,
                PM_REGULAR,
                0,
                0,
                0,
            );
        }
    }
}

fn fire_random_downwards_pellets() {
    let speed = select_subpixel_for_rank(3.0, 3.375, 3.75, 4.125);
    for _ in 0..10 {
        let angle = (irand() % 0x80) as u8;
        add_pellet_at_center(angle, speed);
    }
}

fn fire_random_sling_pellets() {
    let speed = select_subpixel_for_rank(3.0, 4.0, 5.0, 6.0);
    for _ in 0..10 {
        let offset_x = irand() % SINGYOKU_W;
        let offset_y = irand() % SINGYOKU_H;
        unsafe {
            Pellets.add_single(
                ent().cur_left + offset_x,
                ent().cur_top + offset_y,
                0,
                0,
                PM_SLING_AIMED,
                speed,
                0,
                0,
            );
        }
    }
}

unsafe fn pattern_chasing_pellets() {
    transform_to_person_and_back_to_sphere(F_WOMAN, boss_nop, boss_nop, boss_nop);
    let frame = s.boss_phase_frame;
    if frame > TKF_EXTERNAL_PATTERN_START
        && (frame % 8) == 0
        && frame <= TKF_EXTERNAL_PATTERN_DONE
    {
        fire_chasing_pellets();
    }
}

unsafe fn pattern_crossing_pellets() {
    transform_to_person_and_back_to_sphere(F_WOMAN, boss_nop, boss_nop, boss_nop);
    let frame = s.boss_phase_frame;
    if frame > TKF_EXTERNAL_PATTERN_START && (frame % 8) == 0 {
        fire_crossing_pellets();
    }
}

unsafe fn pattern_random_downwards_pellets() {
    let f = fire_random_downwards_pellets;
    transform_to_person_and_back_to_sphere(F_MAN, f, f, f);
}

unsafe fn pattern_random_sling_pellets() {
    let f = fire_random_sling_pellets;
    transform_to_person_and_back_to_sphere(F_MAN, f, f, f);
}

unsafe fn hit_update_and_render() {
    let e = ent();
    boss_hit_update_and_render(
        &mut s.invincibility_frame,
        &mut s.invincible,
        &mut s.boss_hp,
        &[13],
        3000,
        boss_nop,
        e.hittest_orb(),
        // A hitbox shifted 16 pixels to the right *and* with an additional 16
        // pixels on the right edge?
        (
            e.cur_left + (SINGYOKU_W / 6),
            e.cur_top + (SINGYOKU_H / 3),
            SINGYOKU_W + (SINGYOKU_W / 6) - SHOT_W,
            SINGYOKU_H - (SINGYOKU_H / 3) - SHOT_H,
        ),
    );
}

unsafe fn frame_common() {
    s.boss_phase_frame += 1;
    s.invincibility_frame += 1;
}

unsafe fn entrance() {
    boss_entity_0.cur_left = BASE_LEFT;
    boss_entity_0.cur_top = BASE_TOP;

    for col in [5, 9, 15] {
        z_palette_set_show(col, 0x0, 0x0, 0x0);
    }

    let mut rotation_interval: i16 = 18;

    s.boss_phase_frame = 0;
    while s.boss_phase_frame < 200 {
        boss_entity_0.locked_unput_and_put_8();

        s.boss_phase_frame += 1;
        if (s.boss_phase_frame % rotation_interval) == 0 {
            sphere_rotate_and_render(1, 1);
            rotation_interval -= 2;
            if rotation_interval <= 0 {
                rotation_interval = 1;
            }
        }
        if (s.boss_phase_frame % 20) == 0 {
            let target = stage_palette;
            for comp in 0..3 {
                for col in [5usize, 9, 15] {
                    let c = z_Palettes.colors[col].v(comp);
                    if c < target.colors[col].v(comp) {
                        z_Palettes.colors[col].set_v(comp, c + 1);
                    }
                }
            }
            let pal = z_Palettes;
            z_palette_set_all_show(&pal);
        }
        frame_delay(1);
    }
    s.boss_phase = 1;
    s.pattern_cur = 0;
    s.invincible = false;
    s.boss_phase_frame = 0;
    s.initial_hp_rendered = false;
    boss_palette_show();
    let pal = z_Palettes;
    stage_palette_set(&pal);
    boss_palette_snap();
    boss_entity_0.hitbox_orb_inactive = false;
    s.invincibility_frame = 0;

    // Huh?
    s.pattern_state = select_for_rank(70, 50, 30, 10);
}

/// Runs one frame of the fight. The first call plays the entrance animation.
pub fn singyoku_main() {
    unsafe {
        match s.boss_phase {
            0 => entrance(),
            1 => {
                // Using the invincibility frame? That's unique.
                hud_hp_increment_render(
                    &mut s.initial_hp_rendered,
                    s.boss_hp,
                    s.invincibility_frame,
                );

                frame_common();
                if s.pattern_cur == 0 {
                    pattern_halfcircle_spray_downwards();
                } else if s.pattern_cur == 1 {
                    pattern_slam_into_player_and_back_up();
                }
                if s.boss_phase_frame == 0 {
                    s.pattern_cur = if s.pattern_cur == 1 { 0 } else { s.pattern_cur + 1 };
                }

                hit_update_and_render();

                // Don't stop the slam movement in the middle of it
                if s.boss_hp <= HP_PHASE_1_END && !s.invincible && s.pattern_cur != 1 {
                    s.boss_phase = 2;
                    s.pattern_cur = 0;
                    s.boss_phase_frame = 0;
                    s.invincibility_frame = 0;
                }
            }
            2 => {
                frame_common();
                match s.pattern_cur {
                    0 => pattern_chasing_pellets(),
                    1 => pattern_random_downwards_pellets(),
                    2 => pattern_crossing_pellets(),
                    3 => pattern_random_sling_pellets(),
                    4 => pattern_slam_into_player_and_back_up(),
                    _ => {}
                }
                if s.boss_phase_frame == 0 {
                    // Cycle between pattern 4 and any non-4 pattern
                    s.pattern_cur = if s.pattern_cur == 4 { irand() % 4 } else { 4 };
                }

                hit_update_and_render();
                if s.boss_hp <= HP_PHASE_2_END {
                    s.boss_phase = 8;
                    mdrv2_se_play(5);
                    s.boss_phase_frame = 0;
                }
            }
            8 => {
                boss_entity_0.put_8();
                mdrv2_bgm_fade_out_nonblock();
                Pellets.unput_and_reset_nonclouds();
                singyoku_defeat_animate_and_select_route();
            }
            _ => {}
        }
    }
}
