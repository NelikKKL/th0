//! Port of th01/end/type.hpp: text typing in the ending. The functions are
//! implemented in fuuin_04.rs.

use crate::pc98::*;
use crate::shiftjis::sjis;
use crate::th01::fuuin_04::{graph_type_ank_n, graph_type_kanji_n};

pub const COL_TYPE: i16 = 15;

/// `graph_type_ank()`
pub fn graph_type_ank(left: screen_x_t, top: vram_y_t, str_: &str) {
    let bytes = sjis(str_);
    graph_type_ank_n(left, top, bytes.len(), &bytes);
}

/// `graph_type_kanji()`
pub fn graph_type_kanji(left: screen_x_t, top: vram_y_t, str_: &str) {
    let bytes = sjis(str_);
    graph_type_kanji_n(left, top, bytes.len() / 2, &bytes);
}
