//! Port of planar.h: planar 4bpp graphics types and VRAM access helpers.
//!
//! ZUN's code accesses VRAM through far pointers (`VRAM_PLANE_B[offset]`,
//! `VRAM_CHUNK(plane, offset, bits)`, ...). Here those are functions that go
//! through the emulated machine, so that GRCG and EGC semantics apply.

use crate::pc98::*;
use crate::platform::x86real::pc98::machine::machine;

pub type dots8_t = u8;
pub type dots16_t = u16;
pub type dots32_t = u32;
pub type sdots8_t = i8;
pub type sdots16_t = i16;
pub type sdots32_t = i32;

pub const PRESHIFT: i16 = BYTE_DOTS;

/// `vram_plane_t`
pub const PL_B: usize = 0;
pub const PL_R: usize = 1;
pub const PL_G: usize = 2;
pub const PL_E: usize = 3;

/// `Planar<T>`
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Planar<T> {
    pub B: T,
    pub R: T,
    pub G: T,
    pub E: T,
}

impl<T> std::ops::Index<usize> for Planar<T> {
    type Output = T;
    fn index(&self, plane: usize) -> &T {
        match plane {
            0 => &self.B,
            1 => &self.R,
            2 => &self.G,
            _ => &self.E,
        }
    }
}

impl<T> std::ops::IndexMut<usize> for Planar<T> {
    fn index_mut(&mut self, plane: usize) -> &mut T {
        match plane {
            0 => &mut self.B,
            1 => &mut self.R,
            2 => &mut self.G,
            _ => &mut self.E,
        }
    }
}

/// Byte offset of an 8-pixel-aligned X/Y position on a VRAM bitplane.
pub type vram_offset_t = i16;
pub type uvram_offset_t = u16;

pub const SEG_PLANE_B: u16 = 0xA800;
pub const SEG_PLANE_R: u16 = 0xB000;
pub const SEG_PLANE_G: u16 = 0xB800;
pub const SEG_PLANE_E: u16 = 0xE000;

/// `VRAM_OFFSET_SHIFT(x, y)`
pub fn vram_offset_shift(x: screen_x_t, y: vram_y_t) -> vram_offset_t {
    (x >> BYTE_BITS)
        .wrapping_add(y.wrapping_shl(6))
        .wrapping_add(y.wrapping_shl(4))
}

pub fn vram_offset_muldiv(x: screen_x_t, y: vram_y_t) -> vram_offset_t {
    y.wrapping_mul(ROW_SIZE as i16).wrapping_add(x / BYTE_DOTS)
}

pub fn vram_offset_divmul(x: i16, y: i16) -> vram_offset_t {
    (x / BYTE_DOTS).wrapping_add(y.wrapping_mul(ROW_SIZE as i16))
}

pub fn vram_offset_mulshift(x: screen_x_t, y: vram_y_t) -> vram_offset_t {
    y.wrapping_mul(ROW_SIZE as i16).wrapping_add(x >> BYTE_BITS)
}

/// `vram_offset_add_and_roll()`: adds `imm` to `vo` and rolls `vo` back to the
/// top of VRAM if it crossed the bottom (hardware scrolling).
pub fn vram_offset_add_and_roll(vo: &mut vram_offset_t, imm: i16) {
    *vo = vo.wrapping_add(imm);
    if *vo >= PLANE_SIZE as i16 {
        *vo = vo.wrapping_sub(PLANE_SIZE as i16);
    }
}

// Raw chunk access (`VRAM_CHUNK`). Offsets outside of the plane are ignored
// (they would hit unrelated memory, or raise a GPF, on the real machine).

#[inline]
fn off(o: vram_offset_t) -> Option<usize> {
    if o < 0 { None } else { Some(o as usize) }
}

pub fn vram_chunk_get8(plane: usize, o: vram_offset_t) -> dots8_t {
    match off(o) {
        Some(o) => machine().vram_plane_read8(plane, o),
        None => 0,
    }
}

pub fn vram_chunk_get16(plane: usize, o: vram_offset_t) -> dots16_t {
    match off(o) {
        Some(o) => machine().vram_plane_read16(plane, o),
        None => 0,
    }
}

