//! Port of th01/core/resstuff.cpp and resstuff.hpp
//!
//! Random resident structure stuff

use crate::th01::resident::*;

/// Allocates the resident structure if it doesn't exist yet, and initializes
/// the given bunch of data with the respective values.
pub fn resident_create_and_stuff_set(
    rank_: i8,
    bgm_mode_: bgm_mode_t,
    rem_bombs_: i8,
    credit_lives_extra_: i8,
    rand_: i32,
) {
    unsafe {
        if !resident_exists && !resident_load() {
            resident = resident_t::new();
            resident_exists = true;
            resident.stage_id = 0;
            resident.continues_total = 0;
        }

        resident.rank = rank_;
        resident.bgm_mode = bgm_mode_;
        resident.rem_bombs = rem_bombs_;
        resident.credit_lives_extra = credit_lives_extra_;
        resident.rand = rand_ as u32;
        resident.score = 0;
    }
    resident_save();
}

/// Retrieves another incomplete bunch of data from the resident structure.
/// Returns 0 on success, 1 on error.
pub fn resident_stuff_get(
    rank_: &mut i8,
    bgm_mode_: &mut bgm_mode_t,
    rem_bombs_: &mut i8,
    credit_lives_extra_: &mut i8,
    rand_: &mut u32,
    continues_total_: &mut i32,
    stage_id: &mut i16,
) -> i16 {
    unsafe {
        if resident_exists || resident_load() {
            *rank_ = resident.rank;
            *bgm_mode_ = resident.bgm_mode;
            *rem_bombs_ = resident.rem_bombs;
            *credit_lives_extra_ = resident.credit_lives_extra;
            *rand_ = resident.rand;
            *continues_total_ = resident.continues_total;
            *stage_id = resident.stage_id as i16;
            return 0;
        }
    }
    1
}
