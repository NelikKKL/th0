//! master.lib "super" sprites: BFNT loading and the 8-dot-aligned and wavy
//! blitters.
//!
//! Ported from: super_entry_bfnt.asm, bfnt_header_read.asm,
//! bfnt_header_analysis.asm, bfnt_palette_set.asm, bfnt_entry_pat.asm,
//! super_entry_pat.asm, super_entry_at.asm, super_free.asm, super_put_8.asm,
//! super_wave_put.asm.
//!
//! Pattern memory layout (as in the original): the 1-bit opacity *mask*
//! plane first, followed by the B, R, G and I planes, each `xsize * ysize`
//! bytes. Blitting goes through the GRCG in RMW mode: first the mask is
//! written with tile 0 (clearing the area under opaque pixels), then every
//! plane is written with tile 0xFF to its own plane.
//!
//! TODO(port): super_put, super_put_rect, super_roll_put, super_zoom, ... are
//! not ported yet.

use super::edges::EDGES;
use super::palette::Palettes;
use super::sin7::SinTable7;
use crate::host;
use crate::platform::x86real::pc98::machine::{machine, outportb};

pub const MAXPAT: usize = 512;

// master.lib error codes
pub const NoError: i16 = 0;
pub const FileNotFound: i16 = -2;
pub const InsufficientMemory: i16 = -8;
pub const InvalidData: i16 = -13;
pub const GeneralFailure: i16 = -31;

const BFNT_HEADER_SIZE: usize = 32;
const BFNT_ID: &[u8; 5] = b"BFNT\x1a";

pub struct SuperPattern {
    pub xsize: u8, // in bytes (8 dots)
    pub ysize: u8, // in rows
    /// mask | B | R | G | I
    pub data: Vec<u8>,
}

impl SuperPattern {
    fn plane_size(&self) -> usize {
        (self.xsize as usize) * (self.ysize as usize)
    }
}

/// Number of registered patterns (`super_patnum`).
pub static mut super_patnum: u16 = 0;
static mut SUPER_PATTERNS: Vec<Option<SuperPattern>> = Vec::new();

fn rd16(b: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes([*b.get(at)?, *b.get(at + 1)?]))
}

/// super_entry_at.asm + super_entry_pat.asm. `planes` holds the B, R, G and I
/// planes, `clear_color` is the transparent color (0..15).
/// Returns the pattern number.
pub fn super_entry_pat(xsize: u8, ysize: u8, planes: &[u8], clear_color: u16) -> i16 {
    let bs = (xsize as usize) * (ysize as usize);
    let (b, r, g, i) = (
        &planes[0..bs],
        &planes[bs..2 * bs],
        &planes[2 * bs..3 * bs],
        &planes[3 * bs..4 * bs],
    );
    let inv = |bit: u16| -> u8 { if (clear_color >> bit) & 1 != 0 { 0xFF } else { 0x00 } };

    // Opacity mask: a bit is set where the pixel differs from the clear color.
    let mut data = vec![0u8; bs * 5];
    for k in 0..bs {
        data[k] = (b[k] ^ inv(0)) | (r[k] ^ inv(1)) | (g[k] ^ inv(2)) | (i[k] ^ inv(3));
    }
    data[bs..2 * bs].copy_from_slice(b);
    data[2 * bs..3 * bs].copy_from_slice(r);
    data[3 * bs..4 * bs].copy_from_slice(g);
    data[4 * bs..5 * bs].copy_from_slice(i);
    if (clear_color & 0xFF) != 0 {
        // Erase the transparent pixels from the image planes.
        for p in 1..5 {
            for k in 0..bs {
                data[p * bs + k] &= data[k];
            }
        }
    }

    unsafe {
        let num = super_patnum as usize;
        if num >= MAXPAT {
            return GeneralFailure;
        }
        if SUPER_PATTERNS.len() <= num {
            SUPER_PATTERNS.resize_with(num + 1, || None);
        }
        SUPER_PATTERNS[num] = Some(SuperPattern { xsize, ysize, data });
        super_patnum += 1;
        num as i16
    }
}

/// bfnt_header_analysis.asm: walks the extended header chain and returns the
/// transparent color (0 if there is none).
fn bfnt_extend_header_analysis(buf: &[u8], hdr_size: u16) -> u16 {
    let mut si: usize = 0;
    let mut cx: u16 = buf.len() as u16;
    let mut dx: u16 = hdr_size;
    loop {
        let Some(&id) = buf.get(si) else { return 0 };
        si += 1;
        if id == 0x10 {
            // transparent color chunk: id, word, color
            return match buf.get(si + 2) {
                Some(c) => (*c as u16) & 0x000F,
                None => 0,
            };
        }
        si = si.wrapping_add(dx as usize).wrapping_sub(3);
        let Some(ax) = rd16(buf, si) else { return 0 };
        si += 2;
        if ax == 0 {
            return 0;
        }
        let (rest, borrow) = cx.overflowing_sub(dx);
        let above = !borrow && rest != 0;
        cx = rest;
        dx = ax;
        if !above {
            return 0;
        }
    }
}

