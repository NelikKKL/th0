//! Port of th01/formats/img_data.cpp: global state of the .GRP, .PTN and .GRZ
//! formats.
//!
//! The .GRZ variables (`rle_streams`, `planar_streams`,
//! `planar_stream_count`) live in grz.rs, the .GRC ones in grc.rs. The
//! `VRAM_PLANE_*` pointers are not needed, see hardware/vplanset.rs.

use super::ptn_data::ptn_t;
use crate::pc98::*;
use crate::th01::sprites::main_ptn::PTN_SLOT_COUNT;

// .GRP and .PTN
// -------------

pub static mut flag_palette_show: bool = true;

// .GRP
// ----

pub static mut grp_palette: Palette4 = Palette4 {
    colors: [RGB4 { r: 0, g: 0, b: 0 }; COLOR_COUNT],
};
pub static mut flag_grp_put: bool = true;

// .PTN
// ----

pub static mut ptn_images: [Vec<ptn_t>; PTN_SLOT_COUNT as usize] = [
    Vec::new(),
    Vec::new(),
    Vec::new(),
    Vec::new(),
    Vec::new(),
    Vec::new(),
    Vec::new(),
    Vec::new(),
];
pub static mut ptn_image_count: [i8; PTN_SLOT_COUNT as usize] = [0; PTN_SLOT_COUNT as usize];

// .GRP again
// ----------

pub static mut flag_grp_colorkey: bool = false;
