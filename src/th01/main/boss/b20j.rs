//! Port of th01/main/boss/b20j.cpp: Jigoku Stage 20 Boss - Konngara

use super::boss::boss_nop;
use super::entity_a::*;
use super::hit::boss_hit_update_and_render;
use super::palette::*;
use crate::libs::master_lib::atan::iatan2;
use crate::libs::master_lib::random::{irand, irand_init};
use crate::libs::master_lib::text::{text_fillca, TX_WHITE};
use crate::pc98::*;
use crate::th01::common::BOSS_STAGE;
use crate::th01::formats::grp::{grp_put_colorkey, grp_put_palette_show};
use crate::th01::formats::grz::{grx_free, grx_put, grz_load_single};
use crate::th01::formats::img_data::grp_palette;
use crate::th01::hardware::egcrect::egc_copy_rect_1_to_0_16_word_w;
use crate::th01::hardware::egcrows::egc_copy_rows_1_to_0;
use crate::th01::hardware::frmdelay::frame_delay;
use crate::th01::hardware::graph::{
    graph_accesspage_func, graph_copy_accessed_page_to_other, graph_r_line_unput, z_Palettes,
    z_graph_clear, z_palette_black_in_step_to, z_palette_black_out_step, z_palette_set_all_show,
    z_palette_set_black, z_palette_set_show,
};
use crate::th01::hardware::input_mf::player_is_hit;
use crate::th01::hardware::scrollup::z_vsync_wait_and_scrollup;
use crate::th01::hardware::text::{text_clear_sloppy, text_fill_black};
use crate::th01::hardware::tram_x16::{TX_BLACK, TX_REVERSE};
use crate::th01::hardware::ztext::z_text_print;
use crate::th01::main::bullet::laser_s::*;
use crate::th01::main::bullet::pellet::*;
use crate::th01::main::hud::hp::*;
use crate::th01::main::player::orb::*;
use crate::th01::main::player::player::*;
use crate::th01::main::playfld::*;
use crate::th01::main::select_r::*;
use crate::th01::main::shape::*;
use crate::th01::main::spawnray::spawnray_unput_and_put_func;
use crate::th01::main::stage::palette::stage_palette_set;
use crate::th01::main::stage::stageobj::stageobjs_init_and_render;
use crate::th01::main_01::game_cleared;
use crate::th01::math::overlap::{overlap_xy_ltrb_lt_gt, overlap_xy_xywh_le_ge_2};
use crate::th01::math::subpixel::*;
use crate::th01::math::vector::{vector2, vector2_between};
use crate::th01::resident::{frame_rand, rank, score};
use crate::th01::shiftjis::fns::SE_FN;
use crate::th01::snd::mdrv2::*;
use crate::th01::sprites::pellet::{PELLET_H, PELLET_W};
use crate::th01::v_colors::V_WHITE;

// Coordinates
// -----------

const HEAD_LEFT: screen_x_t = 280;
const HEAD_TOP: screen_y_t = 80;
const FACE_LEFT: screen_x_t = 280;
const FACE_TOP: screen_y_t = 128;
const CUP_LEFT: screen_x_t = 296;
const CUP_TOP: screen_y_t = 188;
const LEFT_SLEEVE_LEFT: screen_x_t = 290;
const LEFT_SLEEVE_TOP: screen_y_t = 200;
const EYE_CENTER_X: screen_x_t = 316;
const EYE_BOTTOM: screen_y_t = 140;

const HITBOX_LEFT: screen_x_t = 288;
const HITBOX_TOP: screen_y_t = 120;
const HITBOX_SHOT_W: pixel_t = 112;
const HITBOX_SHOT_H: pixel_t = 56;
const HITBOX_ORB_W: pixel_t = 96;
const HITBOX_ORB_H: pixel_t = 72;

// Slash pattern spawners are moved on a triangle along these points.
const SWORD_CENTER_X: screen_x_t = 410;
const SWORD_CENTER_Y: screen_y_t = 70;
const SLASH_4_CORNER_X: screen_x_t = 432;
const SLASH_4_CORNER_Y: screen_y_t = 232;
const SLASH_5_CORNER_X: screen_x_t = 198;
const SLASH_5_CORNER_Y: screen_y_t = 198;

const CUP_W: pixel_t = 32;
const CUP_RIGHT: screen_x_t = CUP_LEFT + CUP_W;
const CUP_CENTER_X: screen_x_t = CUP_LEFT + (CUP_W / 2);
// -----------

const SCROLL_BG_FN: &str = "boss7_d1.grp";
const GRZ_FN: &str = "boss8.grz";
const SIDDHAM_COL: usize = 0x9;
const FLASH_COLORS: [vc2; 3] = [3, 4, 5];

// Face
// ----

const FD_RIGHT: i16 = 0;
const FD_LEFT: i16 = 1;
const FD_CENTER: i16 = 2;
const FD_COUNT: i16 = 3;

const FE_NEUTRAL: i16 = 0;
const FE_CLOSED: i16 = 1;
const FE_GLARE: i16 = 2;
const FE_AIM: i16 = 3;
// ----

// Snakes
// ------

const SNAKE_TRAIL_COUNT: usize = 5;

#[derive(Clone, Copy)]
struct Snakes<const N: usize> {
    left: [[screen_x_t; SNAKE_TRAIL_COUNT]; N],
    top: [[screen_y_t; SNAKE_TRAIL_COUNT]; N],
    velocity_x: [pixel_t; N],
    velocity_y: [pixel_t; N],
    target_locked: [bool; N],
    target_left: [screen_x_t; N],
}

impl<const N: usize> Snakes<N> {
    const fn new() -> Self {
        Snakes {
            left: [[0; SNAKE_TRAIL_COUNT]; N],
            top: [[0; SNAKE_TRAIL_COUNT]; N],
            velocity_x: [0; N],
            velocity_y: [0; N],
            target_locked: [false; N],
            target_left: [0; N],
        }
    }

    fn wobbly_aim(&mut self, i: usize, to_left: screen_x_t, speed: pixel_t) {
        let target_left = to_left + (PLAYER_W / 2) - (DIAMOND_W / 2);
        let mut angle = iatan2(
            player_center_y() - self.top[i][0],
            target_left - self.left[i][0],
        ) as u8;
        angle = angle.wrapping_add(if (irand() % 2) == 0 { 0x28 } else { 0u8.wrapping_sub(0x28) });
        vector2(&mut self.velocity_x[i], &mut self.velocity_y[i], speed, angle);
    }

    fn spawn_and_wobbly_aim(&mut self, i: usize, origin_x: screen_x_t, origin_y: screen_y_t) {
        for t in 0..SNAKE_TRAIL_COUNT {
            self.left[i][t] = origin_x;
            self.top[i][t] = origin_y;
        }
        let to_left = unsafe { player_left };
        self.wobbly_aim(i, to_left, 6);
    }

