//! Port of th01/formats/ptn_data.hpp: .PTN data structures and implementation
//! details.

use super::img_data::*;
use crate::pc98::*;
use crate::planar::*;
use crate::th01::sprites::main_ptn::*;

pub const PTN_W: i16 = 32;
pub const PTN_H: i16 = 32;

/// Color #15 (1111) is always the transparent one, meaning that transparent
/// dots are 1 in all 4 bitplanes. The alpha mask therefore simply is the
/// negation of ANDing all bitplanes together. Nifty!
pub fn ptn_alpha_from<T: Dots>(B: T, R: T, G: T, E: T) -> T {
    !(B & R & G & E)
}

/// `dot_rect_t(PTN_W, PTN_H)`: one row of dots per element.
pub type ptn_plane_t = [dots32_t; PTN_H as usize];

/// In-memory per-image structure. (On disk: `unused_zero` + `planes`.)
#[derive(Clone, Copy)]
pub struct ptn_t {
    pub unused_zero: i8,
    pub planes: Planar<ptn_plane_t>,
    /// Derived from color #15 at load time
    pub alpha: ptn_plane_t,
}

impl Default for ptn_t {
    fn default() -> Self {
        ptn_t {
            unused_zero: 0,
            planes: Planar {
                B: [0; PTN_H as usize],
                R: [0; PTN_H as usize],
                G: [0; PTN_H as usize],
                E: [0; PTN_H as usize],
            },
            alpha: [0; PTN_H as usize],
        }
    }
}

/// Size of one image in a .PTN file: `unused_zero` + 4 planes
pub const PTN_FILE_IMAGE_SIZE: usize = 1 + 4 * (PTN_H as usize) * 4;

/// MODDERS: Make `id` unsigned
pub fn ptn_with_id(id: i16) -> &'static mut ptn_t {
    unsafe { &mut ptn_images[(id / PTN_IMAGES_PER_SLOT) as usize][(id % PTN_IMAGES_PER_SLOT) as usize] }
}
