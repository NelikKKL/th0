//! Port of th01/shiftjis/regist.hpp. Kanji constants are Shift-JIS code points
//! with the lead byte in the upper 8 bits (the original's "swapped" order).

pub const REGIST_TITLE: &str = "東方靈異伝　強者の記録";
pub const REGIST_TITLE_WITH_SPACE: &str = "東方靈異伝　強者の記録　";
pub const REGIST_TITLE_RANKS: [&str; 4] = [
    "　イージー　",
    "　ノーマル　",
    "　ハード　　",
    "ルナティック",
];

pub const REGIST_HEADER_PLACE: &str = "　霊　位　";
pub const REGIST_HEADER_NAME: &str = "　　名　　前　　";
pub const REGIST_HEADER_SCORE: &str = "　　得　　点　　";
pub const REGIST_HEADER_STAGE_ROUTE: &str = "ステージ・ルート";
pub const REGIST_PLACES: [&str; 10] = [
    "　靈　神　",
    "太元帥明王",
    "　天　仙　",
    "　神　仙　",
    "　地　仙　",
    "　人　仙　",
    "　仙　女　",
    "陰　陽　師",
    "靈　媒　師",
    "修　業　者",
];
pub const REGIST_NAME_SPACES: &str = "　　　　　　　　";
pub const REGIST_NAME_BLANK: &str = "＿＿＿＿＿＿＿＿";
pub const REGIST_STAGE_ROUTE_DASH: &str = "－";
pub const REGIST_STAGE_MAKAI: &str = "魔界";
pub const REGIST_STAGE_JIGOKU: &str = "地獄";

pub const ALPHABET_A: &str = "ａ";
pub const ALPHABET_SPACE: &str = "SP";
pub const ALPHABET_LEFT: &str = "←";
pub const ALPHABET_RIGHT: &str = "→";
pub const ALPHABET_ENTER: &str = "終";

pub const KANJI_A: u16 = 0x8260; // 'Ａ'
pub const KANJI_a: u16 = 0x8281; // 'ａ'
pub const KANJI_b: u16 = 0x8282; // 'ｂ'
pub const KANJI_0: u16 = 0x824F; // '０'
pub const KANJI_SP: u16 = 0x8140; // '　'
pub const KANJI_UNDERSCORE: u16 = 0x8151; // '＿'

pub const ALPHABET_SYMS: [u16; 18] = [
    0x8149, 0x8148, 0x8194, 0x8195, // ！ ？ ＃ ＆
    0x8196, 0x8198, 0x8199, 0x819F, // ＊ § ☆ ◆
    0x8187, 0x8188, 0x8189, 0x818A, // ∞ ∴ ♂ ♀
    0x8163, 0x8167, 0x8168, 0x815E, // … “ ” ／
    0x8144, 0x8145, // ． ・
];
