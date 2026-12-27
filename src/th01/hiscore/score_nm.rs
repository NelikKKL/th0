//! Port of th01/hiscore/score_nm.cpp

use crate::th01::formats::scoredat::SCOREDAT_NAME_BYTES;
use crate::th01::hiscore::scorelod::scoredat_names;

/// Sets [str_] to the null-terminated name at the given [place] for the
/// difficulty previously loaded by scoredat_load().
pub fn scoredat_name_get(place: usize, str_: &mut [u8; SCOREDAT_NAME_BYTES + 1]) {
    for i in 0..SCOREDAT_NAME_BYTES {
        str_[i] = unsafe { scoredat_names[(place * SCOREDAT_NAME_BYTES) + i] };
    }
    str_[SCOREDAT_NAME_BYTES] = 0;
}
