//! Ports of clip[data].asm and grc_setclip.asm.
//!
//! The original also keeps `ClipYT_seg` (VRAM segment of the clip's top row)
//! and `ClipYB_adr`; here rows are addressed directly as `y * ROW_SIZE`.

use crate::pc98::*;

pub static mut ClipXL: i16 = 0;
pub static mut ClipXW: i16 = 639;
pub static mut ClipXR: i16 = 639;
pub static mut ClipYT: i16 = 0;
pub static mut ClipYH: i16 = 399;
pub static mut ClipYB: i16 = 399;

const graph_VramWidth: i16 = 80;
const graph_VramLines: i16 = 400;

/// grc_setclip.asm. Returns 1 on success, 0 if the rectangle is invalid.
pub fn grc_setclip(xl: i16, yt: i16, xr: i16, yb: i16) -> i16 {
    unsafe {
        // X
        let (mut ax, mut bx) = (xl, xr);
        if (ax & bx) < 0 {
            return 0; // both negative
        }
        if !(ax < bx) {
            core::mem::swap(&mut ax, &mut bx);
        }
        if ax < 0 {
            ax = 0;
        }
        let cx = (graph_VramWidth << 3) - 1;
        if bx > cx {
            bx = cx;
        }
        bx = bx.wrapping_sub(ax);
        if bx < 0 {
            return 0;
        }
        ClipXL = ax;
        ClipXW = bx;
        ClipXR = ax + bx;

        // Y
        let (mut ax, mut bx) = (yt, yb);
        if (ax & bx) < 0 {
            return 0;
        }
        if !(ax < bx) {
            core::mem::swap(&mut ax, &mut bx);
        }
        if ax < 0 {
            ax = 0;
        }
        let cx = graph_VramLines - 1;
        if bx > cx {
            bx = cx;
        }
        bx = bx.wrapping_sub(ax);
        if bx < 0 {
            return 0;
        }
        ClipYT = ax;
        ClipYH = bx;
        ClipYB = ax + bx;
        1
    }
}
