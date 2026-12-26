//! Port of th01/main/stage/stageobj.hpp + stageobj.cpp: cards, bumpers, bumper
//! bars, turrets and portals.

use super::stages::stage_is_boss;
use crate::libs::master_lib::random::irand;
use crate::pc98::*;
use crate::planar::*;
use crate::th01::common::STAGES_PER_SCENE;
use crate::th01::formats::pf::{arc_file_free, arc_file_get, arc_file_load};
use crate::th01::formats::ptn::ptn_sloppy_unput_16;
use crate::th01::formats::ptn_0to1::ptn_copy_8_0_to_1;
use crate::th01::formats::ptn_data::{ptn_t, ptn_with_id, PTN_H};
use crate::th01::formats::ptn_main::ptn_put_8;
use crate::th01::formats::stagedat::*;
use crate::th01::hardware::frmdelay::frame_delay;
use crate::th01::hardware::graph::graph_accesspage_func;
use crate::th01::main::bullet::pellet::*;
use crate::th01::main::player::orb::*;
use crate::th01::main::playfld::*;
use crate::th01::main_01::first_stage_in_scene;
use crate::th01::math::subpixel::to_sp;
use crate::th01::rank::*;
use crate::th01::resident::rank;
use crate::th01::sprites::main_ptn::*;
use crate::th01::sprites::pellet::{PELLET_H, PELLET_W};

// Coordinates
// -----------

pub const STAGEOBJ_W: pixel_t = 32; // PTN_W
pub const STAGEOBJ_H: pixel_t = 32; // PTN_H

pub const STAGEOBJ_ORB_DISTANCE_X: pixel_t = ((STAGEOBJ_W * 3) / 8) + (ORB_VISUAL_W / 2);
pub const STAGEOBJ_ORB_DISTANCE_Y: pixel_t = ((STAGEOBJ_W * 3) / 8) + (ORB_VISUAL_H / 2);

// Cards
// -----

pub const CARD_ALIVE: u8 = 0; // Can be hit
pub const CARD_FLIPPING: u8 = 1;
pub const CARD_REMOVED: u8 = 2;

pub const CARD_FRAMES_PER_CEL: i16 = 6;

pub const CARD_CEL_NOT_FLIPPING: i16 = 0;
pub const CARD_CEL_FRONT_HALF: i16 = 1;
pub const CARD_CEL_EDGE: i16 = 2;
pub const CARD_CEL_BACK_HALF: i16 = 3;
pub const CARD_CEL_FLIPPED: i16 = 4;
pub const CARD_CELS: i16 = 5;

pub const fn card_first_frame_of(cel: i16) -> i16 {
    cel * CARD_FRAMES_PER_CEL
}

pub const CARD_HP_MAX: usize = 5; // STAGE?.DAT only supports up to 4, though!

#[rustfmt::skip]
pub const CARD_ANIM: [[i16; CARD_CELS as usize]; CARD_HP_MAX] = [
    [PTN_CARD_0HP, PTN_CARD_0HP_HALF, PTN_CARD_0HP_EDGE, PTN_CARD_REMOVED_HALF, PTN_CARD_REMOVED],
    [PTN_CARD_1HP, PTN_CARD_1HP_HALF, PTN_CARD_1HP_EDGE, PTN_CARD_0HP_HALF, PTN_CARD_0HP],
    [PTN_CARD_2HP, PTN_CARD_2HP_HALF, PTN_CARD_2HP_EDGE, PTN_CARD_1HP_HALF, PTN_CARD_1HP],
    [PTN_CARD_3HP, PTN_CARD_3HP_HALF, PTN_CARD_3HP_EDGE, PTN_CARD_2HP_HALF, PTN_CARD_2HP],
    [PTN_CARD_3HP, PTN_CARD_3HP_HALF, PTN_CARD_3HP_EDGE, PTN_CARD_3HP_HALF, PTN_CARD_3HP],
];

pub struct CCards {
    pub left: Vec<screen_x_t>,
    pub top: Vec<vram_y_t>,
    pub flag: Vec<u8>,
    pub count: i16,

    /// Current frame within the CARD_FLIPPING animation.
    pub flip_frame: Vec<i16>,

    /// Stored minus 1: A value of 0 indicates that the card needs to be
    /// flipped one more time to remove it.
    pub hp: Vec<u8>,