/// The 4-bit-packed pixel data of one 8-dot column (4 bytes = 8 pixels)
/// to 4 planes, as in the B2V_LOOP of bfnt_entry_pat.asm.
fn bfnt_packed_to_planar(src: &[u8], xsize: usize, ysize: usize) -> Vec<u8> {
    let bs = xsize * ysize;
    let mut out = vec![0u8; bs * 4];
    for idx in 0..bs {
        let (mut ch, mut cl, mut ah, mut al) = (0u8, 0u8, 0u8, 0u8);
        for k in 0..4 {
            let byte = src[idx * 4 + k];
            for nib in [byte >> 4, byte & 0x0F] {
                ch = (ch << 1) | ((nib >> 3) & 1);
                cl = (cl << 1) | ((nib >> 2) & 1);
                ah = (ah << 1) | ((nib >> 1) & 1);
                al = (al << 1) | (nib & 1);
            }
        }
        out[idx] = al; // B
        out[bs + idx] = ah; // R
        out[2 * bs + idx] = cl; // G
        out[3 * bs + idx] = ch; // I
    }
    out
}

/// super_entry_bfnt.asm. Returns the number of patterns on success, a
/// (negative) master.lib error code otherwise.
pub fn super_entry_bfnt(fn_: &str) -> i16 {
    let Some(data) = host::file_read_all(fn_) else {
        host::log(&format!(
            "super_entry_bfnt: '{fn_}' not found (put the original game files into assets/)"
        ));
        return FileNotFound;
    };
    if data.len() < BFNT_HEADER_SIZE || &data[0..5] != BFNT_ID {
        return InvalidData;
    }
    let col = data[5];
    if col & 0x7F != 3 {
        return InvalidData;
    }
    let xdots = rd16(&data, 8).unwrap();
    let ydots = rd16(&data, 10).unwrap();
    let start = rd16(&data, 12).unwrap();
    let end = rd16(&data, 14).unwrap();
    let ext_size = rd16(&data, 28).unwrap();
    let hdr_size = rd16(&data, 30).unwrap();

    let mut pos = BFNT_HEADER_SIZE;
    let mut clear_color: u16 = 0;
    if ext_size != 0 {
        let Some(ext) = data.get(pos..pos + ext_size as usize) else {
            return InvalidData;
        };
        clear_color = bfnt_extend_header_analysis(ext, hdr_size);
        pos += ext_size as usize;
    }
    if col & 0x80 != 0 {
        // bfnt_palette_set.asm: the file stores B, R, G per entry.
        let Some(pal) = data.get(pos..pos + 48) else {
            return InvalidData;
        };
        unsafe {
            for i in 0..16 {
                Palettes[i] = [pal[i * 3 + 1], pal[i * 3 + 2], pal[i * 3]];
            }
        }
        pos += 48;
    }

    // bfnt_entry_pat.asm
    let xsize = (xdots >> 3) as usize;
    let ysize = (ydots & 0xFF) as usize;
    let read_byte = xsize * ysize * 4;
    let count = end.wrapping_sub(start).wrapping_add(1);
    for _ in 0..count {
        let Some(src) = data.get(pos..pos + read_byte) else {
            return InvalidData;
        };
        pos += read_byte;
        let planes = bfnt_packed_to_planar(src, xsize, ysize);
        let r = super_entry_pat(xsize as u8, ysize as u8, &planes, clear_color);
        if r < 0 {
            return r;
        }
    }
    count as i16
}

/// super_free.asm
pub fn super_free() {
    unsafe {
        SUPER_PATTERNS.clear();
        super_patnum = 0;
    }
}

fn pattern(num: i16) -> Option<&'static SuperPattern> {
    unsafe {
        if num < 0 {
            return None;
        }
        SUPER_PATTERNS.get(num as usize)?.as_ref()
    }
}

/// The five GRCG passes of super_put_8() / super_wave_put(): (GRCG mode,
/// tile value, data plane index in the pattern).
const PASSES: [(u8, u8, usize); 5] = [
    (0xC0, 0x00, 0), // mask: clear the area under opaque pixels
    (0xCE, 0xFF, 1), // B only
    (0xCD, 0xFF, 2), // R only
    (0xCB, 0xFF, 3), // G only
    (0xC7, 0xFF, 4), // I only
];

fn grcg_begin_pass(mode: u8, tile: u8) {
    outportb(0x7C, mode as u8);
    for _ in 0..4 {
        outportb(0x7E, tile);
    }
}