    fn unput_update_render(&mut self) {
        let homing_threshold: screen_y_t =
            PLAYFIELD_TOP + playfield_fraction_y(5.0 / 7.0) - (DIAMOND_H / 2);

        for i in 0..N {
            if self.left[i][0] == -PIXEL_NONE {
                continue;
            }
            // The last trail sprite is the only one we have to unblit here.
            shape8x8_sloppy_unput(
                self.left[i][SNAKE_TRAIL_COUNT - 1],
                self.top[i][SNAKE_TRAIL_COUNT - 1],
            );

            // Render…? Before update?
            for t in (1..=(SNAKE_TRAIL_COUNT - 2)).rev() {
                shape8x8_diamond_put(self.left[i][t], self.top[i][t], 9);
            }
            shape8x8_diamond_put(self.left[i][0], self.top[i][0], V_WHITE);

            // Update
            if !self.target_locked[i] {
                self.target_left[i] = unsafe { player_left };
            }
            let to_left = self.target_left[i];
            self.wobbly_aim(i, to_left, 7);
            if self.top[i][0] > homing_threshold {
                self.target_locked[i] = true;
            }

            // Forward copy
            for t in (1..SNAKE_TRAIL_COUNT).rev() {
                self.left[i][t] = self.left[i][t - 1];
                self.top[i][t] = self.top[i][t - 1];
            }

            self.left[i][0] += self.velocity_x[i];
            self.top[i][0] += self.velocity_y[i];

            // Yes, that's a 30×30 hitbox around the player's center point if
            // the player is not sliding, only leaving out the edges.
            unsafe {
                if overlap_xy_ltrb_lt_gt(
                    self.left[i][0],
                    self.top[i][0],
                    player_left,
                    player_top + if player_sliding { 10 } else { 0 },
                    player_right() - DIAMOND_W,
                    player_bottom() - DIAMOND_H,
                ) && !player_invincible
                {
                    player_is_hit = true;
                }
            }
        }
    }

    fn unput_all(&self) {
        for i in 0..N {
            for t in 0..SNAKE_TRAIL_COUNT {
                shape8x8_sloppy_unput(self.left[i][t], self.top[i][t]);
            }
        }
    }
}
// ------

// State
// -----

const CHOOSE_NEW: i16 = 99;
const DIAMOND_COUNT: usize = 4;

// Indices into the per-pattern `static` spawner positions
const SPAWNER_RAIN: usize = 0;
const SPAWNER_TRIANGULAR: usize = 1;
const SPAWNER_AIMED: usize = 2;

/// Everything the original keeps in global or `static` variables.
#[derive(Clone, Copy)]
struct State {
    boss_phase: i8,
    boss_phase_frame: i16,
    boss_hp: i16,
    invincibility_frame: i16,
    invincible: bool,
    pattern_cur: i16,
    pattern_prev: i16,
    patterns_done: i16,
    initial_hp_rendered: bool,
    face_direction: i16,
    face_expression: i16,
    face_direction_can_change: bool,
    /// `interval`, `speed`, `delta_x`, or `unused`
    pattern_state: i16,
    group: pellet_group_t,
    spawnray_prev_x: screen_x_t,
    spawnray_prev_y: vram_y_t,

    velocity_bottomleft_x: pixel_t,
    velocity_bottomleft_y: pixel_t,
    velocity_topleft_x: pixel_t,
    velocity_topleft_y: pixel_t,
    diamonds_left: [screen_x_t; DIAMOND_COUNT],
    diamonds_top: [screen_y_t; DIAMOND_COUNT],
    diamonds_at_edges_frame: i16,

    cup_angle: u8,
    snakes_2: Snakes<2>,
    snakes_4: Snakes<4>,

    row_velocity_x: pixel_t,
    row_velocity_y: pixel_t,
    diamond_left: screen_x_t,
    diamond_top: screen_y_t,
    diamond_direction: i16,
    pellet_speed: subpixel_t,

    spray_offset: u8,
    spray_delta: i16,
    spray_fired: i16,

    ray_end_x: screen_x_t,
    ray_end_y: screen_y_t,

    spawner_left: [screen_x_t; 3],
    spawner_top: [screen_y_t; 3],

    laser_target_left: screen_x_t,
    right_to_left: bool,
}

const STATE_INIT: State = State {
    boss_phase: 0,
    boss_phase_frame: 0,
    boss_hp: 0,
    invincibility_frame: 0,
    invincible: false,
    pattern_cur: CHOOSE_NEW,
    pattern_prev: CHOOSE_NEW,
    patterns_done: 0,
    initial_hp_rendered: false,
    face_direction: FD_CENTER,
    face_expression: FE_NEUTRAL,
    face_direction_can_change: true,
    pattern_state: 0,
    group: PG_NONE,
    spawnray_prev_x: -PIXEL_NONE,
    spawnray_prev_y: -PIXEL_NONE,
    velocity_bottomleft_x: 0,
    velocity_bottomleft_y: 0,
    velocity_topleft_x: 0,
    velocity_topleft_y: 0,
    diamonds_left: [0; DIAMOND_COUNT],
    diamonds_top: [0; DIAMOND_COUNT],
    diamonds_at_edges_frame: 0,
    cup_angle: 0,
    snakes_2: Snakes::new(),
    snakes_4: Snakes::new(),
    row_velocity_x: 0,
    row_velocity_y: 0,
    diamond_left: 0,
    diamond_top: 0,
    diamond_direction: 0,
    pellet_speed: 0,
    spray_offset: 0,
    spray_delta: 0,
    spray_fired: 0,
    ray_end_x: 0,
    ray_end_y: 0,
    spawner_left: [0; 3],
    spawner_top: [0; 3],
    laser_target_left: 0,
    right_to_left: false,
};

static mut s: State = STATE_INIT;
// -----

pub fn konngara_phase() -> i8 {
    unsafe { s.boss_phase }
}

pub fn konngara_hp() -> i16 {
    unsafe { s.boss_hp }
}

pub fn konngara_pattern() -> i16 {
    unsafe { s.pattern_cur }
}

/// Test helper (not in the original): starts the given pattern of the current
/// phase, as if it had just been chosen.
pub fn konngara_pattern_force(pattern: i16) {
    unsafe {
        s.pattern_cur = pattern;
        s.boss_phase_frame = 1;
    }
}

pub fn konngara_init() {
    // The original gets all of this from being a freshly started process.
    unsafe { s = STATE_INIT };
    boss_palette_snap();
    konngara_setup();
}

pub fn konngara_setup() {
    unsafe {
        s.boss_hp = 18;
        hud_hp_first_white = 16;
        hud_hp_first_redwhite = 10;
        s.boss_phase = 0;
        s.boss_phase_frame = 0;
        s.face_direction_can_change = true;
        s.face_expression = FE_NEUTRAL;
        s.face_direction = FD_CENTER;
    }
}

fn konngara_ent_load() {
    unsafe {
        boss_entity_0 = CBossEntity::new();
        boss_entity_1 = CBossEntity::new();
        boss_entity_2 = CBossEntity::new();
        boss_entity_0.load("boss8_1.bos", 0); // head
        boss_entity_1.load("boss8_e1.bos", 1); // face: closed or glare
        boss_entity_2.load("boss8_e2.bos", 2); // face: aim
    }
}

/// Happens to be entirely protected from double frees. Yes, this matters.
pub fn konngara_free() {
    bos_entity_free(0);
    bos_entity_free(1);
    bos_entity_free(2);
    for i in 0..7 {
        grx_free(i);
    }
}

unsafe fn siddham_col_white() {
    z_palette_set_show(SIDDHAM_COL as vc2, 0xF, 0xF, 0xF);
}

unsafe fn siddham_col_white_in_step() {
    let c = &mut z_Palettes[SIDDHAM_COL];
    if c.r > 0x0 {
        c.r -= 1;
    }
    if c.g > 0x9 {
        c.g -= 1;
    }
    if c.b > 0xA {
        c.b -= 1;
    }
    let pal = z_Palettes;
    z_palette_set_all_show(&pal);
}

