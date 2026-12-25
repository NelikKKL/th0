//! Port of th01/resident.hpp
//!
//! The "resident structure": data that REIIDEN.EXE, OP.EXE and FUUIN.EXE hand
//! to each other. In DOS, it's a memory block found via an ID string; here,
//! it is serialized into the host's resident data store (see
//! libs/master_lib/resdata.rs) and loaded by the next executable.

use crate::libs::master_lib::resdata::*;
use crate::th01::common::*;
use crate::th01::score::*;

pub type bgm_mode_t = i16;
pub const BGM_MODE_OFF: bgm_mode_t = 0;
pub const BGM_MODE_MDRV2: bgm_mode_t = 1;
pub const BGM_MODE_COUNT: bgm_mode_t = 2;

pub const BGM_MODES_CENTERED: [&str; 2] = ["  OFF ", "  FM  "];

pub type route_t = i16;
pub const ROUTE_MAKAI: route_t = 0;
pub const ROUTE_JIGOKU: route_t = 1;
pub const ROUTE_COUNT: route_t = 2;

pub type end_sequence_t = i16;
pub const ES_NONE: end_sequence_t = 0;
pub const ES_MAKAI: end_sequence_t = 1;
pub const ES_JIGOKU: end_sequence_t = 2;

pub type debug_mode_t = i16;
pub const DM_OFF: debug_mode_t = 0;
pub const DM_TEST: debug_mode_t = 1;
pub const DM_FULL: debug_mode_t = 3;

pub use crate::th01::main::bullet::pellet_s::pellet_speed_t;

pub const RES_ID: &str = "ReiidenConfig";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct resident_t {
    pub rank: i8,
    pub bgm_mode: bgm_mode_t,
    pub rem_bombs: i8,
    pub credit_lives_extra: i8, // Add 2 for the actual number of lives
    pub end_flag: end_sequence_t, /* ZUN symbol [Strings] */
    pub unused_1: i8,
    pub route: i8, // ACTUAL TYPE: route_t
    pub rem_lives: i8,
    pub snd_need_init: i8, // ACTUAL TYPE: bool
    pub unused_2: i8,
    pub debug_mode: i8, // ACTUAL TYPE: debug_mode_t
    pub pellet_speed: pellet_speed_t,
    pub rand: u32,
    pub score: score_t,

    // ZUN bloat: Never actually read from. Even FUUIN.EXE, who does care
    // about this value, manually derives it from [continues_per_scene].
    pub continues_total: i32,

    pub continues_per_scene: [u16; SCENE_COUNT as usize],

    // of the current scene, without the boss stage
    pub bonus_per_stage: [score_t; (STAGES_PER_SCENE - 1) as usize],

    pub stage_id: u16,
    pub hiscore: u32,
    pub score_highest: score_t, // among all continues
    pub point_value: u16,
}

/// Size of the serialized structure
const SERIALIZED_SIZE: usize = 8 + 2 + 2 + 2 + 2 + 4 + 4 + 4 + 8 + 16 + 2 + 4 + 4 + 2 + 1;

impl resident_t {
    pub const fn new() -> resident_t {
        resident_t {
            rank: 0,
            bgm_mode: 0,
            rem_bombs: 0,
            credit_lives_extra: 0,
            end_flag: 0,
            unused_1: 0,
            route: 0,
            rem_lives: 0,
            snd_need_init: 0,
            unused_2: 0,
            debug_mode: 0,
            pellet_speed: 0,
            rand: 0,
            score: 0,
            continues_total: 0,
            continues_per_scene: [0; SCENE_COUNT as usize],
            bonus_per_stage: [0; (STAGES_PER_SCENE - 1) as usize],
            stage_id: 0,
            hiscore: 0,
            score_highest: 0,
            point_value: 0,
        }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut b = Vec::with_capacity(SERIALIZED_SIZE);
        b.extend_from_slice(&[
            self.rank as u8,
            self.rem_bombs as u8,
            self.credit_lives_extra as u8,
            self.unused_1 as u8,
            self.route as u8,
            self.rem_lives as u8,
            self.snd_need_init as u8,
            self.unused_2 as u8,
            self.debug_mode as u8,
        ]);
        b.extend_from_slice(&self.bgm_mode.to_le_bytes());
        b.extend_from_slice(&self.end_flag.to_le_bytes());
        b.extend_from_slice(&self.pellet_speed.to_le_bytes());
        b.extend_from_slice(&self.rand.to_le_bytes());
        b.extend_from_slice(&self.score.to_le_bytes());
        b.extend_from_slice(&self.continues_total.to_le_bytes());
        for v in self.continues_per_scene {
            b.extend_from_slice(&v.to_le_bytes());
        }
        for v in self.bonus_per_stage {
            b.extend_from_slice(&v.to_le_bytes());
        }
        b.extend_from_slice(&self.stage_id.to_le_bytes());
        b.extend_from_slice(&self.hiscore.to_le_bytes());
        b.extend_from_slice(&self.score_highest.to_le_bytes());
        b.extend_from_slice(&self.point_value.to_le_bytes());
        b
    }