    /// The original's [cards_score], only valid during the flip animation.
    pub score: Vec<u32>,
}

pub static mut cards: CCards = CCards::new();

impl CCards {
    pub const fn new() -> CCards {
        CCards {
            left: Vec::new(),
            top: Vec::new(),
            flag: Vec::new(),
            count: 0,
            flip_frame: Vec::new(),
            hp: Vec::new(),
            score: Vec::new(),
        }
    }

    fn new_counted(&mut self) {
        let n = self.count as usize;
        self.left = vec![0; n];
        self.top = vec![0; n];
        self.flag = vec![CARD_ALIVE; n];
        self.flip_frame = vec![0; n];
        self.hp = vec![0; n];
        self.score = vec![0; n];
    }

    pub fn free(&mut self) {
        *self = CCards::new();
    }
}

// "Obstacles"
// -----------

pub struct CObstacles {
    pub left: Vec<screen_x_t>,
    pub top: Vec<vram_y_t>,
    pub type_: Vec<obstacle_type_t>,
    /// `since_collision` or `fire_cycle`, depending on the type
    pub frame: Vec<i16>,
    pub count: i16,
}

pub static mut obstacles: CObstacles = CObstacles::new();

impl CObstacles {
    pub const fn new() -> CObstacles {
        CObstacles {
            left: Vec::new(),
            top: Vec::new(),
            type_: Vec::new(),
            frame: Vec::new(),
            count: 0,
        }
    }

    fn new_counted(&mut self) {
        let n = self.count as usize;
        self.left = vec![0; n];
        self.top = vec![0; n];
        self.type_ = vec![OT_NONE; n];
        self.frame = vec![0; n];
    }

    pub fn free(&mut self) {
        *self = CObstacles::new();
    }
}

// Stage data
// ----------

const CARDS_SIZE: usize = (STAGEOBJS_X / CARDS_PER_BYTE) * STAGEOBJS_Y;
const OBSTACLES_SIZE: usize = STAGEOBJS_X * STAGEOBJS_Y;

/// `sizeof(stagedat_stage_t)`: the card bytes, then the obstacle bytes.
pub const STAGEDAT_STAGE_SIZE: usize = CARDS_SIZE + OBSTACLES_SIZE;

pub static mut scene_stage: [[u8; STAGEDAT_STAGE_SIZE]; STAGES_PER_SCENE as usize] =
    [[0; STAGEDAT_STAGE_SIZE]; STAGES_PER_SCENE as usize];

pub static mut default_grp_fn: [u8; 7] = *b"ST0.GRP";
pub static mut default_bgm_fn: [u8; 7] = *b"ST0.MDT";

/// Loads the contents of STAGE[id].DAT. [id] must be ≥0 and ≤9.
pub fn scene_init_and_load(id: u8) {
    arc_file_load(&format!("stage{}.dat", id));
    let mut header = [0u8; STAGEDAT_HEADER_SIZE];
    arc_file_get(&mut header);
    unsafe {
        default_grp_fn[2] = b'0' + id;
        default_bgm_fn[2] = b'0' + id;
        for stage in scene_stage.iter_mut() {
            arc_file_get(stage);
        }
    }
    arc_file_free();
}

// Backgrounds
// -----------

/// Contains the card backgrounds first, followed by the obstacle backgrounds.
/// The original corrupts its heap beyond 102 objects; a `Vec` doesn't.
static mut stageobj_bgs: Vec<ptn_t> = Vec::new();

fn stageobj_bgs_new(image_count: i16) {
    if image_count <= 0 {
        return;
    }
    unsafe { stageobj_bgs = vec![ptn_t::default(); image_count as usize] };
}

pub fn stageobj_bgs_free() {
    unsafe { stageobj_bgs = Vec::new() };
}

const PTN_STAGEOBJ_NONE: i16 = 9999;

