//! Port of th01/main/hiscore.hpp + hiscore.cpp, plus
//! `scoredat_hiscore_get()` from main_19.cpp.

use crate::th01::hiscore::regist::{scoredat_free, scoredat_score};
use crate::th01::hiscore::scorelod::scoredat_load;
use crate::th01::resident::resident;
use crate::th01::score::score_t;

/// Returns the high score for the difficulty previously loaded by
/// scoredat_load().
pub fn scoredat_hiscore_get() -> score_t {
    // (The original reads garbage if loading failed.)
    unsafe { scoredat_score.first().copied().unwrap_or(0) }
}

/// Loads the high score for the current [rank] into the resident structure.
pub fn hiscore_load() {
    scoredat_load();
    unsafe { resident.hiscore = scoredat_hiscore_get() as u32 };
    scoredat_free();
}
