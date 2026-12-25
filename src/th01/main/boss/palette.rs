//! Port of th01/main/boss/palette.cpp

use crate::pc98::*;
use crate::th01::hardware::graph::{z_Palettes, z_palette_set_all_show};

const BLACK: Palette4 = Palette4 {
    colors: [RGB4 { r: 0, g: 0, b: 0 }; COLOR_COUNT],
};

/// The intended palette for a boss, with no effects applied. Used as the
/// reference palette for undoing color flashing in
/// boss_hit_update_and_render().
pub static mut boss_palette: Palette4 = BLACK;

/// Palette to fade to after the white boss defeat flash.
pub static mut boss_post_defeat_palette: Palette4 = BLACK;

/// Overwrites `boss_palette` with `z_Palettes`.
pub fn boss_palette_snap() {
    unsafe { boss_palette = z_Palettes };
}

/// Sets both `z_Palettes` and the hardware palette to `boss_palette`.
pub fn boss_palette_show() {
    unsafe {
        let pal = boss_palette;
        z_palette_set_all_show(&pal);
    }
}
