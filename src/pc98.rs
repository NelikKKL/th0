//! Port of pc98.h: PC-98 hardware constants and coordinate types.
//!
//! Turbo C++'s `int` is 16 bits wide, so `int` -> `i16` and `long` -> `i32`
//! throughout the port. This keeps overflow/wrap behavior identical.

pub type pixel_t = i16;
pub type upixel_t = u16;
pub type screen_x_t = i16;
pub type screen_y_t = i16;
pub type vram_x_t = i16;
pub type vram_y_t = i16;
pub type page_t = bool;
pub type pixel_delta_8_t = i8;
pub type pixel_length_8_t = u8;

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct point_t {
    pub x: pixel_t,
    pub y: pixel_t,
}

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct screen_point_t {
    pub x: screen_x_t,
    pub y: screen_y_t,
}

pub const GAIJI_W: i16 = 16;
pub const GLYPH_HALF_W: i16 = 8;
pub const GLYPH_FULL_W: i16 = 16;
pub const GLYPH_H: i16 = 16;
pub const GLYPH_HALF_H: i16 = 8;

pub const BYTE_DOTS: i16 = 8;
pub const BYTE_MASK: i16 = BYTE_DOTS - 1;
pub const BYTE_BITS: i16 = 3;
pub const RES_X: i16 = 640;
pub const RES_Y: i16 = 400;
pub const ROW_SIZE: usize = (RES_X / BYTE_DOTS) as usize;
pub const PLANE_SIZE: usize = ROW_SIZE * (RES_Y as usize);
pub const PLANE_COUNT: usize = 4;
pub const PAGE_COUNT: usize = 2;
pub const COLOR_COUNT: usize = 16;

pub const COMPONENT_R: usize = 0;
pub const COMPONENT_G: usize = 1;
pub const COMPONENT_B: usize = 2;
pub const COMPONENT_COUNT: usize = 3;

/// Text RAM size in cells (80x25).
pub const TRAM_W: usize = 80;
pub const TRAM_H: usize = 25;

// GRCG modes (pc98_gfx.hpp)
pub const GC_OFF: i16 = 0;
pub const GC_TDW: i16 = 0x80;
pub const GC_TCR: i16 = 0x80;
pub const GC_RMW: i16 = 0xC0;

// Colors
// ------
pub type vc_t = u8;
pub type svc_t = i8;
pub type vc2 = u16;
pub type svc2 = i16;
pub type vc_comp_t = u8;
pub type svc_comp_t = i8;
pub type vc_comp2 = u16;
pub type svc_comp2 = i16;

/// `RGB4` (RGB<svc_comp_t, 16>): 4 bits per component.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct RGB4 {
    pub r: svc_comp_t,
    pub g: svc_comp_t,
    pub b: svc_comp_t,
}

impl RGB4 {
    pub const RANGE: i16 = 16;
    pub fn min() -> svc_comp_t { 0 }
    pub fn max() -> svc_comp_t { 15 }
    /// `v[comp]`
    pub fn v(&self, comp: usize) -> svc_comp_t {
        match comp { 0 => self.r, 1 => self.g, _ => self.b }
    }
    pub fn set_v(&mut self, comp: usize, val: svc_comp_t) {
        match comp { 0 => self.r = val, 1 => self.g = val, _ => self.b = val }
    }
}

/// `Palette4`
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette4 {
    pub colors: [RGB4; COLOR_COUNT],
}

impl Palette4 {
    pub fn range() -> i16 { RGB4::RANGE }
}

impl std::ops::Index<usize> for Palette4 {
    type Output = RGB4;
    fn index(&self, col: usize) -> &RGB4 { &self.colors[col] }
}
impl std::ops::IndexMut<usize> for Palette4 {
    fn index_mut(&mut self, col: usize) -> &mut RGB4 { &mut self.colors[col] }
}

pub use crate::shiftjis::shiftjis_t;

// Text RAM
pub type tram_x_t = i16;
pub type tram_y_t = i16;
pub type sshiftjis_t = u8;

/// `shiftjis_w(literal)`: width of a Shift-JIS string in pixels, assuming
/// every byte takes up half a glyph. (`literal` is UTF-8 here.)
pub fn shiftjis_w(literal: &str) -> pixel_t {
    (crate::shiftjis::sjis(literal).len() as pixel_t) * GLYPH_HALF_W
}