/// Konngara's replacement for stage_entrance(). Blocks until done.
pub fn konngara_load_and_entrance() {
    unsafe {
        pellet_interlace = true;

        text_fillca(b' ', TX_BLACK | TX_REVERSE);
        grp_put_palette_show(SCROLL_BG_FN);

        // ZUN bug: The only stage_palette_set() call of this fight, before the
        // fight's actual palette has been loaded.
        let pal = z_Palettes;
        stage_palette_set(&pal);

        stageobjs_init_and_render(BOSS_STAGE);

        graph_accesspage_func(1);
        grp_put_palette_show("boss8_a1.grp");

        graph_accesspage_func(0);
        mdrv2_bgm_load("ALICE.MDT");
        mdrv2_se_load(SE_FN); // ZUN bloat: Already done in main()
        mdrv2_bgm_play();

        z_palette_set_black();

        text_fillca(b' ', TX_WHITE);
        konngara_ent_load();

        // Decelerating scroll
        // -------------------
        let mut line_on_top: vram_y_t = 0;
        let mut quarters_remaining: i16 = 32; // Should be divisible by 4.
        let mut in_quarter: i16 = 0;
        let mut scroll_frame: i16 = 0;
        loop {
            z_vsync_wait_and_scrollup(line_on_top);
            line_on_top += quarters_remaining;
            for q in 0..3 {
                if in_quarter == q && line_on_top > ((RES_Y / 4) * (q + 1)) {
                    in_quarter += 1;
                    quarters_remaining -= 1;
                }
            }
            if in_quarter == 3 && line_on_top > ((RES_Y / 4) * 4) {
                in_quarter = 0;
                quarters_remaining -= 1;
                line_on_top -= RES_Y;
            }
            if quarters_remaining <= 0 {
                break;
            }
            if (scroll_frame % 8) == 0 {
                z_palette_black_in_step_to(&grp_palette);
            }
            scroll_frame += 1;
            frame_delay(1);
        }
        // -------------------

        z_vsync_wait_and_scrollup(0);
        for i in 0..7u16 {
            grz_load_single(i, GRZ_FN, i as i16);
        }

        frame_delay(40);

        // Shaking and panning
        // -------------------
        const MAGNITUDE: i16 = 16;

        // Shake (below)
        for frame in 0..32 {
            z_vsync_wait_and_scrollup((RES_Y + MAGNITUDE) - ((frame % 2) * (MAGNITUDE * 2)));
            if (frame % 8) == 0 {
                mdrv2_se_play(9);
            }
            frame_delay(1);
        }

        // "Pan" up to Konngara
        let mut line: vram_y_t = RES_Y;
        while line >= 0 {
            z_vsync_wait_and_scrollup(line);
            egc_copy_rows_1_to_0(line, MAGNITUDE * 2);
            frame_delay(1);
            line -= MAGNITUDE * 2;
        }

        // Shake
        for frame in 0..32 {
            z_vsync_wait_and_scrollup((RES_Y + MAGNITUDE) - ((frame % 2) * MAGNITUDE));
            frame_delay(1);
        }
        // -------------------

        frame_delay(30);

        // Flashing Siddhaṃ seed syllables
        siddham_col_white();
        grp_put_colorkey("boss8_d1.grp");
        grp_put_colorkey("boss8_d2.grp");
        grp_put_colorkey("boss8_d3.grp");
        grp_put_colorkey("boss8_d4.grp");

        for _ in 0..RGB4::RANGE {
            siddham_col_white_in_step();
            frame_delay(10);
        }
        graph_copy_accessed_page_to_other();
    }
}

// Face
// ----

unsafe fn head_put(direction: i16) {
    boss_entity_0.put_8_at(HEAD_LEFT, HEAD_TOP, direction);
}

unsafe fn face_aim_put(direction: i16) {
    boss_entity_2.put_8_at(FACE_LEFT, FACE_TOP, direction);
}

unsafe fn face_put(expression: i16, direction: i16) {
    boss_entity_1.put_8_at(
        FACE_LEFT,
        FACE_TOP,
        ((expression - FE_CLOSED) * FD_COUNT) + direction,
    );
}

unsafe fn face_direction_set_and_put(fd_new: i16) {
    if !s.face_direction_can_change || s.face_direction == fd_new {
        return;
    }
    for page in [1, 0] {
        graph_accesspage_func(page);
        head_put(fd_new);
    }
    if s.face_expression == FE_AIM {
        for page in [1, 0] {
            graph_accesspage_func(page);
            face_aim_put(fd_new);
        }
    } else if s.face_expression != FE_NEUTRAL {
        for page in [1, 0] {
            graph_accesspage_func(page);
            face_put(s.face_expression, fd_new);
        }
    }
    s.face_direction = fd_new;
}

unsafe fn face_expression_set_and_put(fe_new: i16) {
    if s.face_expression == fe_new {
        return;
    }
    for page in [1, 0] {
        graph_accesspage_func(page);
        if fe_new == FE_AIM {
            face_aim_put(s.face_direction);
        } else if fe_new != FE_NEUTRAL {
            face_put(fe_new, s.face_direction);
        } else {
            head_put(s.face_direction);
        }
    }
    s.face_expression = fe_new;
}
// ----

unsafe fn add_regular(left: screen_x_t, top: screen_y_t, angle: u8, speed: subpixel_t) {
    Pellets.add_single(left, top, angle, speed, PM_REGULAR, 0, 0, 0);
}

fn angle_between(from_x: screen_x_t, from_y: screen_y_t, to_x: screen_x_t, to_y: screen_y_t) -> u8 {
    iatan2(to_y - from_y, to_x - from_x) as u8
}

// Patterns
// --------

