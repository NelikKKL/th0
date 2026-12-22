//! Port of th01/shiftjis/fns.hpp (file names). They are UTF-8 here; the
//! original Shift-JIS strings only differ for the archive name.
//!
//! TODO(port): the other shiftjis/*.hpp files (text) are ported on demand.

pub const BINARY_OP: &str = "op";
pub const BINARY_MAIN: &str = "reiiden";
pub const BINARY_MAIN_CAPS: &str = "REIIDEN";
pub const BINARY_END: &str = "fuuin";

pub const ARC_FN: &str = "東方靈異.伝";
pub const ARC_KEY: u8 = 0x76;

pub const MUSIC_FILES: [&str; 15] = [
    "reimu.mdt",
    "ZIPANGU.mdt",
    "st0.mdt",
    "st1.mdt",
    "st2.mdt",
    "st3.mdt",
    "st4.mdt",
    "st5.mdt",
    "positive.mdt",
    "legend.mdt",
    "kami.mdt",
    "tensi.mdt",
    "syugen.mdt",
    "alice.mdt",
    "iris.mdt",
];

pub const REGIST_BG_CLEARED: &str = "endm_a.grp";

pub const SCOREDAT_FN_EASY: &str = "REYHIES.DAT";
pub const SCOREDAT_FN_NORMAL: &str = "REYHINO.DAT";
pub const SCOREDAT_FN_HARD: &str = "REYHIHA.DAT";
pub const SCOREDAT_FN_LUNATIC: &str = "REYHILU.DAT";

pub const SE_FN: &str = "zigoku.mde";
pub const PTN_STG_CARDFLIP_FN: &str = "stg.ptn";
pub const PTN_STG_BOSS_FN: &str = "stg_b.ptn";
