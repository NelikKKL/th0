//! Port of th01/formats/stagedat.hpp
//!
//! STAGE?.DAT format, describing the object layout of *all* stages in a scene.

// We *don't* define these in terms of the playfield width and height, for two
// reasons:
// 1) Having a file in /formats/ depend on a constant from /main/ breaks the
//    subsystem hierarchy.
// 2) It's definitely imaginable to mod playfield metrics independent of stage
//    object counts or vice versa. In such a case, we shouldn't break
//    compatibility with the original data files by default.
pub const STAGEOBJS_X: usize = 20;
pub const STAGEOBJS_Y: usize = 10;

pub const STAGEOBJS_COUNT: i16 = (STAGEOBJS_X * STAGEOBJS_Y) as i16;

pub const CARDS_PER_BYTE: usize = 4;

pub const STAGEDAT_MAGIC: &[u8; 5] = b"STAGE";

pub type obstacle_type_t = i8;

pub const OT_NONE: obstacle_type_t = 0;
pub const OT_BUMPER: obstacle_type_t = 1;

// On ≥Normal difficulty, these fire the given pellet group (see
// pellet_group_t) either every [TURRET_SLOW_INTERVAL] frames...
pub const OT_TURRET_SLOW_1_AIMED: obstacle_type_t = 2;
pub const OT_TURRET_SLOW_1_RANDOM_NARROW_AIMED: obstacle_type_t = 3;
pub const OT_TURRET_SLOW_2_SPREAD_WIDE_AIMED: obstacle_type_t = 4;
pub const OT_TURRET_SLOW_3_SPREAD_WIDE_AIMED: obstacle_type_t = 5;
pub const OT_TURRET_SLOW_4_SPREAD_WIDE_AIMED: obstacle_type_t = 6;
pub const OT_TURRET_SLOW_5_SPREAD_WIDE_AIMED: obstacle_type_t = 7;

// ...or every [TURRET_QUICK_INTERVAL] frames.
pub const OT_TURRET_QUICK_1_AIMED: obstacle_type_t = 8;
pub const OT_TURRET_QUICK_1_RANDOM_NARROW_AIMED: obstacle_type_t = 9;
pub const OT_TURRET_QUICK_2_SPREAD_WIDE_AIMED: obstacle_type_t = 10;
pub const OT_TURRET_QUICK_3_SPREAD_WIDE_AIMED: obstacle_type_t = 11;
pub const OT_TURRET_QUICK_4_SPREAD_WIDE_AIMED: obstacle_type_t = 12;
pub const OT_TURRET_QUICK_5_SPREAD_WIDE_AIMED: obstacle_type_t = 13;

// ZUN insisted on the card array being just a 1-bit indicator whether a tile
// is a card or not. Cards with ≥1 HP therefore abuse obstacle types to store
// their HP value. These apply to the card at the same (x, y) position as the
// obstacle this enum would have otherwise described. And yes, this means that
// it's impossible to overlap such a non-0 HP card with an obstacle.
pub const OT_ACTUALLY_A_CARD: obstacle_type_t = 14;
pub const OT_ACTUALLY_A_2FLIP_CARD: obstacle_type_t = OT_ACTUALLY_A_CARD;
pub const OT_ACTUALLY_A_3FLIP_CARD: obstacle_type_t = 15;
pub const OT_ACTUALLY_A_4FLIP_CARD: obstacle_type_t = 16;

pub const OT_PORTAL: obstacle_type_t = 17;
pub const OT_BAR_TOP: obstacle_type_t = 18;
pub const OT_BAR_BOTTOM: obstacle_type_t = 19;
pub const OT_BAR_LEFT: obstacle_type_t = 20;
pub const OT_BAR_RIGHT: obstacle_type_t = 21;

/// Header: magic[5], id, bgm_fn[8], grf_fn[8]. Nothing in here is actually
/// read, and none of the referenced file names are even part of the released
/// game. Beta content right here!
pub const STAGEDAT_HEADER_SIZE: usize = 5 + 1 + 8 + 8;

#[derive(Clone, Copy)]
pub struct stagedat_stage_t {
    /// Stores the cards of [CARDS_PER_BYTE] horizontal tiles in the lower
    /// [CARDS_PER_BYTE] bits. The other bits are unused.
    pub cards: [[u8; STAGEOBJS_X / CARDS_PER_BYTE]; STAGEOBJS_Y],
    pub obstacles: [[obstacle_type_t; STAGEOBJS_X]; STAGEOBJS_Y],
}

impl Default for stagedat_stage_t {
    fn default() -> Self {
        stagedat_stage_t {
            cards: [[0; STAGEOBJS_X / CARDS_PER_BYTE]; STAGEOBJS_Y],
            obstacles: [[0; STAGEOBJS_X]; STAGEOBJS_Y],
        }
    }
}

/// On-disk size of one `stagedat_stage_t`
pub const STAGEDAT_STAGE_SIZE: usize =
    STAGEOBJS_Y * (STAGEOBJS_X / CARDS_PER_BYTE) + STAGEOBJS_Y * STAGEOBJS_X;