pub fn vram_chunk_get32(plane: usize, o: vram_offset_t) -> dots32_t {
    (vram_chunk_get16(plane, o) as u32) | ((vram_chunk_get16(plane, o.wrapping_add(2)) as u32) << 16)
}

pub fn vram_chunk_put8(plane: usize, o: vram_offset_t, v: dots8_t) {
    if let Some(o) = off(o) {
        machine().vram_plane_write8(plane, o, v);
    }
}

pub fn vram_chunk_put16(plane: usize, o: vram_offset_t, v: dots16_t) {
    if let Some(o) = off(o) {
        machine().vram_plane_write16(plane, o, v);
    }
}

pub fn vram_chunk_put32(plane: usize, o: vram_offset_t, v: dots32_t) {
    vram_chunk_put16(plane, o, v as u16);
    vram_chunk_put16(plane, o.wrapping_add(2), (v >> 16) as u16);
}

/// `vram_or_emptyopt()`-style helpers
pub fn vram_or8(plane: usize, o: vram_offset_t, v: dots8_t) {
    let cur = vram_chunk_get8(plane, o);
    vram_chunk_put8(plane, o, cur | v);
}

pub fn vram_or16(plane: usize, o: vram_offset_t, v: dots16_t) {
    let cur = vram_chunk_get16(plane, o);
    vram_chunk_put16(plane, o, cur | v);
}

/// `VRAM_SNAP_PLANAR(dst, offset, 16)` and friends.
pub fn vram_snap_planar16(o: vram_offset_t) -> Planar<dots16_t> {
    Planar {
        B: vram_chunk_get16(PL_B, o),
        R: vram_chunk_get16(PL_R, o),
        G: vram_chunk_get16(PL_G, o),
        E: vram_chunk_get16(PL_E, o),
    }
}

pub fn vram_snap_planar32(o: vram_offset_t) -> Planar<dots32_t> {
    Planar {
        B: vram_chunk_get32(PL_B, o),
        R: vram_chunk_get32(PL_R, o),
        G: vram_chunk_get32(PL_G, o),
        E: vram_chunk_get32(PL_E, o),
    }
}

pub fn vram_put_planar16(o: vram_offset_t, src: &Planar<dots16_t>) {
    vram_chunk_put16(PL_B, o, src.B);
    vram_chunk_put16(PL_R, o, src.R);
    vram_chunk_put16(PL_G, o, src.G);
    vram_chunk_put16(PL_E, o, src.E);
}

pub fn vram_put_planar32(o: vram_offset_t, src: &Planar<dots32_t>) {
    vram_chunk_put32(PL_B, o, src.B);
    vram_chunk_put32(PL_R, o, src.R);
    vram_chunk_put32(PL_G, o, src.G);
    vram_chunk_put32(PL_E, o, src.E);
}

pub fn vram_or_planar16(o: vram_offset_t, src: &Planar<dots16_t>) {
    vram_or16(PL_B, o, src.B);
    vram_or16(PL_R, o, src.R);
    vram_or16(PL_G, o, src.G);
    vram_or16(PL_E, o, src.E);
}

// GRCG chunks (`grcg_put`, `grcg_chunk`): B plane segment, GRCG-aware.
pub fn grcg_put8(o: vram_offset_t, v: dots8_t) {
    vram_chunk_put8(PL_B, o, v);
}
pub fn grcg_put16(o: vram_offset_t, v: dots16_t) {
    vram_chunk_put16(PL_B, o, v);
}
pub fn grcg_chunk16(o: vram_offset_t) -> dots16_t {
    vram_chunk_get16(PL_B, o)
}

// EGC chunks (`egc_chunk`)
pub type egc_temp_t = dots16_t;

pub fn egc_chunk_get(o: vram_offset_t) -> egc_temp_t {
    match off(o) {
        Some(o) => machine().egc_read16(o),
        None => 0,
    }
}

pub fn egc_chunk_put(o: vram_offset_t, v: egc_temp_t) {
    if let Some(o) = off(o) {
        machine().egc_write16(o, v);
    }
}

pub const EGC_REGISTER_DOTS: i16 = 16;
pub const EGC_REGISTER_BITS: i16 = 4;
pub const EGC_REGISTER_MASK: i16 = EGC_REGISTER_DOTS - 1;
pub const EGC_REGISTER_SIZE: i16 = EGC_REGISTER_DOTS / BYTE_DOTS;
