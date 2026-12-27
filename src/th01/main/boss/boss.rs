//! Port of th01/main/boss/boss.hpp. The generic `boss_hp`, `boss_phase` and
//! `boss_phase_frame` variables are added with the bosses that share them.

use crate::pc98::*;

/// No-op function for callbacks.
pub fn boss_nop() {}

pub const BOSS_HIT_INVINCIBILITY_FRAMES: i16 = 40;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum boss_id_t {
    BID_NONE,
    BID_SINGYOKU,
    BID_YUUGENMAGAN,
    BID_MIMA,
    BID_KIKURI,
    BID_ELIS,
    BID_SARIEL,
    BID_KONNGARA,
}

pub const SINGYOKU_W: pixel_t = 96;
pub const SINGYOKU_H: pixel_t = 96;