/// Blits both the stage object background with the given [bg_slot], and the
/// given [ptn_id] on top, to (⌊left/8⌋*8, top) in a single blitting operation.
pub fn stageobj_put_bg_and_obj_8(left: screen_x_t, top: vram_y_t, ptn_id: i16, bg_slot: i16) {
    let mut vo: vram_offset_t = vram_offset_muldiv(left, top);
    let bg = unsafe { &stageobj_bgs[bg_slot as usize] };

    for y in 0..(PTN_H as usize) {
        if ptn_id != PTN_STAGEOBJ_NONE {
            let fg = ptn_with_id(ptn_id);
            let mask = fg.alpha[y];
            vram_put(PL_B, vo, (fg.planes.B[y] & mask) | (!mask & bg.planes.B[y]));
            vram_put(PL_R, vo, (fg.planes.R[y] & mask) | (!mask & bg.planes.R[y]));
            vram_put(PL_G, vo, (fg.planes.G[y] & mask) | (!mask & bg.planes.G[y]));
            vram_put(PL_E, vo, (fg.planes.E[y] & mask) | (!mask & bg.planes.E[y]));
        } else {
            vram_put(PL_B, vo, bg.planes.B[y]);
            vram_put(PL_R, vo, bg.planes.R[y]);
            vram_put(PL_G, vo, bg.planes.G[y]);
            vram_put(PL_E, vo, bg.planes.E[y]);
        }
        vo = vo.wrapping_add(ROW_SIZE as i16);
    }
}

fn stageobj_bgs_put_8(left: screen_x_t, top: vram_y_t, slot: i16) {
    stageobj_put_bg_and_obj_8(left, top, PTN_STAGEOBJ_NONE, slot);
}

/// Blits the backgrounds for all cards and obstacles at their respective
/// positions, effectively removing those sprites from VRAM.
pub fn stageobj_bgs_put_all() {
    unsafe {
        for i in 0..cards.count {
            stageobj_bgs_put_8(cards.left[i as usize], cards.top[i as usize], i);
        }
        for i in 0..obstacles.count {
            let (left, top) = (obstacles.left[i as usize], obstacles.top[i as usize]);
            stageobj_bgs_put_8(left, top, i + cards.count);
        }
    }
}

/// Overwrites the stage object background in the given [slot] with the VRAM
/// pixels at (⌊left/8⌋*8, top) on page 1.
fn stageobj_bgs_snap_from_1_8(left: screen_x_t, top: vram_y_t, slot: i16) {
    let mut vo: vram_offset_t = vram_offset_muldiv(left, top);
    let bg = unsafe { &mut stageobj_bgs[slot as usize] };

    graph_accesspage_func(1);
    for y in 0..(PTN_H as usize) {
        bg.planes.B[y] = vram_chunk::<dots32_t>(PL_B, vo);
        bg.planes.R[y] = vram_chunk::<dots32_t>(PL_R, vo);
        bg.planes.G[y] = vram_chunk::<dots32_t>(PL_G, vo);
        bg.planes.E[y] = vram_chunk::<dots32_t>(PL_E, vo);
        vo = vo.wrapping_add(ROW_SIZE as i16);
    }
    graph_accesspage_func(0);
}

// Initialization
// --------------

fn is_actual_obstacle(type_: u8) -> bool {
    let type_ = type_ as obstacle_type_t;
    (type_ >= OT_BUMPER && type_ <= OT_TURRET_QUICK_5_SPREAD_WIDE_AIMED)
        || (type_ >= OT_PORTAL && type_ <= OT_BAR_RIGHT)
}

fn obstacle_left_from(offset: usize) -> screen_x_t {
    ((offset % STAGEOBJS_X) as i16 * STAGEOBJ_W) + PLAYFIELD_LEFT
}

fn obstacle_top_from(offset: usize) -> vram_y_t {
    ((offset / STAGEOBJS_X) as i16 * STAGEOBJ_H) + PLAYFIELD_TOP
}

/// Copies all stage objects from VRAM page 0 to VRAM page 1.
pub fn stageobjs_copy_0_to_1(stage_id: i16) {
    if stage_is_boss(stage_id) {
        return;
    }
    unsafe {
        for i in 0..obstacles.count as usize {
            if is_actual_obstacle(obstacles.type_[i] as u8) {
                ptn_copy_8_0_to_1(obstacles.left[i], obstacles.top[i]);
            }
        }
        for i in 0..cards.count as usize {
            ptn_copy_8_0_to_1(cards.left[i], cards.top[i]);
        }
    }
}

