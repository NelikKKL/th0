//! Port of th01/shiftjis/entrance.hpp

use crate::shiftjis::mbcjmstojis;
use crate::th01::hardware::frmdelay::frame_delay;
use crate::th01::hardware::tram_x16::tram_x16_kanji_center_reverse;
use crate::th01::snd::mdrv2::mdrv2_se_play;

fn touhou_reiiden_animate_char(shiftjis: u16) {
    mdrv2_se_play(14);
    tram_x16_kanji_center_reverse(mbcjmstojis(shiftjis));
    frame_delay(8);
}

/// Flashes 東方★靈異伝 in giant letters.
pub fn touhou_reiiden_animate() {
    for shiftjis in [0x938C, 0x95FB, 0x819A, 0xE8CB, 0x88D9, 0x9360] {
        touhou_reiiden_animate_char(shiftjis);
    }
}
