//! Port of th01/common.h: common, essential constants for TH01.

pub const STAGES_PER_SCENE: i16 = 5;
pub const BOSS_STAGE: i16 = STAGES_PER_SCENE - 1;
pub const SCENE_COUNT: i16 = 4;

pub const STAGE_COUNT: i16 = 20;
pub const STAGE_DIGITS: i16 = 2;

pub const STAGES_OUTSIDE_ROUTE: i16 = 5;
pub const STAGES_ON_ROUTE: i16 = STAGE_COUNT - STAGES_OUTSIDE_ROUTE;

pub const LIVES_MAX: i16 = 6;
pub const BOMBS_MAX: i16 = 5;