/// Initializes [cards] and [obstacles] for the given [stage_id], and renders
/// them to the current VRAM page. If [first_stage_in_scene] is false, a
/// flip-in animation is shown for every card.
pub fn stageobjs_init_and_render(stage_id: i16) {
    let stage_id = stage_id % STAGES_PER_SCENE;

    unsafe {
        obstacles.count = 0;
        cards.count = 0;

        if stage_is_boss(stage_id) {
            return;
        }
        let dat = scene_stage[stage_id as usize];
        let (card_bytes, obstacle_bytes) = dat.split_at(CARDS_SIZE);

        for byte in card_bytes {
            cards.count += (byte & 0x0F).count_ones() as i16;
        }
        for &type_ in obstacle_bytes {
            if is_actual_obstacle(type_) {
                obstacles.count += 1;
            }
        }

        stageobj_bgs_new(cards.count + obstacles.count);
        cards.new_counted();
        obstacles.new_counted();

        // ZUN bloat: An unused random card ID. The original divides by 0 here
        // without any cards.
        irand();

        let mut card_slot = 0usize;
        for (offset, byte) in card_bytes.iter().enumerate() {
            for card_bit in 0..CARDS_PER_BYTE {
                if byte & (1 << (CARDS_PER_BYTE - 1 - card_bit)) == 0 {
                    continue;
                }
                let tiles = (offset * CARDS_PER_BYTE) % STAGEOBJS_X + card_bit;
                let left = (tiles as i16 * STAGEOBJ_W) + PLAYFIELD_LEFT;
                let row = offset / (STAGEOBJS_X / CARDS_PER_BYTE);
                let top = (row as i16 * STAGEOBJ_H) + PLAYFIELD_TOP;

                stageobj_bgs_snap_from_1_8(left, top, card_slot as i16);
                cards.left[card_slot] = left;
                cards.top[card_slot] = top;
                // HP ≥1 is stored in the obstacle array
                card_slot += 1;
            }
        }

        let mut slot = 0usize;
        for (offset, &type_) in obstacle_bytes.iter().enumerate() {
            let left = obstacle_left_from(offset);
            let top = obstacle_top_from(offset);
            let type_i = type_ as obstacle_type_t;

            if is_actual_obstacle(type_) {
                let ptn_id = match type_i {
                    OT_BUMPER => PTN_BUMPER,
                    OT_PORTAL => PTN_PORTAL,
                    OT_BAR_TOP => PTN_BAR_TOP,
                    OT_BAR_BOTTOM => PTN_BAR_BOTTOM,
                    OT_BAR_LEFT => PTN_BAR_LEFT,
                    OT_BAR_RIGHT => PTN_BAR_RIGHT,
                    _ => PTN_TURRET,
                };
                obstacles.left[slot] = left;
                obstacles.top[slot] = top;
                stageobj_bgs_snap_from_1_8(left, top, slot as i16 + cards.count);
                ptn_put_8(left, top, ptn_id);
                obstacles.type_[slot] = type_i;
                slot += 1;
            } else if type_i >= OT_ACTUALLY_A_2FLIP_CARD && type_i <= OT_ACTUALLY_A_4FLIP_CARD {
                for i in 0..cards.count as usize {
                    if cards.left[i] == left && cards.top[i] == top {
                        cards.hp[i] = (type_i - OT_ACTUALLY_A_CARD) as u8 + 1;
                        break;
                    }
                }
            }
        }

        if first_stage_in_scene {
            for i in 0..cards.count as usize {
                ptn_put_8(cards.left[i], cards.top[i], CARD_ANIM[cards.hp[i] as usize][0]);
            }
            return;
        }
        cards_flip_in();
    }
}