unsafe fn pattern_diamond_cross_to_edges_followed_by_rain() {
    const ORIGIN_X: screen_x_t = PLAYFIELD_CENTER_X - (DIAMOND_W / 2);
    const ORIGIN_Y: screen_y_t = PLAYFIELD_CENTER_Y + (DIAMOND_H / 2);

    let diamonds_unput = || {
        for i in 0..DIAMOND_COUNT {
            shape8x8_sloppy_unput(s.diamonds_left[i], s.diamonds_top[i]);
        }
    };
    let diamonds_put = || {
        for i in 0..DIAMOND_COUNT {
            shape8x8_diamond_put(s.diamonds_left[i], s.diamonds_top[i], 9);
        }
    };

    if s.boss_phase_frame == 10 {
        face_expression_set_and_put(FE_NEUTRAL);
    }
    if s.boss_phase_frame < 100 {
        return;
    } else if s.boss_phase_frame == 100 {
        s.group = select_for_rank(
            PG_2_SPREAD_NARROW_AIMED,
            PG_3_SPREAD_NARROW_AIMED,
            PG_5_SPREAD_WIDE_AIMED,
            PG_5_SPREAD_NARROW_AIMED,
        );

        vector2_between(
            ORIGIN_X,
            ORIGIN_Y,
            PLAYFIELD_LEFT,
            player_center_y(),
            &mut s.velocity_bottomleft_x,
            &mut s.velocity_bottomleft_y,
            7,
        );
        vector2_between(
            ORIGIN_X,
            ORIGIN_Y,
            PLAYFIELD_LEFT,
            PLAYFIELD_TOP,
            &mut s.velocity_topleft_x,
            &mut s.velocity_topleft_y,
            7,
        );

        for i in 0..DIAMOND_COUNT {
            s.diamonds_left[i] = ORIGIN_X;
            s.diamonds_top[i] = ORIGIN_Y;
        }
        Pellets.add_group(
            PLAYFIELD_LEFT + (PLAYFIELD_W / 2) - PELLET_W,
            PLAYFIELD_TOP + playfield_fraction_y(8.0 / 21.0) - (PELLET_H / 2),
            s.group,
            to_sp(3.0),
        );
        s.pattern_state = select_for_rank(18, 16, 14, 12);
        mdrv2_se_play(12);
    } else if s.diamonds_left[0] > PLAYFIELD_LEFT {
        diamonds_unput();
        s.diamonds_left[0] += s.velocity_bottomleft_x;
        s.diamonds_top[0] += s.velocity_bottomleft_y;
        s.diamonds_left[1] -= s.velocity_bottomleft_x;
        s.diamonds_top[1] += s.velocity_bottomleft_y;
        s.diamonds_left[2] += s.velocity_topleft_x;
        s.diamonds_top[2] += s.velocity_topleft_y;
        s.diamonds_left[3] -= s.velocity_topleft_x;
        s.diamonds_top[3] += s.velocity_topleft_y;
        if s.diamonds_left[0] <= PLAYFIELD_LEFT {
            s.diamonds_left[0] = PLAYFIELD_LEFT;
            s.diamonds_left[2] = PLAYFIELD_LEFT;
            s.diamonds_left[1] = PLAYFIELD_RIGHT - DIAMOND_W;
            s.diamonds_left[3] = PLAYFIELD_RIGHT - DIAMOND_W;
        } else {
            diamonds_put();
        }
        return;
    } else if s.diamonds_top[0] > PLAYFIELD_TOP {
        diamonds_unput();
        s.diamonds_top[0] -= 3;
        s.diamonds_top[1] -= 3;
        s.diamonds_left[2] += 6;
        s.diamonds_left[3] -= 6;
        if s.diamonds_top[0] <= PLAYFIELD_TOP {
            s.diamonds_top[0] = PLAYFIELD_TOP;
        } else {
            diamonds_put();
        }
        return;
    } else if s.diamonds_at_edges_frame < 200 {
        s.diamonds_at_edges_frame += 1;
        if (s.diamonds_at_edges_frame % s.pattern_state) == 0 {
            let speed = to_sp(2.5);

            let mut from_left: screen_x_t = PLAYFIELD_LEFT;
            let mut from_top: screen_y_t = playfield_rand_y(0.0, 25.0 / 42.0);
            let mut to_left: screen_x_t = playfield_rand_x(0.375, 1.0);
            let to_top: screen_y_t = PLAYFIELD_BOTTOM;
            add_regular(
                from_left,
                from_top,
                angle_between(from_left, from_top, to_left, to_top),
                speed,
            );

            from_left = PLAYFIELD_RIGHT - PELLET_W;
            from_top = playfield_rand_y(0.0, 25.0 / 42.0);
            to_left = playfield_rand_x(0.0, 0.625);
            add_regular(
                from_left,
                from_top,
                angle_between(from_left, from_top, to_left, to_top),
                speed,
            );

            from_top = PLAYFIELD_TOP;
            for _ in 0..2 {
                from_left = playfield_rand_x(0.0, 1.0);
                to_left = playfield_rand_x(0.0, 1.0);
                add_regular(
                    from_left,
                    from_top,
                    angle_between(from_left, from_top, to_left, to_top),
                    speed,
                );
            }

            from_left = playfield_rand_x(0.0, 1.0);
            Pellets.add_group(from_left, from_top, PG_1_AIMED, speed);
        }
        return;
    } else {
        s.boss_phase_frame = 0;
    }
    s.diamonds_at_edges_frame = 0;
}

unsafe fn pattern_symmetrical_from_cup_fire(angle: u8) {
    add_regular(CUP_RIGHT, CUP_TOP, angle, s.pattern_state);
    add_regular(CUP_LEFT, CUP_TOP, angle, s.pattern_state);
}

unsafe fn pattern_symmetrical_from_cup() {
    if s.boss_phase_frame == 10 {
        face_expression_set_and_put(FE_CLOSED);
    }
    if s.boss_phase_frame < 100 {
        return;
    }
    if s.boss_phase_frame == 100 {
        s.cup_angle = 0x40;
        s.pattern_state = select_subpixel_for_rank(5.0, 5.0, 6.0, 7.0);
    }
    if s.boss_phase_frame < 140 && (s.boss_phase_frame % 8) == 0 {
        pattern_symmetrical_from_cup_fire(0x40);
        return;
    }
    if s.boss_phase_frame < 220 && (s.boss_phase_frame % 8) == 0 {
        s.cup_angle = s.cup_angle.wrapping_add(0x05);
        pattern_symmetrical_from_cup_fire(s.cup_angle);
        pattern_symmetrical_from_cup_fire(0x80u8.wrapping_sub(s.cup_angle));
        return;
    }
    if s.boss_phase_frame < 300 && (s.boss_phase_frame % 8) == 0 {
        s.cup_angle = s.cup_angle.wrapping_sub(0x0C);
        pattern_symmetrical_from_cup_fire(s.cup_angle);
        pattern_symmetrical_from_cup_fire(0x80u8.wrapping_sub(s.cup_angle));
    }
    if s.boss_phase_frame >= 300 {
        s.boss_phase_frame = 0;
    }
}

unsafe fn pattern_two_homing_snakes_and_semicircle_spreads() {
    if s.boss_phase_frame == 10 {
        face_expression_set_and_put(FE_GLARE);
    }
    if s.boss_phase_frame < 100 {
        return;
    }
    if s.boss_phase_frame == 100 {
        s.snakes_2.target_locked = [false; 2];
        s.snakes_2.spawn_and_wobbly_aim(0, CUP_CENTER_X, CUP_TOP);
        s.snakes_2.left[1][0] = -PIXEL_NONE;
        mdrv2_se_play(12);
        return;
    }
    if s.boss_phase_frame < 500 {
        s.snakes_2.unput_update_render();
        if s.boss_phase_frame == 150 {
            s.snakes_2.spawn_and_wobbly_aim(1, CUP_CENTER_X, CUP_TOP);
            mdrv2_se_play(12);
        }

        if s.boss_phase_frame > (240 - (rank as i16 * 40)) && (s.boss_phase_frame % 40) == 0 {
            const SPREAD: i16 = 10;

            let mut angle = (irand() % (0x80 / SPREAD)) as u8;
            let (pellet_left, pellet_top) = match s.boss_phase_frame % 120 {
                0 => (SWORD_CENTER_X, SWORD_CENTER_Y),
                40 => (EYE_CENTER_X, EYE_BOTTOM),
                _ => (CUP_CENTER_X, CUP_TOP),
            };

            for i in 0..SPREAD {
                let speed: subpixel_t = to_sp(2.5)
                    + match i % 4 {
                        1 => to_sp(1.0),
                        3 => to_sp(2.0),
                        _ => to_sp(0.0),
                    };
                add_regular(pellet_left, pellet_top, 0x80u8.wrapping_sub(angle), speed);
                add_regular(pellet_left, pellet_top, angle, speed);
                angle = angle.wrapping_add((0x80 / SPREAD) as u8);
            }
            mdrv2_se_play(7);
        }
    } else {
        s.snakes_2.unput_all();
        s.boss_phase_frame = 0;
    }
}

// Aimed rows from the top
const DD_RIGHT: i16 = 0;
const DD_LEFT: i16 = 1;
const DD_DOWN_START: i16 = 2;
const DD_TO_INITIAL_POSITION: i16 = 99;

