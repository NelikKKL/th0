//! Ports of grcg_setcolor.asm, grcg_pset.asm, grcg_hline.asm,
//! grcg_circlefill.asm and grcg_byteboxfill_x.asm.

use super::clip::*;
use crate::pc98::*;
use crate::platform::x86real::pc98::machine::{machine, outportb};

/// grcg_setcolor.asm: GRCG_SETCOLOR. `mode` is one of GC_*, optionally OR'd
/// with a plane mask; bit 0..3 of `color` (B, R, G, I) become the tile.
pub fn grcg_setcolor(mode: i16, color: i16) {
    outportb(0x7C, mode as u8);
    for i in 0..4 {
        outportb(0x7E, if (color >> i) & 1 != 0 { 0xFF } else { 0x00 });
    }
}

/// grcg_setcolor.asm: GRCG_OFF.
pub fn grcg_off() {
    outportb(0x7C, 0);
}

/// grcg_pset.asm. The GRCG must be on.
pub fn grcg_pset(x: i16, y: i16) {
    unsafe {
        if x < ClipXL || x > ClipXR {
            return;
        }
        let dy = y.wrapping_sub(ClipYT);
        if dy < 0 || dy > ClipYH {
            return;
        }
        let off = (y as usize) * ROW_SIZE + ((x as usize) >> 3);
        machine().vram_write8(off, 0x80u8 >> (x & 7));
    }
}

/// Fills the pixels `x0..=x1` of row `y` through the GRCG.
fn grcg_fill_span(y: i16, x0: i16, x1: i16) {
    let m = machine();
    let row = (y as usize) * ROW_SIZE;
    let b0 = (x0 >> 3) as usize;
    let b1 = (x1 >> 3) as usize;
    let left = 0xFFu8 >> (x0 & 7);
    let right = 0xFFu8 << (7 - (x1 & 7));
    if b0 == b1 {
        m.vram_write8(row + b0, left & right);
    } else {
        m.vram_write8(row + b0, left);
        for b in (b0 + 1)..b1 {
            m.vram_write8(row + b, 0xFF);
        }
        m.vram_write8(row + b1, right);
    }
}

/// grcg_hline.asm. Pixel-exact; the original works on 16-bit words with edge
/// masks, which produces the same bits.
pub fn grcg_hline(xl: i16, xr: i16, y: i16) {
    unsafe {
        let dy = y.wrapping_sub(ClipYT);
        if (dy as u16) > (ClipYH as u16) {
            return; // outside of the clip rectangle vertically
        }
        let mut cx = xl.wrapping_sub(ClipXL);
        let mut bx = xr.wrapping_sub(ClipXL);
        if (cx & bx) < 0 {
            return; // both negative
        }
        if !(cx > bx) {
            core::mem::swap(&mut cx, &mut bx);
        }
        // cx = right, bx = left
        if bx < 0 {
            bx = 0;
        }
        if cx > ClipXW {
            cx = ClipXW;
        }
        cx = cx.wrapping_sub(bx); // bit length - 1
        if cx < 0 {
            return;
        }
        let x0 = bx + ClipXL;
        let x1 = x0 + cx;
        grcg_fill_span(y, x0, x1);
    }
}

/// grcg_circlefill.asm: midpoint circle algorithm with hlines.
pub fn grcg_circlefill(x: i16, y: i16, r: i16) {
    if r == 0 {
        grcg_pset(x, y);
        return;
    }
    let mut wx: i16 = r;
    let mut s: i16 = r;
    let mut wy: i16 = 0;
    loop {
        grcg_hline(x.wrapping_sub(wx), x.wrapping_add(wx), y.wrapping_sub(wy));
        grcg_hline(x.wrapping_sub(wx), x.wrapping_add(wx), y.wrapping_add(wy));
        s = s.wrapping_sub(wy.wrapping_shl(1) | 1);
        if s < 0 {
            grcg_hline(x.wrapping_sub(wy), x.wrapping_add(wy), y.wrapping_sub(wx));
            grcg_hline(x.wrapping_sub(wy), x.wrapping_add(wy), y.wrapping_add(wx));
            wx = wx.wrapping_sub(1);
            s = s.wrapping_add(wx.wrapping_shl(1));
        }
        wy = wy.wrapping_add(1);
        if !((wx as u16) >= (wy as u16)) {
            break;
        }
    }
}

/// grcg_byteboxfill_x.asm: fills whole VRAM bytes `x1..=x2` (0..80) in the
/// rows `y1..=y2`, clipped vertically only.
pub fn grcg_byteboxfill_x(x1: i16, y1: i16, x2: i16, y2: i16) {
    unsafe {
        let mut top = y1.wrapping_sub(ClipYT);
        if top <= 0 {
            top = 0;
        }
        let mut bottom = y2.wrapping_sub(ClipYT);
        if !(bottom < ClipYH) {
            bottom = ClipYH;
        }
        if bottom.wrapping_sub(top) < 0 {
            return;
        }
        if x2.wrapping_sub(x1) < 0 {
            return;
        }
        let m = machine();
        for dy in top..=bottom {
            let row = ((ClipYT + dy) as usize) * ROW_SIZE;
            for x in x1..=x2 {
                if x >= 0 && (x as usize) < ROW_SIZE {
                    m.vram_write8(row + x as usize, 0xFF);
                }
            }
        }
    }
}