/// super_put_8.asm: draws pattern `num` at (x, y), x being a multiple of 8.
/// Does no clipping at all (like the original); writes outside of VRAM are
/// dropped.
pub fn super_put_8(x: i16, y: i16, num: i16) {
    let Some(pat) = pattern(num) else { return };
    let (w, h) = (pat.xsize as usize, pat.ysize as usize);
    let bp: u16 = (y as u16).wrapping_mul(80).wrapping_add((x as u16) >> 3);
    let ps = pat.plane_size();
    for (mode, tile, plane) in PASSES {
        grcg_begin_pass(mode, tile);
        let m = machine();
        for row in 0..h {
            for xb in 0..w {
                let off = bp.wrapping_add((row * 80 + xb) as u16) as usize;
                m.vram_write8(off, pat.data[plane * ps + row * w + xb]);
            }
        }
    }
    outportb(0x7C, 0);
}

fn ror16(v: u16, n: u8) -> u16 {
    v.rotate_right((n & 15) as u32)
}

/// super_wave_put.asm (the `GAME < 2` variant, as used by TH01): draws
/// pattern `num` with every row displaced horizontally by
/// `SinTable7[(row * 256 / len + ph) & 0xFF] * amp / 128` dots. A negative
/// `len` flips the sign of `amp` after every row.
pub fn super_wave_put(x: i16, y: i16, num: i16, len: i16, amp: i16, ph: i16) {
    let Some(pat) = pattern(num) else { return };
    let (xs, rows) = (pat.xsize as usize, pat.ysize as usize);
    if xs == 0 || rows == 0 {
        return;
    }
    let count: u8 = (pat.xsize).wrapping_add(1); // `inc ch`

    // Per-row table setup
    let mut wave_address = vec![0u16; rows];
    let mut wave_shift = vec![0u16; rows];
    let mut wave_mask = vec![0u16; rows];

    let mut di: u16 = (y as u16).wrapping_mul(80);
    let flipflop: u8 = ((len as u16) >> 8) as u8;
    let len_w: u16 = if len < 0 { (len as u16).wrapping_neg() } else { len as u16 };
    let mut amp8: i8 = amp as i8;
    for row in 0..rows {
        let si: u16 = (row as u16) * 2;
        let ax: u16 = si << 7;
        let q: u16 = ax.checked_div(len_w).unwrap_or(0);
        let idx = (q.wrapping_add(ph as u16) & 0xFF) as usize;
        let prod: i16 = (SinTable7[idx] as i16) * (amp8 as i16);
        let ax: i16 = (prod >> 7).wrapping_add(x);
        let t: u8 = (ax & 15) as u8;
        let dx: i16 = (ax & !15) >> 3;
        let addr: u16 = (dx as u16).wrapping_add(di);
        let mut al = t;
        if count & 1 == 0 {
            al ^= 8;
        }
        wave_address[row] = addr;
        wave_shift[row] = ((count as u16) << 8) | (al as u16);
        wave_mask[row] = EDGES[al as usize];
        if flipflop != 0 {
            amp8 = amp8.wrapping_neg();
        }
        di = di.wrapping_add(80);
    }

    // Blitting
    let ps = pat.plane_size();
    for (mode, tile, plane) in PASSES {
        grcg_begin_pass(mode, tile);
        let m = machine();
        let mut si = plane * ps;
        for row in 0..rows {
            let mut dx: u16 = 0;
            let mut di: usize = wave_address[row] as usize;
            let cl: u8 = wave_shift[row] as u8;
            let mut ch: u8 = (wave_shift[row] >> 8) as u8;
            let bx: u16 = wave_mask[row];
            let carry = ch & 1 != 0;
            ch >>= 1;

            let mut ax: u16;
            let mut first = true;
            // `skip_to_odd2`: for odd widths, the half word at the start is
            // rotated but not stored if the shift is below 8 dots.
            loop {
                let mut do_store = true;
                if first && !carry {
                    // lodsb; shl ax, 8
                    ax = (pat.data[si] as u16) << 8;
                    si += 1;
                    if cl & 8 != 0 {
                        ax = ror16(ax, cl);
                        do_store = false;
                    }
                } else {
                    // lodsw
                    ax = (pat.data[si] as u16) | ((pat.data[si + 1] as u16) << 8);
                    si += 2;
                }
                first = false;
                if do_store {
                    ax = ror16(ax, cl);
                    dx ^= ax;
                    ax &= bx;
                    ax ^= dx;
                    // stosw
                    m.vram_write8(di, ax as u8);
                    m.vram_write8(di + 1, (ax >> 8) as u8);
                    di += 2;
                }
                // odd2:
                dx ^= ax;
                ch = ch.wrapping_sub(1);
                if ch == 0 {
                    break;
                }
            }
            // mov es:[di], dx
            m.vram_write8(di, dx as u8);
            m.vram_write8(di + 1, (dx >> 8) as u8);
        }
    }
    outportb(0x7C, 0);
}