unsafe fn pattern_aimed_rows_from_top() {
    const DIAMOND_SPEED: pixel_t = 8;
    const ROW_MARGIN: pixel_t = PLAYFIELD_W / 10;
    const DD_DOWN_END: i16 = DD_DOWN_START + (ROW_MARGIN / DIAMOND_SPEED);

    if s.boss_phase_frame == 10 {
        face_expression_set_and_put(FE_NEUTRAL);
    }
    if s.boss_phase_frame < 100 {
        return;
    }
    if s.boss_phase_frame == 100 {
        vector2_between(
            LEFT_SLEEVE_LEFT,
            LEFT_SLEEVE_TOP,
            PLAYFIELD_LEFT + ROW_MARGIN,
            PLAYFIELD_TOP,
            &mut s.row_velocity_x,
            &mut s.row_velocity_y,
            DIAMOND_SPEED * 2,
        );
        s.diamond_left = LEFT_SLEEVE_LEFT;
        s.diamond_top = LEFT_SLEEVE_TOP;
        s.pellet_speed = to_sp(3.0);
        mdrv2_se_play(12);
        s.diamond_direction = DD_TO_INITIAL_POSITION;
        s.pattern_state = select_for_rank(12, 10, 8, 6);
        return;
    }
    if s.diamond_direction == DD_TO_INITIAL_POSITION {
        shape8x8_sloppy_unput(s.diamond_left, s.diamond_top);
        s.diamond_left += s.row_velocity_x;
        s.diamond_top += s.row_velocity_y;

        if s.diamond_top <= PLAYFIELD_TOP {
            s.diamond_left = PLAYFIELD_LEFT + ROW_MARGIN;
            s.diamond_top = PLAYFIELD_TOP;
            s.diamond_direction = DD_RIGHT;
            return;
        }
        shape8x8_diamond_put(s.diamond_left, s.diamond_top, 9);
    } else if s.diamond_direction < DD_TO_INITIAL_POSITION {
        shape8x8_sloppy_unput(s.diamond_left, s.diamond_top);

        // That's quite the roundabout way of saying "-8, 0, or +8"...
        s.diamond_left += DIAMOND_SPEED
            + match s.diamond_direction {
                DD_RIGHT => 0,
                DD_LEFT => -DIAMOND_SPEED * 2,
                _ => -DIAMOND_SPEED,
            };
        if s.diamond_direction >= DD_DOWN_START {
            s.diamond_top += DIAMOND_SPEED;
            s.diamond_direction += 1;
            if s.diamond_direction >= DD_DOWN_END {
                s.diamond_direction = if s.diamond_left > PLAYFIELD_CENTER_X {
                    DD_LEFT
                } else {
                    DD_RIGHT
                };
            }
        }
        if s.diamond_left > (PLAYFIELD_RIGHT - ROW_MARGIN) {
            s.diamond_direction = DD_DOWN_START;
            s.diamond_left = PLAYFIELD_RIGHT - ROW_MARGIN;
        } else if s.diamond_left < (PLAYFIELD_LEFT + ROW_MARGIN) {
            s.diamond_direction = DD_DOWN_START;
            s.diamond_left = PLAYFIELD_LEFT + ROW_MARGIN;
        }
        if s.diamond_top >= (PLAYFIELD_TOP + (ROW_MARGIN * 3)) {
            s.boss_phase_frame = 0;
            return;
        }
        if s.diamond_direction < DD_DOWN_START && (s.boss_phase_frame % s.pattern_state) == 0 {
            Pellets.add_group(s.diamond_left, s.diamond_top, PG_1_AIMED, s.pellet_speed);
            s.pellet_speed += to_sp(0.125);
        }
        shape8x8_diamond_put(s.diamond_left, s.diamond_top, 6);
    }
}

unsafe fn pattern_aimed_spray_from_cup() {
    if s.boss_phase_frame == 10 {
        face_expression_set_and_put(FE_CLOSED);
    }
    if s.boss_phase_frame < 100 {
        return;
    }
    if s.boss_phase_frame == 100 {
        s.spray_offset = 0x20;
        s.spray_delta = -0x08;
        s.spray_fired = 0;
        s.pattern_state = select_for_rank(5, 4, 3, 2);
    }
    if (s.boss_phase_frame % s.pattern_state) == 0 {
        // Aimed from a point quite a bit away from where the pellets are
        // actually fired.
        let mut angle = iatan2(
            player_top - (CUP_TOP - 4),
            player_left - (CUP_CENTER_X - 34),
        ) as u8;
        angle = angle.wrapping_add(s.spray_offset);
        s.spray_offset = s.spray_offset.wrapping_add(s.spray_delta as u8);
        s.spray_fired += 1;
        if s.spray_fired > 8 {
            s.spray_delta = -s.spray_delta;
            s.spray_fired = 0;
        }
        add_regular(CUP_CENTER_X, CUP_TOP, angle, to_sp(3.0));
    }
    if s.boss_phase_frame >= 700 {
        s.boss_phase_frame = 0;
    }
}

unsafe fn pattern_four_homing_snakes() {
    if s.boss_phase_frame == 10 {
        face_expression_set_and_put(FE_GLARE);
    }
    if s.boss_phase_frame < 100 {
        return;
    }
    if s.boss_phase_frame == 100 {
        s.snakes_4.target_locked = [false; 4];
        s.snakes_4.spawn_and_wobbly_aim(0, CUP_CENTER_X, CUP_TOP);
        for i in 1..4 {
            s.snakes_4.left[i][0] = -PIXEL_NONE;
        }
        s.pattern_state = select_for_rank(18, 16, 14, 12); // unused
        mdrv2_se_play(12);
        return;
    }
    if s.boss_phase_frame < 400 {
        s.snakes_4.unput_update_render();
        if s.boss_phase_frame == 150 {
            s.snakes_4.spawn_and_wobbly_aim(1, CUP_CENTER_X, CUP_TOP);
            mdrv2_se_play(12);
        }
        if s.boss_phase_frame == 200 {
            s.snakes_4.spawn_and_wobbly_aim(2, LEFT_SLEEVE_LEFT, LEFT_SLEEVE_TOP);
            mdrv2_se_play(12);
        }
        if s.boss_phase_frame == 250 {
            s.snakes_4.spawn_and_wobbly_aim(3, LEFT_SLEEVE_LEFT, LEFT_SLEEVE_TOP);
            mdrv2_se_play(12);
        }
    } else {
        s.snakes_4.unput_all();
        s.boss_phase_frame = 0;
    }
}

unsafe fn swordray_unput_put_and_move(delta_x: pixel_t, delta_y: pixel_t) {
    spawnray_unput_and_put_func(
        &mut s.spawnray_prev_x,
        &mut s.spawnray_prev_y,
        SWORD_CENTER_X,
        SWORD_CENTER_Y,
        s.ray_end_x,
        s.ray_end_y,
        6,
        false,
    );
    s.ray_end_x = s.ray_end_x.wrapping_add(delta_x);
    s.ray_end_y = s.ray_end_y.wrapping_add(delta_y);
}

