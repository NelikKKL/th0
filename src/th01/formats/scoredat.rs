//! Port of th01/formats/scoredat.hpp: the REYHI*.DAT high score files.
//! (The functions declared there are in hiscore/scorelod.rs and
//! hiscore/score_nm.rs.)
//!
//! On-disk structure:
//!   char magic[7];         // "HISCORE", not null-terminated
//!   u16 name[10][8];       // Shift-JIS, every byte encoded
//!   score_t score[10];
//!   i16 stage[10];
//!   u16 route[10];

pub const SCOREDAT_MAGIC: &[u8; 7] = b"HISCORE";
pub const SCOREDAT_PLACES: usize = 10;
pub const SCOREDAT_NAME_KANJI: usize = 8;

pub const SCOREDAT_NAME_BYTES: usize = SCOREDAT_NAME_KANJI * 2;
pub const SCOREDAT_NAMES_SIZE: usize = SCOREDAT_PLACES * SCOREDAT_NAME_BYTES;
pub const SCOREDAT_ROUTE_LEN: usize = 2;

pub const SCOREDAT_CLEARED: i16 = 40;
pub const SCOREDAT_CLEARED_MAKAI: i16 = SCOREDAT_CLEARED + 10;
pub const SCOREDAT_CLEARED_JIGOKU: i16 = SCOREDAT_CLEARED + 20;

pub const SCOREDAT_NAME_KEY: u8 = 0x9C;
