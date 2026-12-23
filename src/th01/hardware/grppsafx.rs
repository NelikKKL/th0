//! Port of th01/hardware/grppsafx.h

// Font weights
// ------------

/// As stored in font ROM
pub const WEIGHT_NORMAL: i16 = 0;
/// Naively adds one pixel of boldness, to the left
pub const WEIGHT_HEAVY: i16 = 1;
/// Adds one pixel of boldness to the left, but preserves holes inbetween
/// strokes.
pub const WEIGHT_BOLD: i16 = 2;
/// Adding another pixel of boldness, to the left, on top of WEIGHT_BOLD.
/// (Very thicc!)
pub const WEIGHT_BLACK: i16 = 3;
pub const WEIGHT_COUNT: i16 = 4;

pub const FX_WEIGHT_NORMAL: i16 = WEIGHT_NORMAL << 4;
pub const FX_WEIGHT_HEAVY: i16 = WEIGHT_HEAVY << 4;
pub const FX_WEIGHT_BOLD: i16 = WEIGHT_BOLD << 4;
pub const FX_WEIGHT_BLACK: i16 = WEIGHT_BLACK << 4;

// TH01-exclusive effects
// ----------------------

/// Puts a black background behind the text. Useful if the text is rendered
/// onto the back page and should then be 2× scaled onto the front page.
pub const FX_CLEAR_BG: i16 = 0x200;
pub const FX_UNDERLINE: i16 = 0x400;
pub const FX_REVERSE: i16 = 0x800;

/// Not used in any of the three games that support the feature.
pub const fn FX_SPACING(spacing: i16) -> i16 {
    (spacing & 7) << 6
}