/// ZUN bug: `frame_for` only has room for 50 cards, and is followed by
/// `total_frame` on the stack. Beyond 50 cards, this loops forever.
unsafe fn cards_flip_in() {
    const TOTAL_FRAME: usize = 50;
    let mut frame_for = [0i16; TOTAL_FRAME + 1];
    let count = cards.count;

    loop {
        let mut cards_animated = 0;
        for i in 0..(count as usize).min(TOTAL_FRAME + 1) {
            if frame_for[i] == -1 {
                cards_animated += 1;
            }
            if frame_for[i] < card_first_frame_of(CARD_CEL_EDGE) {
                continue;
            }
            if (frame_for[i] % CARD_FRAMES_PER_CEL) == 0 {
                let cel = (frame_for[i] / CARD_FRAMES_PER_CEL) as usize;
                let ptn_id = CARD_ANIM[cards.hp[i] as usize + 1][cel];
                ptn_put_8(cards.left[i], cards.top[i], ptn_id);
            }
            frame_for[i] += 1;
            if frame_for[i] > card_first_frame_of(CARD_CEL_FLIPPED) {
                frame_for[i] = -1;
            }
        }
        if cards_animated >= count {
            break;
        }
        let total_frame = frame_for[TOTAL_FRAME];
        if total_frame >= 0 && total_frame < count.min(TOTAL_FRAME as i16 + 1) {
            frame_for[total_frame as usize] = card_first_frame_of(CARD_CEL_EDGE);
        }
        frame_for[TOTAL_FRAME] = frame_for[TOTAL_FRAME].wrapping_add(1);
        frame_delay(1);
    }
}

// Obstacle logic
// --------------

// Actually 7, as [since_collision] is already set from 0 to 2 on the first
// frame of a collision.
const BLOCK_FRAMES: i16 = 8;

/// Processes collisions between the Orb and any bumpers, bumper bars, or
/// portals, and handles turret firing on difficulties above Easy. Any
/// resetting happens after the regular update and rendering code.
pub fn obstacles_update_and_render(reset: bool) {
    // Blocks collision with *any* vertical bumper bar after the first one
    static mut vertical_bars_blocked: bool = false;

    unsafe {
        if reset {
            vertical_bars_blocked = false;
        }

        for i in 0..obstacles.count as usize {
            let (left, top) = (obstacles.left[i], obstacles.top[i]);
            let delta_abs_x = (left - orb_cur_left).unsigned_abs();
            let delta_abs_y = (top - orb_cur_top).unsigned_abs();
            let delta_x = orb_cur_left - left;
            let delta_y = orb_cur_top - top;
            let near = delta_abs_x < STAGEOBJ_ORB_DISTANCE_X as u16
                && delta_abs_y < STAGEOBJ_ORB_DISTANCE_Y as u16;
            let since = obstacles.frame[i];

            match obstacles.type_[i] {
                OT_BUMPER => {
                    if near && since == 0 {
                        obstacles.frame[i] += 1;
                        // An immediate teleport to above or below the bumper,
                        // which makes infinite bumper loops possible
                        orb_cur_top = if delta_y <= 0 {
                            top - STAGEOBJ_ORB_DISTANCE_Y
                        } else {
                            top + STAGEOBJ_ORB_DISTANCE_Y
                        };
                        if orb_velocity_x == OVX_4_RIGHT && delta_x < 0 {
                            orb_velocity_x = OVX_4_LEFT;
                        } else if orb_velocity_x == OVX_4_LEFT && delta_x > 0 {
                            orb_velocity_x = OVX_4_RIGHT;
                        }
                        orb_force_new(1.5, OF_BOUNCE_FROM_SURFACE);
                    }
                    if obstacles.frame[i] != 0 {
                        obstacles.frame[i] += 1;
                        if obstacles.frame[i] >= BLOCK_FRAMES {
                            obstacles.frame[i] = 0;
                        }
                    }
                    if reset {
                        obstacles.frame[i] = 0;
                    }
                    continue;
                }

                OT_TURRET_SLOW_1_AIMED..=OT_TURRET_SLOW_5_SPREAD_WIDE_AIMED => {
                    turret_update(i, 200, reset);
                    continue;
                }
                OT_TURRET_QUICK_1_AIMED..=OT_TURRET_QUICK_5_SPREAD_WIDE_AIMED => {
                    turret_update(i, 100, reset);
                    continue;
                }

                OT_PORTAL => {
                    if near || since != 0 {
                        portal_enter_update_and_render_or_reset(i, false);
                    }
                    if reset {
                        obstacles.frame[i] = 0;
                        portal_enter_update_and_render_or_reset(i, true);
                    }
                    continue;
                }

                type_ @ (OT_BAR_TOP | OT_BAR_BOTTOM) => {
                    let hit = delta_abs_x < STAGEOBJ_W as u16
                        && if type_ == OT_BAR_BOTTOM {
                            delta_y <= STAGEOBJ_H && delta_y > 0
                        } else {
                            delta_y < 0 && delta_y >= -STAGEOBJ_H
                        };
                    if hit && since == 0 {
                        obstacles.frame[i] += 1;
                        orb_velocity_reflect_y();
                    }
                    if obstacles.frame[i] == 0 {
                        continue;
                    }
                }

                type_ @ (OT_BAR_LEFT | OT_BAR_RIGHT) => {
                    let distance = left - orb_cur_left;
                    let hit = delta_abs_y < STAGEOBJ_H as u16
                        && if type_ == OT_BAR_LEFT {
                            distance <= STAGEOBJ_W && distance >= 0
                        } else {
                            distance <= 0 && distance >= -STAGEOBJ_W
                        };
                    if hit && since == 0 && !vertical_bars_blocked {
                        obstacles.frame[i] += 1;
                        vertical_bars_blocked = true;
                        if orb_velocity_x == OVX_0 {
                            orb_velocity_reflect_y();
                        } else {
                            orb_velocity_reflect_x();
                        }
                    }
                    if obstacles.frame[i] == 0 {
                        continue;
                    }
                }

                _ => continue,
            }

            // Common to all bumper bars
            if obstacles.frame[i] != 0 {
                obstacles.frame[i] += 1;
                if obstacles.frame[i] >= BLOCK_FRAMES {
                    obstacles.frame[i] = 0;
                    vertical_bars_blocked = false;
                }
            }
            if reset {
                obstacles.frame[i] = 0;
            }
        }
    }
}

