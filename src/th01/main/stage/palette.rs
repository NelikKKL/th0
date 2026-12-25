//! Port of th01/main/stage/palette.cpp

use crate::pc98::*;

/// The intended palette for a stage, with no effects applied. Used as the
/// reference palette for undoing the palette changes during the bomb animation
/// and the Pause menu.
pub static mut stage_palette: Palette4 = Palette4 {
    colors: [RGB4 { r: 0, g: 0, b: 0 }; COLOR_COUNT],
};

/// Sets `stage_palette` to `pal`.
pub fn stage_palette_set(pal: &Palette4) {
    unsafe { stage_palette = *pal };
}
