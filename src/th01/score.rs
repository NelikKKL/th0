//! Port of th01/score.h

pub const SCORE_DIGITS: i16 = 7;

pub type score_t = i32; // ZUN bug: Should have maybe been unsigned…
pub type uscore_t = u32; // ZUN bug: …or consistent, at least.