unsafe fn pattern_rain_from_edges() {
    const SPEED: pixel_t = 8;
    const FRAMES_VERTICAL: i16 = 25;
    const FRAMES_HORIZONTAL: i16 = PLAYFIELD_W / SPEED;

    const KEYFRAME_0: i16 = 100;
    const KEYFRAME_1: i16 = KEYFRAME_0 + FRAMES_VERTICAL; // up
    const KEYFRAME_2: i16 = KEYFRAME_1 + FRAMES_HORIZONTAL; // right
    const KEYFRAME_3: i16 = KEYFRAME_2 + FRAMES_VERTICAL; // down
    const KEYFRAME_4: i16 = KEYFRAME_3 + FRAMES_VERTICAL; // up
    const KEYFRAME_5: i16 = KEYFRAME_4 + FRAMES_HORIZONTAL; // left
    const KEYFRAME_6: i16 = KEYFRAME_5 + FRAMES_VERTICAL; // down

    const END_Y_BOTTOM: screen_y_t = PLAYFIELD_TOP + (SPEED * FRAMES_VERTICAL);

    if s.boss_phase_frame == 10 {
        face_expression_set_and_put(FE_AIM);
    }
    if s.boss_phase_frame < KEYFRAME_0 {
        return;
    }
    if s.boss_phase_frame == KEYFRAME_0 {
        s.ray_end_x = PLAYFIELD_LEFT;
        s.ray_end_y = END_Y_BOTTOM;
        s.pattern_state = select_for_rank(5, 3, 2, 2);
    }

    // Sets the ray to the start point of the next segment, then moves it.
    let jump = |x: screen_x_t, y: screen_y_t, delta_x: pixel_t, delta_y: pixel_t| {
        s.ray_end_x = x;
        s.ray_end_y = y;
        swordray_unput_put_and_move(delta_x, delta_y);
    };

    if s.boss_phase_frame < KEYFRAME_1 {
        swordray_unput_put_and_move(0, -SPEED);
    } else if s.boss_phase_frame == KEYFRAME_1 {
        jump(PLAYFIELD_LEFT, PLAYFIELD_TOP, SPEED, 0);
    } else if s.boss_phase_frame < KEYFRAME_2 {
        swordray_unput_put_and_move(SPEED, 0);
    } else if s.boss_phase_frame == KEYFRAME_2 {
        jump(PLAYFIELD_RIGHT - 1, PLAYFIELD_TOP, 0, SPEED);
    } else if s.boss_phase_frame < KEYFRAME_3 {
        swordray_unput_put_and_move(0, SPEED);
    } else if s.boss_phase_frame == KEYFRAME_3 {
        jump(PLAYFIELD_RIGHT - 1, END_Y_BOTTOM, 0, -SPEED);
    } else if s.boss_phase_frame < KEYFRAME_4 {
        swordray_unput_put_and_move(0, -SPEED);
    } else if s.boss_phase_frame == KEYFRAME_4 {
        jump(PLAYFIELD_RIGHT - 1, PLAYFIELD_TOP, -SPEED, 0);
    } else if s.boss_phase_frame < KEYFRAME_5 {
        swordray_unput_put_and_move(-SPEED, 0);
    } else if s.boss_phase_frame == KEYFRAME_5 {
        jump(PLAYFIELD_LEFT, PLAYFIELD_TOP, 0, SPEED);
    } else if s.boss_phase_frame < KEYFRAME_6 {
        swordray_unput_put_and_move(0, SPEED);
    } else if s.boss_phase_frame == KEYFRAME_6 {
        // Changing the end point immediately before unblitting?! Doesn't
        // leave any visible glitches though.
        s.ray_end_y -= SPEED;
        graph_r_line_unput(SWORD_CENTER_X, SWORD_CENTER_Y, s.ray_end_x, s.ray_end_y);
        s.boss_phase_frame = 0;
    }
    if (s.boss_phase_frame % 10) == 0 {
        mdrv2_se_play(6);
    }
    if (s.boss_phase_frame % s.pattern_state) == 0 {
        pellets_add_single_rain(s.ray_end_x, s.ray_end_y, (irand() & 0x7F) as u8, 2.0);
        pellets_add_single_rain(s.ray_end_x, s.ray_end_y, (irand() & 0x7F) as u8, 2.0);
    }
}

// Slash
// -----

const SLASH_0_FRAME: i16 = 50;
const SLASH_1_FRAME: i16 = 60;
const SLASH_2_FRAME: i16 = 100;
const SLASH_3_FRAME: i16 = 120;
const SLASH_4_FRAME: i16 = 140;
const SLASH_4_5_FRAME: i16 = 150;
const SLASH_5_FRAME: i16 = 160;
const SLASH_6_FRAME: i16 = 170;

fn slash_put(image: u16) {
    for page in [1, 0] {
        graph_accesspage_func(page);
        grx_put(image);
    }
}

unsafe fn slash_animate() {
    const CELS: [(i16, u16); 7] = [
        (SLASH_0_FRAME, 0),
        (SLASH_1_FRAME, 1),
        (SLASH_2_FRAME, 2),
        (SLASH_3_FRAME, 3),
        (SLASH_4_FRAME, 4),
        (SLASH_5_FRAME, 5),
        (SLASH_6_FRAME, 6),
    ];
    for (frame, image) in CELS {
        if s.boss_phase_frame < frame {
            return;
        }
        if s.boss_phase_frame == frame {
            slash_put(image);
            if image == 0 {
                mdrv2_se_play(8);
            }
        }
    }
    if s.boss_phase_frame > 200 {
        s.boss_phase_frame = 0;
        s.face_direction_can_change = true;
    }
}

unsafe fn slash_spawner_step_from_2_to_4(i: usize, steps: i16) {
    let frames = SLASH_4_FRAME - SLASH_2_FRAME;
    s.spawner_left[i] += (SLASH_4_CORNER_X - SWORD_CENTER_X) / (frames / steps);
    s.spawner_top[i] += (SLASH_4_CORNER_Y - SWORD_CENTER_Y) / (frames / steps);
}

unsafe fn slash_spawner_step_from_4_to_4_5(i: usize, steps: i16) {
    let frames = SLASH_4_5_FRAME - SLASH_5_FRAME; // yes, backwards
    s.spawner_left[i] -= (SLASH_5_CORNER_X - SLASH_4_CORNER_X) / (frames / steps);
    s.spawner_top[i] -= (SLASH_5_CORNER_Y - SLASH_4_CORNER_Y) / (frames / steps);
}

unsafe fn slash_spawner_step_from_4_5_to_6(i: usize, steps: i16) {
    let frames = SLASH_6_FRAME - SLASH_4_5_FRAME;
    s.spawner_left[i] -= (SLASH_5_CORNER_X - SWORD_CENTER_X) / (frames / steps);
    s.spawner_top[i] -= (SLASH_5_CORNER_Y - SWORD_CENTER_Y) / (frames / steps);
}

unsafe fn slash_setup(i: usize, expression: i16) {
    face_direction_set_and_put(FD_CENTER);
    face_expression_set_and_put(expression);
    s.face_direction_can_change = false;
    s.spawner_left[i] = SWORD_CENTER_X;
    s.spawner_top[i] = SWORD_CENTER_Y;
}

unsafe fn spawner_set(i: usize, left: screen_x_t, top: screen_y_t) {
    s.spawner_left[i] = left;
    s.spawner_top[i] = top;
}

unsafe fn slash_rain_fire() {
    let (left, top) = (s.spawner_left[SPAWNER_RAIN], s.spawner_top[SPAWNER_RAIN]);
    pellets_add_single_rain(left, top, (irand() % 0x7F) as u8, 0.0);
    pellets_add_single_rain(left, top, (irand() % 0x7F) as u8, 0.0);
}

unsafe fn pattern_slash_rain() {
    const I: usize = SPAWNER_RAIN;

    if s.boss_phase_frame == 10 {
        slash_setup(I, FE_CLOSED);
        s.pattern_state = select_for_rank(5, 3, 2, 1);
    }

    slash_animate();

    if s.boss_phase_frame < SLASH_2_FRAME {
        return;
    }
    if s.boss_phase_frame < SLASH_4_FRAME && (s.boss_phase_frame % s.pattern_state) == 0 {
        slash_rain_fire();
        slash_spawner_step_from_2_to_4(I, s.pattern_state);
    }

    if s.boss_phase_frame == SLASH_4_FRAME {
        spawner_set(I, SLASH_4_CORNER_X, SLASH_4_CORNER_Y);
        // Originally meant to be the step interval between cels 4 and 5?
        s.pattern_state = select_for_rank(3, 2, 2, 2);
    }
    if s.boss_phase_frame < SLASH_4_FRAME {
        return;
    }
    if s.boss_phase_frame < SLASH_4_5_FRAME {
        slash_rain_fire();
        slash_spawner_step_from_4_to_4_5(I, 1);
    }

    if s.boss_phase_frame == SLASH_4_5_FRAME {
        spawner_set(I, SLASH_5_CORNER_X, SLASH_5_CORNER_Y);
        s.pattern_state = select_for_rank(3, 2, 1, 1);
    }
    if s.boss_phase_frame < SLASH_4_5_FRAME {
        return;
    }
    if s.boss_phase_frame < SLASH_6_FRAME && (s.boss_phase_frame % s.pattern_state) == 0 {
        slash_rain_fire();
        slash_spawner_step_from_4_5_to_6(I, s.pattern_state);
    }
}

