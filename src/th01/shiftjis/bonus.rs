//! Port of th01/shiftjis/bonus.hpp

use crate::pc98::*;

pub const STAGEBONUS_TITLE_PREFIX: &str = "ＳＴＡＧＥ　";

/// The fullwidth stage number is inserted right after the prefix.
pub const STAGEBONUS_TITLE: &str = "ＳＴＡＧＥ　　　　ＣＯＭＰＬＥＴＥ";

pub const STAGEBONUS_DIGIT_BUF: &str = "　　　　０　";

pub const STAGEBONUS_SUBTITLE: &str = "　　ＢＯＮＵＳ";
pub const STAGEBONUS_TIME: &str = "   　Ｔｉｍｅ　";
pub const STAGEBONUS_CARDCOMBO_MAX: &str = "Ｃｏｎｔｉｎｕｏｕｓ";
pub const STAGEBONUS_RESOURCES: &str = "Ｂｏｍｂ＆Ｐｌａｙｅｒ";
pub const STAGEBONUS_STAGE_NUMBER: &str = "　　ＳＴＡＧＥ";
pub const STAGEBONUS_TOTAL: &str = "ＢＯＮＵＳ　Ｐｏｉｎｔ";
pub const STAGEBONUS_HIT_KEY: &str = "Ｈｉｔ　Ｚ　Ｋｅｙ";

/// `STAGEBONUS_W`: the wider one of the title and a metric row
pub fn stagebonus_w() -> pixel_t {
    let title_w = shiftjis_w(STAGEBONUS_TITLE);
    // TRANSLATORS: STAGEBONUS_TOTAL has to be the longest label.
    let metric_row_w =
        shiftjis_w(STAGEBONUS_TOTAL) + GLYPH_FULL_W + shiftjis_w(STAGEBONUS_DIGIT_BUF);
    title_w.max(metric_row_w)
}