const TURRET_COOLDOWN_FRAMES: i16 = 7;

const TF_READY: i16 = 0;
const TF_WARMUP: i16 = 1;
const TF_FIRE: i16 = 2;
const TF_COOLDOWN: i16 = 3;
const TF_DONE: i16 = TF_COOLDOWN + TURRET_COOLDOWN_FRAMES;

unsafe fn turret_update(i: usize, firing_interval: i16, reset: bool) {
    if rank as rank_t != RANK_EASY {
        obstacles.frame[i] = obstacles.frame[i].wrapping_add(1);
    }
    if obstacles.frame[i] >= firing_interval {
        turret_fire_update_and_render_or_reset(i, false);
    }
    if reset {
        obstacles.frame[i] = 0;
        turret_fire_update_and_render_or_reset(i, true);
    }
}

unsafe fn turret_fire_update_and_render_or_reset(slot: usize, reset: bool) {
    static mut turret_flag: Vec<i16> = Vec::new();

    if reset {
        turret_flag = vec![TF_READY; obstacles.count as usize];
        return;
    }
    if turret_flag.len() <= slot {
        turret_flag.resize(slot + 1, TF_READY);
    }
    let (left, top) = (obstacles.left[slot], obstacles.top[slot]);

    match turret_flag[slot] {
        TF_READY => {
            graph_accesspage_func(1);
            ptn_put_8(left, top, PTN_TURRET_FIRING);
            graph_accesspage_func(0);
            ptn_put_8(left, top, PTN_TURRET_FIRING);
            turret_flag[slot] = TF_WARMUP;
        }
        TF_WARMUP => {
            if (obstacles.frame[slot] % 10) == 9 {
                turret_flag[slot] = TF_FIRE;
            }
        }
        TF_FIRE => {
            let group = match obstacles.type_[slot] {
                OT_TURRET_SLOW_1_AIMED | OT_TURRET_QUICK_1_AIMED => PG_1_AIMED,
                OT_TURRET_SLOW_1_RANDOM_NARROW_AIMED
                | OT_TURRET_QUICK_1_RANDOM_NARROW_AIMED => PG_1_RANDOM_NARROW_AIMED,
                OT_TURRET_SLOW_2_SPREAD_WIDE_AIMED | OT_TURRET_QUICK_2_SPREAD_WIDE_AIMED => {
                    PG_2_SPREAD_WIDE_AIMED
                }
                OT_TURRET_SLOW_3_SPREAD_WIDE_AIMED | OT_TURRET_QUICK_3_SPREAD_WIDE_AIMED => {
                    PG_3_SPREAD_WIDE_AIMED
                }
                OT_TURRET_SLOW_4_SPREAD_WIDE_AIMED | OT_TURRET_QUICK_4_SPREAD_WIDE_AIMED => {
                    PG_4_SPREAD_WIDE_AIMED
                }
                _ => PG_5_SPREAD_WIDE_AIMED,
            };
            Pellets.add_group(
                left + (STAGEOBJ_W / 2) - (PELLET_W / 2),
                top + (STAGEOBJ_H / 2) - (PELLET_H / 2),
                group,
                to_sp(3.5),
            );
            ptn_put_8(left, top, PTN_TURRET_FIRING);
            turret_flag[slot] = TF_COOLDOWN;
        }
        _ => {
            turret_flag[slot] += 1;
            if turret_flag[slot] >= TF_DONE {
                graph_accesspage_func(1);
                ptn_put_8(left, top, PTN_TURRET);
                graph_accesspage_func(0);
                ptn_put_8(left, top, PTN_TURRET);
                turret_flag[slot] = TF_READY;
                obstacles.frame[slot] = 0;
            }
        }
    }
}