/// Shared by the triangular and the aimed variant.
unsafe fn slash_fire_along_path(i: usize, fire: unsafe fn(screen_x_t, screen_y_t)) {
    slash_animate();

    if s.boss_phase_frame < SLASH_2_FRAME {
        return;
    }
    if s.boss_phase_frame < SLASH_4_FRAME && (s.boss_phase_frame % 3) == 0 {
        fire(s.spawner_left[i], s.spawner_top[i]);
        slash_spawner_step_from_2_to_4(i, 3);
    }

    if s.boss_phase_frame == SLASH_4_FRAME {
        spawner_set(i, SLASH_4_CORNER_X, SLASH_4_CORNER_Y);
    }
    if s.boss_phase_frame < SLASH_4_FRAME {
        return;
    }
    if s.boss_phase_frame < SLASH_4_5_FRAME {
        fire(s.spawner_left[i], s.spawner_top[i]);
        slash_spawner_step_from_4_to_4_5(i, 1);
    }

    if s.boss_phase_frame == SLASH_4_5_FRAME {
        spawner_set(i, SLASH_5_CORNER_X, SLASH_5_CORNER_Y);
    }
    if s.boss_phase_frame < SLASH_4_5_FRAME {
        return;
    }
    if s.boss_phase_frame < SLASH_6_FRAME && (s.boss_phase_frame % 2) == 0 {
        fire(s.spawner_left[i], s.spawner_top[i]);
        slash_spawner_step_from_4_5_to_6(i, 2);
    }
}

unsafe fn slash_triangular_fire(left: screen_x_t, top: screen_y_t) {
    add_regular(left, top, 0x20, s.pattern_state);
    add_regular(left, top, 0x60, s.pattern_state);
}

unsafe fn slash_aimed_fire(left: screen_x_t, top: screen_y_t) {
    Pellets.add_group(left, top, PG_1_AIMED, s.pattern_state);
}

unsafe fn pattern_slash_triangular() {
    if s.boss_phase_frame == 10 {
        slash_setup(SPAWNER_TRIANGULAR, FE_AIM);
        s.pattern_state = select_subpixel_for_rank(2.0, 3.0, 4.0, 4.5);
    }
    slash_fire_along_path(SPAWNER_TRIANGULAR, slash_triangular_fire);
}

unsafe fn pattern_slash_aimed() {
    if s.boss_phase_frame == 10 {
        slash_setup(SPAWNER_AIMED, FE_AIM);
        s.pattern_state = select_subpixel_for_rank(4.0, 5.0, 5.5, 6.0);
    }
    slash_fire_along_path(SPAWNER_AIMED, slash_aimed_fire);
}
// -----

unsafe fn pattern_lasers_and_3_spread() {
    const INTERVAL: i16 = 10;

    if s.boss_phase_frame == 10 {
        face_expression_set_and_put(FE_AIM);
    }
    if s.boss_phase_frame < 100 {
        return;
    }
    if s.boss_phase_frame == 100 {
        s.right_to_left = (irand() % 2) != 0;

        // Divisor = number of lasers that are effectively fired.
        s.pattern_state = select_for_rank(
            PLAYFIELD_W / 5,
            (PLAYFIELD_W as f32 / 6.66) as pixel_t,
            PLAYFIELD_W / 8,
            PLAYFIELD_W / 10,
        );
    }
    if (s.boss_phase_frame % INTERVAL) == 0 {
        let offset = ((s.boss_phase_frame - 100) / INTERVAL).wrapping_mul(s.pattern_state);
        s.laser_target_left = if !s.right_to_left {
            PLAYFIELD_LEFT + offset
        } else {
            PLAYFIELD_RIGHT - offset
        };

        let i = (s.boss_phase_frame / INTERVAL) as usize % SHOOTOUT_LASER_COUNT;
        shootout_lasers[i].spawn(
            SWORD_CENTER_X,
            SWORD_CENTER_Y,
            s.laser_target_left,
            PLAYFIELD_BOTTOM,
            to_sp(8.5) / 2,
            V_WHITE,
            30,
            5,
        );
        mdrv2_se_play(6);

        if (!s.right_to_left && s.laser_target_left >= PLAYFIELD_RIGHT)
            || (s.right_to_left && s.laser_target_left <= PLAYFIELD_LEFT)
        {
            s.boss_phase_frame = 0;
        }

        Pellets.add_group(
            SWORD_CENTER_X,
            SWORD_CENTER_Y,
            PG_3_SPREAD_WIDE_AIMED,
            to_sp(4.5),
        );
    }
}

unsafe fn pattern_semicircle_rain_from_sleeve() {
    const SPREAD: i16 = 10;

    if s.boss_phase_frame == 10 {
        face_expression_set_and_put(FE_AIM);
    }
    if s.boss_phase_frame < 100 {
        return;
    }
    if (s.boss_phase_frame % 20) == 0 {
        let mut angle: u8 = 0x00;
        for _ in 0..SPREAD {
            pellets_add_single_rain(LEFT_SLEEVE_LEFT, LEFT_SLEEVE_TOP, angle, 2.0);
            angle = angle.wrapping_sub((0x80 / SPREAD) as u8);
        }
        mdrv2_se_play(7);
    } else if (s.boss_phase_frame % 20) == 10 {
        let mut angle: u8 = 0x00;
        for _ in 0..SPREAD {
            Pellets.add_single(
                LEFT_SLEEVE_LEFT,
                LEFT_SLEEVE_TOP,
                angle,
                to_sp(2.0),
                PM_FALL_STRAIGHT_FROM_TOP_THEN_REGULAR,
                to_sp(3.0),
                0,
                0,
            );
            angle = angle.wrapping_sub((0x80 / SPREAD) as u8);
        }
        mdrv2_se_play(7);
    }
    if s.boss_phase_frame >= 300 {
        s.boss_phase_frame = 0;
    }
}
// --------

// Phases
// ------

unsafe fn hit_update_and_render() {
    let colliding = overlap_xy_xywh_le_ge_2(
        orb_cur_left,
        orb_cur_top,
        HITBOX_LEFT,
        HITBOX_TOP,
        HITBOX_ORB_W - ORB_W,
        HITBOX_ORB_H - ORB_H,
    );
    boss_hit_update_and_render(
        &mut s.invincibility_frame,
        &mut s.invincible,
        &mut s.boss_hp,
        &FLASH_COLORS,
        10000,
        boss_nop,
        colliding,
        (HITBOX_LEFT, HITBOX_TOP, HITBOX_SHOT_W, HITBOX_SHOT_H),
    );
}

unsafe fn phase_next(phase_new: i8) {
    s.boss_phase = phase_new;
    s.boss_phase_frame = 0;
    s.invincibility_frame = 0;
    s.pattern_cur = CHOOSE_NEW;
    s.patterns_done = 0;
    if (phase_new & 1) != 0 {
        face_expression_set_and_put(FE_NEUTRAL);
    }
}

unsafe fn frame_common() {
    s.boss_phase_frame += 1;
    s.invincibility_frame += 1;

    let fd_new = if player_left < 198 {
        FD_LEFT
    } else if player_left > 396 {
        FD_RIGHT
    } else {
        FD_CENTER
    };
    face_direction_set_and_put(fd_new);
}

