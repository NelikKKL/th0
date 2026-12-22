//! Port of th01/rank.h

pub type rank_t = i16;

pub const RANK_EASY: rank_t = 0;
pub const RANK_NORMAL: rank_t = 1;
pub const RANK_HARD: rank_t = 2;
pub const RANK_LUNATIC: rank_t = 3;

// Hi Asprey, there is no unused Extra rank in TH01.
pub const RANK_COUNT: rank_t = 4;

pub const RANKS_CAPS: [&str; 4] = ["EASY", "NORMAL", "HARD", "LUNATIC"];
pub const RANKS_CAPS_CENTERED: [&str; 4] = [" EASY ", "NORMAL", " HARD ", "LUNATIC"];