/// Only called for the entered portal, not the destination one.
unsafe fn portal_enter_update_and_render_or_reset(slot: usize, reset: bool) {
    static mut slot_of_entered_portal: usize = 0;
    static mut dst_left: screen_x_t = 0;
    static mut dst_top: screen_y_t = 0;
    // Left `true` for a few more frames after the Orb has exited, to prevent
    // it from immediately re-entering the same portal.
    static mut portals_blocked: bool = false;

    if reset {
        slot_of_entered_portal = 0;
        portals_blocked = false;
        if orb_in_portal {
            // ZUN bug: Missing an unblitting call.
            ptn_put_8(dst_left, dst_top, PTN_PORTAL);
            orb_in_portal = false;
        }
        return;
    }
    if portals_blocked && slot_of_entered_portal != slot {
        return;
    }

    let (left, top) = (obstacles.left[slot], obstacles.top[slot]);
    if obstacles.frame[slot] != 0 {
        obstacles.frame[slot] += 1;
    }
    match obstacles.frame[slot] {
        0 => {
            orb_in_portal = true;
            obstacles.frame[slot] = 1;
            slot_of_entered_portal = slot;
            portals_blocked = true;
            ptn_sloppy_unput_16(orb_prev_left, orb_prev_top);
            ptn_put_8(left, top, PTN_PORTAL_ANIM);
        }
        10 => {
            ptn_sloppy_unput_16(left, top);
            ptn_put_8(left, top, PTN_PORTAL_ANIM + 1);
        }
        20 => {
            ptn_sloppy_unput_16(left, top);
            ptn_put_8(left, top, PTN_PORTAL);

            // Loops over all obstacles, rolls a die, and gives up if that
            // didn't succeed for any other portal after 16 loops.
            let mut dst_slot = 0usize;
            let mut completed_loops = 0;
            loop {
                if obstacles.type_[dst_slot] == OT_PORTAL
                    && (irand() % 4) == 0
                    && dst_slot != slot
                {
                    break;
                }
                dst_slot += 1;
                if completed_loops > 15 {
                    dst_slot = slot;
                    break;
                } else if dst_slot >= obstacles.count as usize {
                    dst_slot = 0;
                    completed_loops += 1;
                }
            }
            dst_left = obstacles.left[dst_slot];
            dst_top = obstacles.top[dst_slot];
            ptn_sloppy_unput_16(dst_left, dst_top);
            ptn_put_8(dst_left, dst_top, PTN_PORTAL_ANIM + 1);
        }
        30 => {
            ptn_sloppy_unput_16(dst_left, dst_top);
            ptn_put_8(dst_left, dst_top, PTN_PORTAL_ANIM);
        }
        40 => {
            ptn_sloppy_unput_16(dst_left, dst_top);
            ptn_put_8(dst_left, dst_top, PTN_PORTAL);

            orb_velocity_x = match irand() % 5 {
                0 => OVX_0,
                1 => OVX_4_LEFT,
                2 => OVX_4_RIGHT,
                3 => OVX_8_LEFT,
                _ => OVX_8_RIGHT,
            };
            orb_force_new(((irand() % 19) - 9) as f64, OF_IMMEDIATE);
            orb_cur_left = dst_left;
            orb_cur_top = dst_top;
            orb_in_portal = false;
        }
        60 => {
            obstacles.frame[slot] = 0;
            portals_blocked = false;
        }
        _ => {}
    }
}