unsafe fn pattern_choose(frame_min: i16, count_on_first_try: i16, count_on_second_try: i16) {
    if s.boss_phase_frame > frame_min {
        s.boss_phase_frame = 1;
        s.pattern_cur = irand() % count_on_first_try;
        if s.pattern_cur == s.pattern_prev {
            s.pattern_cur = irand() % count_on_second_try;
        }
        s.pattern_prev = s.pattern_cur;
        s.patterns_done += 1;
    }
}

/// The end of each frame of the attack phases.
unsafe fn pattern_end_check() {
    if s.boss_phase_frame == 0 {
        face_expression_set_and_put(FE_NEUTRAL);
        s.pattern_cur = CHOOSE_NEW;
    }
    hit_update_and_render();
}

unsafe fn phase_end_check(patterns_max: i16, hp_below: i16, phase_new: i8) {
    if !s.invincible
        && (s.patterns_done >= patterns_max || s.boss_hp < hp_below)
        && s.pattern_cur == CHOOSE_NEW
    {
        phase_next(phase_new);
    }
}

unsafe fn phase_siddham_flash(next_phase: i8) {
    if s.boss_phase_frame == 50 {
        siddham_col_white();
    }
    if s.boss_phase_frame > 50 && (s.boss_phase_frame % 4) == 0 {
        siddham_col_white_in_step();
    }

    hit_update_and_render();
    if !s.invincible && s.boss_phase_frame > 120 {
        phase_next(next_phase);
    }
}

unsafe fn kuji_flash(white: bool) {
    let v = if white { 0xF } else { 0x0 };
    z_palette_set_show(0, v, v, v);
}

unsafe fn kuji_put(white: bool, image: i16) {
    if image == 7 {
        kuji_flash(white);
        grz_load_single(0, GRZ_FN, image);
    } else {
        z_graph_clear();
        grz_load_single(0, GRZ_FN, image);
        kuji_flash(white);
    }
    grx_put(0);
    if image == 15 {
        grx_free(0);
    }
    frame_delay(10);
}

/// Blocks until done.
unsafe fn defeat_sequence() {
    z_text_print(b"\x1B*"); // Clear text RAM
    konngara_free();
    z_graph_clear();
    mdrv2_bgm_stop();

    for image in 7..=15 {
        kuji_put((image % 2) == 0, image);
    }

    s.boss_phase_frame = 0;
    loop {
        const MAGNITUDE: i16 = -8;

        s.boss_phase_frame += 1;
        if (s.boss_phase_frame % 4) == 0 {
            z_palette_black_out_step();
            mdrv2_se_play(7);
        }
        z_vsync_wait_and_scrollup(
            (RES_Y - MAGNITUDE) - ((s.boss_phase_frame % 2) * (MAGNITUDE * 2)),
        );
        if s.boss_phase_frame > 64 {
            break;
        }
        frame_delay(1);
    }

    // Blit the scroll background, while covering the blit with ridiculously
    // slow text RAM clears to black and back to transparency. (The original
    // also switches the console to "graph mode" around this, which has no
    // effect when printing spaces.)
    text_fill_black();
    grp_put_palette_show(SCROLL_BG_FN);
    z_palette_set_black();
    text_clear_sloppy();

    // Final scroll
    let mut line_on_top: vram_y_t = 0;
    let scroll_speed: pixel_t = 32;
    let mut scroll_frame: i16 = 0;
    loop {
        z_vsync_wait_and_scrollup(line_on_top);
        line_on_top += scroll_speed;
        if line_on_top > RES_Y {
            line_on_top -= RES_Y;
        }
        if scroll_frame < 150 {
            if (scroll_frame % 8) == 0 {
                z_palette_black_in_step_to(&grp_palette);
                mdrv2_se_play(7);
            }
        } else if (scroll_frame % 8) == 0 {
            if scroll_frame == 192 {
                // We aren't playing anything, though?
                mdrv2_bgm_fade_out_nonblock();
            }
            z_palette_black_out_step();
            if z_Palettes[V_WHITE as usize].r == 0 {
                break;
            }
            if scroll_frame < 220 {
                mdrv2_se_play(7);
            }
        }
        scroll_frame += 1;
        frame_delay(1);
    }

    z_vsync_wait_and_scrollup(0);

    // Jigoku clear! Grant 50,000 score points in the fanciest way
    for _ in 0..5 {
        score = score.wrapping_add(10000);
    }
    konngara_free(); // Yes, we already did this above
    game_cleared = true;
}

/// Runs one frame of the fight.
pub fn konngara_main() {
    unsafe {
        match s.boss_phase {
            0 => {
                s.boss_phase = 1;
                s.pattern_prev = CHOOSE_NEW;
                s.pattern_cur = CHOOSE_NEW;
                s.patterns_done = 0;
                s.boss_phase_frame = 0;
                s.invincibility_frame = 0;
                s.invincible = false;
                s.initial_hp_rendered = false;
                boss_palette_snap();
                irand_init(frame_rand);
            }
            1 => {
                // ZUN bug: See the original for how debug mode damage can
                // corrupt the heap here.
                hud_hp_increment_render(
                    &mut s.initial_hp_rendered,
                    s.boss_hp,
                    s.boss_phase_frame,
                );

                frame_common();
                match s.pattern_cur {
                    0 => pattern_diamond_cross_to_edges_followed_by_rain(),
                    1 => pattern_symmetrical_from_cup(),
                    2 => pattern_two_homing_snakes_and_semicircle_spreads(),
                    CHOOSE_NEW => pattern_choose(120, 3, 3),
                    _ => {}
                }
                pattern_end_check();
                phase_end_check(7, 16, 2);
            }
            2 => {
                frame_common();
                phase_siddham_flash(3);
            }
            3 => {
                frame_common();
                match s.pattern_cur {
                    0 => pattern_aimed_rows_from_top(),
                    1 => pattern_aimed_spray_from_cup(),
                    2 => pattern_four_homing_snakes(),
                    3 => pattern_rain_from_edges(),
                    CHOOSE_NEW => pattern_choose(120, 4, 4),
                    _ => {}
                }
                pattern_end_check();
                phase_end_check(9, 13, 4);
            }
            4 => {
                frame_common();
                phase_siddham_flash(5);
            }
            5 => {
                frame_common();
                match s.pattern_cur {
                    0 => pattern_slash_rain(),
                    1 => pattern_lasers_and_3_spread(),
                    2 => pattern_slash_triangular(),
                    CHOOSE_NEW => pattern_choose(120, 3, 2),
                    _ => {}
                }
                pattern_end_check();
                phase_end_check(6, 10, 6);
            }
            6 => {
                frame_common();
                phase_siddham_flash(7);
            }
            7 => {
                frame_common();
                match s.pattern_cur {
                    0 => pattern_diamond_cross_to_edges_followed_by_rain(),
                    1 => pattern_symmetrical_from_cup(),
                    2 => pattern_two_homing_snakes_and_semicircle_spreads(),
                    3 => pattern_aimed_rows_from_top(),
                    4 => pattern_aimed_spray_from_cup(),
                    5 => pattern_four_homing_snakes(),
                    6 => pattern_rain_from_edges(),
                    7 => pattern_slash_rain(),
                    8 => pattern_lasers_and_3_spread(),
                    9 => pattern_slash_triangular(),
                    10 => pattern_semicircle_rain_from_sleeve(),
                    11 => pattern_slash_aimed(),
                    CHOOSE_NEW => pattern_choose(5, 12, 2),
                    _ => {}
                }
                pattern_end_check();
                if s.boss_hp > 0 {
                    return;
                }
                defeat_sequence();
            }
            _ => {}
        }
    }
}
