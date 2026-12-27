//! Port of th01/hiscore/scorelod.cpp, as compiled into REIIDEN.EXE (using the
//! master.lib file functions, see main_19.cpp).

use crate::libs::master_lib::file::*;
use crate::th01::formats::scoredat::*;
use crate::th01::hiscore::regist::scoredat_score;
use crate::th01::rank::{RANK_EASY, RANK_HARD, RANK_NORMAL};
use crate::th01::resident::rank;
use crate::th01::score::score_t;
use crate::th01::shiftjis::fns::*;
use crate::th01::shiftjis::scoredat::*;

// State
// -----

pub static mut scoredat_names: Vec<u8> = Vec::new();
pub static mut scoredat_routes: Vec<u8> = Vec::new();
pub static mut scoredat_stages: Vec<i16> = Vec::new();

/// ZUN bug: scoredat_recreate() encodes this in place, so recreating the file
/// a second time in the same process would write a doubly encoded name.
pub static mut scoredat_name_default: [u8; SCOREDAT_NAME_BYTES] = SCOREDAT_NAME_DEFAULT;
// -----

/// `scoredat_fn()`
pub fn scoredat_fn() -> &'static str {
    match unsafe { rank } as i16 {
        RANK_EASY => SCOREDAT_FN_EASY,
        RANK_NORMAL => SCOREDAT_FN_NORMAL,
        RANK_HARD => SCOREDAT_FN_HARD,
        // The original leaves the buffer uninitialized for invalid ranks.
        _ => SCOREDAT_FN_LUNATIC,
    }
}

pub fn scoredat_name_byte_encode(byte: u8) -> u8 {
    byte.wrapping_add(SCOREDAT_NAME_KEY)
}

pub fn scoredat_name_byte_decode(byte: u8) -> u8 {
    byte.wrapping_add(0u8.wrapping_sub(SCOREDAT_NAME_KEY))
}

pub fn scoredat_recreate() {
    let mut stage: i16 = SCOREDAT_PLACES as i16;
    let mut place_score: score_t = (SCOREDAT_PLACES * 100) as score_t;

    if !file_create(scoredat_fn()) {
        return;
    }
    file_write(SCOREDAT_MAGIC);

    let name = unsafe {
        for i in 0..SCOREDAT_NAME_BYTES {
            scoredat_name_default[i] = scoredat_name_byte_encode(scoredat_name_default[i]);
        }
        scoredat_name_default
    };
    for _ in 0..SCOREDAT_PLACES {
        file_write(&name);
    }
    for _ in 0..SCOREDAT_PLACES {
        file_write(&place_score.to_le_bytes());
        place_score -= 100;
    }
    for _ in 0..SCOREDAT_PLACES {
        file_write(&stage.to_le_bytes());
        stage -= 1;
    }
    for _ in 0..SCOREDAT_PLACES {
        file_write(&SCOREDAT_ROUTE_NONE);
    }
    file_close();
}

/// Loads the score file for the current [rank], recreating it if necessary.
/// Returns 0 on success, 1 on failure.
pub fn scoredat_load() -> i16 {
    let fn_ = scoredat_fn();
    if !file_exist(fn_) {
        scoredat_recreate();
    }

    if !file_ropen(fn_) {
        return 1;
    }
    let mut magic = [0u8; SCOREDAT_MAGIC.len()];
    file_read(&mut magic);
    // Who cares about the last three bytes anyway, right.
    if magic[..4] != SCOREDAT_MAGIC[..4] {
        file_close();
        return 1;
    }

    let mut names = vec![0u8; SCOREDAT_NAMES_SIZE];
    let mut score_bytes = [0u8; SCOREDAT_PLACES * 4];
    let mut stage_bytes = [0u8; SCOREDAT_PLACES * 2];
    let mut routes = vec![0u8; SCOREDAT_ROUTE_LEN * SCOREDAT_PLACES];

    file_read(&mut names);
    file_read(&mut score_bytes);
    file_read(&mut stage_bytes);
    file_read(&mut routes);
    file_close();

    for b in names.iter_mut() {
        *b = scoredat_name_byte_decode(*b);
    }
    unsafe {
        scoredat_names = names;
        scoredat_score = score_bytes
            .chunks_exact(4)
            .map(|c| score_t::from_le_bytes([c[0], c[1], c[2], c[3]]))
            .collect();
        scoredat_stages = stage_bytes
            .chunks_exact(2)
            .map(|c| i16::from_le_bytes([c[0], c[1]]))
            .collect();
        scoredat_routes = routes;
    }
    0
}
