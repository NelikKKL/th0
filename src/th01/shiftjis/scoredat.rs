//! Port of th01/shiftjis/scoredat.hpp
//!
//! The strings that end up in the score file are given as raw Shift-JIS
//! bytes, since they are file data rather than just text to be displayed.

/// "無"
pub const SCOREDAT_ROUTE_NONE: [u8; 2] = [0x96, 0xB3];
/// "完"
pub const SCOREDAT_ROUTE_CLEAR: [u8; 2] = [0x8A, 0xAE];
/// "社"
pub const SCOREDAT_ROUTE_SHRINE: [u8; 2] = [0x8E, 0xD0];
/// "魔"
pub const SCOREDAT_ROUTE_MAKAI: [u8; 2] = [0x96, 0x82];
/// "地"
pub const SCOREDAT_ROUTE_JIGOKU: [u8; 2] = [0x92, 0x6E];

/// "東方★靈異伝　　"
/// Will be name-encoded, and therefore modified in the .data section!
pub const SCOREDAT_NAME_DEFAULT: [u8; 16] = [
    0x93, 0x8C, 0x95, 0xFB, 0x81, 0x9A, 0xE8, 0xCB, 0x88, 0xD9, 0x93, 0x60, 0x81, 0x40, 0x81, 0x40,
];

// (Only printed by FUUIN.EXE.)
pub const SCOREDAT_ERROR_NOT_FOUND: &str = "ファイルがみつかんない";
pub const SCOREDAT_ERROR_INVALID: &str = "ファイルが違う！";
