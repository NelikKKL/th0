//! Port of th01/formats/cfg.hpp: REIIDEN.CFG
//!
//! On disk: "REIIDEN", then one byte each for `rank`, `bgm_mode`,
//! `credit_bombs` and `credit_lives_extra`.

use crate::th01::rank::*;
use crate::th01::resident::*;

pub const CFG_FN: &str = "reiiden.cfg";
pub const CFG_ID: &[u8; 7] = b"REIIDEN";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct cfg_options_t {
    pub rank: i8,
    pub bgm_mode: i8, // ACTUAL TYPE: bgm_mode_t (a byte-sized enum)
    pub credit_bombs: i8,
    pub credit_lives_extra: i8, // Add 2 for the actual number of lives
}

pub const CFG_RANK_DEFAULT: rank_t = RANK_NORMAL;
pub const CFG_BGM_MODE_DEFAULT: bgm_mode_t = BGM_MODE_MDRV2;
pub const CFG_CREDIT_BOMBS_DEFAULT: i8 = 1;
pub const CFG_CREDIT_LIVES_EXTRA_DEFAULT: i8 = 2;

pub const CFG_CREDIT_LIVES_EXTRA_MAX: i8 = 5;

/// On-disk size of `cfg_t`
pub const CFG_SIZE: usize = 7 + 4;