    pub fn from_bytes(b: &[u8]) -> Option<resident_t> {
        let mut r = Reader { b, pos: 0 };
        let mut s = resident_t::new();
        s.rank = r.u8()? as i8;
        s.rem_bombs = r.u8()? as i8;
        s.credit_lives_extra = r.u8()? as i8;
        s.unused_1 = r.u8()? as i8;
        s.route = r.u8()? as i8;
        s.rem_lives = r.u8()? as i8;
        s.snd_need_init = r.u8()? as i8;
        s.unused_2 = r.u8()? as i8;
        s.debug_mode = r.u8()? as i8;
        s.bgm_mode = r.u16()? as i16;
        s.end_flag = r.u16()? as i16;
        s.pellet_speed = r.u16()? as i16;
        s.rand = r.u32()?;
        s.score = r.u32()? as i32;
        s.continues_total = r.u32()? as i32;
        for v in s.continues_per_scene.iter_mut() {
            *v = r.u16()?;
        }
        for v in s.bonus_per_stage.iter_mut() {
            *v = r.u32()? as i32;
        }
        s.stage_id = r.u16()?;
        s.hiscore = r.u32()?;
        s.score_highest = r.u32()? as i32;
        s.point_value = r.u16()?;
        Some(s)
    }
}

struct Reader<'a> {
    b: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn u8(&mut self) -> Option<u8> {
        let v = *self.b.get(self.pos)?;
        self.pos += 1;
        Some(v)
    }
    fn u16(&mut self) -> Option<u16> {
        Some(u16::from_le_bytes([self.u8()?, self.u8()?]))
    }
    fn u32(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes([self.u8()?, self.u8()?, self.u8()?, self.u8()?]))
    }
}

/// `resident` (the far pointer in the original): the structure of this
/// process. `resident_exists` tells if it has been allocated or loaded.
pub static mut resident: resident_t = resident_t::new();
pub static mut resident_exists: bool = false;

/// Stores `resident` into the host's resident data, so that the next
/// executable finds it. Must be called before `exec()`.
pub fn resident_save() {
    unsafe {
        if resident_exists {
            resdata_store(RES_ID, &resident.to_bytes());
        }
    }
}

/// `ResData<resident_t>::exist(RES_ID)`: loads the resident structure from the
/// host, if there is one.
pub fn resident_load() -> bool {
    match resdata_exist(RES_ID).and_then(|b| resident_t::from_bytes(&b)) {
        Some(r) => unsafe {
            resident = r;
            resident_exists = true;
            true
        },
        None => false,
    }
}

/// Frees the resident structure if it exists.
pub fn resident_free() {
    if resdata_exist(RES_ID).is_some() {
        resdata_free(RES_ID);
    }
    unsafe { resident_exists = false };
}

// Redundant copies of resident structure fields to static data
// ------------------------------------------------------------

// ACTUAL TYPE: rank_t
pub static mut rank: i8 = 0;
pub static mut bgm_mode: bgm_mode_t = BGM_MODE_OFF;
pub static mut rem_bombs: i8 = 0;
pub static mut credit_lives_extra: i8 = 0;
pub static mut end_flag: end_sequence_t = ES_NONE; /* ZUN symbol [Strings] */
pub static mut route: i8 = 0; // ACTUAL TYPE: route_t
pub static mut rem_lives: i16 = 0; // ZUN bloat: The resident structure just uses int8_t.

// Current gameplay frame plus resident_t::rand, without any frame_delay().
// Displayed as "rand" in the debug output.
pub static mut frame_rand: u32 = 0;

pub static mut score: uscore_t = 0;
pub static mut continues_total: i32 = 0;

// ZUN bloat: The resident structure just uses uint16_t.
pub static mut continues_per_scene: [i32; SCENE_COUNT as usize] = [0; SCENE_COUNT as usize];

pub static mut score_highest: score_t = 0;

pub fn resident_continue_use() {
    unsafe {
        resident.continues_total += 1;
        continues_total += 1;
        resident.continues_per_scene[(resident.stage_id / STAGES_PER_SCENE as u16) as usize] += 1;
    }
}
