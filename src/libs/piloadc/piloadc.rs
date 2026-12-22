//! Port of libs/piloadc/piloadc.asm (PiLoad by Kazuhiko Isobe-style .PI
//! loading, as used by master.lib's `graph_pi_load*` and by TH01's .GRP
//! files). Only the large-model entry point `PiLoadL()` is ported.
//!
//! The original is a self-modifying 16-bit assembly routine that decodes the
//! image through a ring buffer of 4 lines, flushing it to VRAM as it goes.
//! The decoder here keeps the same bitstream logic (position codes, the
//! move-to-front color model, Elias-gamma run lengths), but decodes into one
//! flat buffer first and blits to VRAM afterwards. The ring buffer is not
//! observable in the result, as references only reach back 2 lines.
//!
//! Differences:
//!  * The buffer arguments of `PiLoad()` are gone; the buffer size check is
//!    skipped.
//!  * Only `x` positions that are a multiple of 8 are supported, and an image
//!    that is taller than the rest of VRAM is cut off instead of spilling
//!    into VRAM page 1.
//!
//! TODO(port): options 4 (print comment), 8 (graphics mode change) and 16
//! (monochrome palette); `PiBlit`, `PiLoadHeader`, `PiLoadPlanes` from
//! piloadm.asm.

use crate::host;
use crate::pc98::*;
use crate::platform::x86real::pc98::machine::{machine, outportb};

pub const PILOAD_ERR_OK: i16 = 0;
pub const PILOAD_ERR_BUFFER_TOO_SMALL: i16 = -8;
pub const PILOAD_ERR_NO_PI: i16 = -31;
pub const PILOAD_ERR_NOT_SUPPORTED: i16 = -32;

pub const fn PILOAD_OPT_COLORKEY(col: i16) -> i16 {
    (col << 8) | 0x40
}

/// MSB-first bit reader (`get1bit` / `bitsub` macros).
struct BitReader<'a> {
    data: &'a [u8],
    pos: usize,
    cur: u8,
    left: u8,
}

impl<'a> BitReader<'a> {
    fn new(data: &'a [u8]) -> Self {
        BitReader { data, pos: 0, cur: 0, left: 0 }
    }

    fn bit(&mut self) -> u8 {
        if self.left == 0 {
            self.cur = self.data.get(self.pos).copied().unwrap_or(0);
            self.pos += 1;
            self.left = 8;
        }
        self.left -= 1;
        let b = self.cur >> 7;
        self.cur <<= 1;
        b
    }
}

/// The move-to-front color model: 16 contexts (the previous pixel) with 16
/// entries each. Colors are stored as `color << 4`, like in the original.
struct ColorModel {
    tbl: [[u8; 16]; 16],
}

impl ColorModel {
    /// maketbl
    fn new() -> Self {
        let mut tbl = [[0u8; 16]; 16];
        for t in 0..16 {
            for i in 0..16 {
                tbl[t][i] = ((t as u8) << 4).wrapping_sub((i as u8) << 4);
            }
        }
        ColorModel { tbl }
    }

    /// The code for an index into a context table (see `color` / `color2`):
    ///   1 b       -> 0, 1
    ///   0 0 b     -> 2..3
    ///   0 1 0 bb  -> 4..7
    ///   0 1 1 bbb -> 8..15
    fn index(br: &mut BitReader) -> usize {
        if br.bit() == 1 {
            return br.bit() as usize;
        }
        if br.bit() == 0 {
            return 2 + br.bit() as usize;
        }
        if br.bit() == 0 {
            let hi = br.bit() as usize;
            let lo = br.bit() as usize;
            return 4 + (hi << 1) + lo;
        }
        let a = br.bit() as usize;
        let b = br.bit() as usize;
        let c = br.bit() as usize;
        8 + (a << 2) + (b << 1) + c
    }

    /// Decodes one pixel in the context of the previous one.
    fn pixel(&mut self, br: &mut BitReader, ctx: u8) -> u8 {
        let t = &mut self.tbl[(ctx >> 4) as usize];
        let idx = Self::index(br);
        let v = t[idx];
        t.copy_within(0..idx, 1);
        t[0] = v;
        v
    }

    /// `color` + `color2`: decodes two pixels.
    fn pair(&mut self, br: &mut BitReader, ctx: u8) -> (u8, u8) {
        let c1 = self.pixel(br, ctx);
        let c2 = self.pixel(br, c1);
        (c1, c2)
    }
}

/// Decodes the compressed stream into `w * h` pixels (values `color << 4`).
/// (Public for the tests.)
/// Returns the pixels and the number of stream bytes consumed.
pub fn pi_decode(data: &[u8], w: usize, h: usize) -> (Vec<u8>, usize) {
    let total = (h + 2) * w;
    let mut buf = vec![0u8; total + 16];
    let mut br = BitReader::new(data);
    let mut model = ColorModel::new();

    // The 2 virtual lines above the image are filled with one pixel pair.
    let (c1, c2) = model.pair(&mut br, 0);
    for i in 0..(2 * w) {
        buf[i] = if i % 2 == 0 { c1 } else { c2 };
    }
    let mut di = 2 * w;

    let line1: i32 = -(w as i32);
    let line11: i32 = line1 + 1;
    let line2: i32 = line1 * 2;
    // Previous position code; 0 after explicit colors and at the start.
    let mut bp: i32 = 0;

    // Whether the next thing to do is `nopres` (explicit colors).
    while di < total {
        // while1
        let mut nopres = false;
        let off: i32;
        let mut pos00 = false;
        if br.bit() == 1 {
            // pos2
            if br.bit() == 0 {
                off = line2;
            } else if br.bit() == 0 {
                off = line11;
            } else {
                off = line11 - 2;
            }
        } else if br.bit() == 1 {
            off = line1;
        } else {
            off = -4;
            // Does the previous pair consist of two equal pixels?
            pos00 = di >= 2 && buf[di - 2] == buf[di - 1];
        }

        let src_off: i32;
        if pos00 {
            nopres = off == bp;
            bp = off;
            src_off = -2;
        } else {
            nopres = off == bp;
            bp = off;
            src_off = off;
        }

        if nopres {
            // Explicit colors: pairs until the stop bit.
            let mut al = buf[di - 1];
            loop {
                let (a, b) = model.pair(&mut br, al);
                buf[di] = a;
                buf[di + 1] = b;
                di += 2;
                al = b;
                if di >= total {
                    break;
                }
                if br.bit() == 0 {
                    break;
                }
            }
            bp = 0;
            continue;
        }

        // bjmp: copy `count` pairs from `di + src_off`
        let count: usize = if br.bit() == 0 {
            1
        } else {
            // llop / bitcx: Elias-gamma coded length
            let mut ax: u32 = 1;
            let mut cx = 0;
            loop {
                cx += 1;
                if br.bit() == 0 {
                    break;
                }
                if cx > 24 {
                    break; // corrupt stream
                }
            }
            for _ in 0..cx {
                ax = (ax << 1) | br.bit() as u32;
            }
            ax as usize
        };
        let mut src = (di as i32 + src_off).max(0) as usize;
        let n = (count * 2).min(total - di);
        for _ in 0..n {
            buf[di] = buf[src];
            di += 1;
            src += 1;
        }
    }

    let consumed = br.pos.min(data.len());
    let pixels = buf[2 * w..2 * w + w * h].to_vec();
    (pixels, consumed)
}

/// Reads a big-endian u16.
fn be16(b: &[u8], at: usize) -> Option<u16> {
    Some(((*b.get(at)? as u16) << 8) | (*b.get(at + 1)? as u16))
}

/// Everything `PiLoadL()` parses before the pixel data.
pub struct PiHeader {
    pub width: usize,
    pub height: usize,
    /// 16 x (R, G, B), 8 bits per component as stored in the file. `None` if
    /// the file has no palette.
    pub palette: Option<[u8; 48]>,
    /// Transparent color from the extension block, if any.
    pub transparent: Option<u8>,
    /// Offset of the compressed data.
    pub data_offset: usize,
}

pub fn pi_parse_header(d: &[u8]) -> Result<PiHeader, i16> {
    if d.len() < 2 || &d[0..2] != b"ZN" {
        return Err(PILOAD_ERR_NO_PI);
    }
    let mut si = 2;
    // Comment, up to and including the first NUL byte
    while si < d.len() && d[si] != 0 {
        si += 1;
    }
    si += 1;
    let mode = *d.get(si).ok_or(PILOAD_ERR_NO_PI)?;
    si += 1;
    si += 2; // aspect ratio
    let bpp = *d.get(si).ok_or(PILOAD_ERR_NO_PI)?;
    si += 1;
    if bpp != 4 {
        return Err(PILOAD_ERR_NOT_SUPPORTED);
    }
    si += 4; // machine name
    let ext_size = be16(d, si).ok_or(PILOAD_ERR_NO_PI)? as usize;
    si += 2;
    let ext_end = si + ext_size;

    // Extension blocks
    let mut transparent = None;
    while si < ext_end {
        let code = *d.get(si).ok_or(PILOAD_ERR_NO_PI)?;
        si += 1;
        match code {
            1 => {
                si += 4; // default X and Y position
            }
            2 => {
                si += 3;
                transparent = Some(*d.get(si).ok_or(PILOAD_ERR_NO_PI)?);
                si += 1;
            }
            _ => break,
        }
    }
    si = ext_end;

    let width = be16(d, si).ok_or(PILOAD_ERR_NO_PI)? as usize;
    si += 2;
    let height = be16(d, si).ok_or(PILOAD_ERR_NO_PI)? as usize;
    si += 2;
    let mut palette = None;
    if mode & 0x80 == 0 {
        let mut p = [0u8; 48];
        let src = d.get(si..si + 48).ok_or(PILOAD_ERR_NO_PI)?;
        p.copy_from_slice(src);
        palette = Some(p);
        si += 48;
    }
    Ok(PiHeader { width, height, palette, transparent, data_offset: si })
}

/// palset: sets the hardware palette from the file's palette at `tone`.
fn palset(pal: &[u8; 48], tone: u8) {
    let tonetbl: Vec<u8> = (0..16u16).map(|i| ((i * tone as u16) / 100) as u8).collect();
    for i in 0..16 {
        let r = tonetbl[(pal[i * 3] >> 4) as usize & 15];
        let g = tonetbl[(pal[i * 3 + 1] >> 4) as usize & 15];
        let b = tonetbl[(pal[i * 3 + 2] >> 4) as usize & 15];
        outportb(0xA8, i as u8);
        outportb(0xAC, r);
        outportb(0xAA, g);
        outportb(0xAE, b);
    }
}

/// Writes the 8 pixels at `x` of `row` to the 4 bitplanes at `vo`, only
/// touching the dots in `edge_mask`, and skipping dots of the color key.
fn put_byte(vo: usize, row: &[u8], x: usize, count: usize, key: Option<u8>) {
    let (mut b, mut r, mut g, mut e) = (0u8, 0u8, 0u8, 0u8);
    let mut mask = 0u8;
    for k in 0..8 {
        let p = if k < count { row[x + k] >> 4 } else { 0 };
        b = (b << 1) | (p & 1);
        r = (r << 1) | ((p >> 1) & 1);
        g = (g << 1) | ((p >> 2) & 1);
        e = (e << 1) | ((p >> 3) & 1);
        let opaque = k < count && key.map_or(true, |t| t != p);
        mask = (mask << 1) | (opaque as u8);
    }
    let m = machine();
    let planes = [b, r, g, e];
    if mask == 0xFF {
        for (pl, v) in planes.iter().enumerate() {
            m.vram_plane_write8_raw(pl, vo, *v);
        }
    } else if mask != 0 {
        // GRCG RMW: only the opaque dots are replaced
        for (pl, v) in planes.iter().enumerate() {
            let cur = m.vram_plane_read8_raw(pl, vo);
            m.vram_plane_write8_raw(pl, vo, (cur & !mask) | (v & mask));
        }
    }
}

/// `PiLoadL()`. Decodes the .PI/.GRP image `name` into the accessed VRAM page
/// at (`x`, `y`). Returns 0 on success, a `PILOAD_ERR_*` code, or a DOS error
/// code (2 for a missing file).
///
/// `option`: 1 = set the palette (with `tone`), 0x40 = color key (the color
/// is in the high byte, see `PILOAD_OPT_COLORKEY()`).
pub fn PiLoadL(name: &str, x: i16, y: i16, tone: i16, option: i16) -> i16 {
    let Some(data) = host::file_read_all(name) else {
        host::log(&format!("PiLoadL: '{name}' not found (put the original game files into assets/)"));
        return 2; // DOS: file not found
    };
    let hdr = match pi_parse_header(&data) {
        Ok(h) => h,
        Err(e) => return e,
    };

    let mut key: Option<u8> = None;
    if option & 0x40 != 0 {
        key = Some(((option >> 8) & 0xFF) as u8 & 0x0F);
    } else if let Some(t) = hdr.transparent {
        // The file's own transparent color applies unless the caller set one.
        if (option >> 8) as u8 != 0xFF {
            key = Some(t & 0x0F);
        }
    }

    if option & 1 != 0 {
        if let Some(p) = hdr.palette.as_ref() {
            palset(p, tone as u8);
        }
    }

    let (w, h) = (hdr.width, hdr.height);
    let (pixels, _consumed) = pi_decode(&data[hdr.data_offset.min(data.len())..], w, h);

    // gtrans: blit to VRAM
    let x0 = (x.max(0) as usize) / 8;
    let y0 = y.max(0) as usize;
    for row in 0..h {
        let vy = y0 + row;
        if vy >= RES_Y as usize {
            break; // TODO(port): the original spills into VRAM page 1
        }
        let line = &pixels[row * w..(row + 1) * w];
        let mut xb = 0;
        let mut col = 0;
        while col < w {
            let count = (w - col).min(8);
            let vo = vy * ROW_SIZE + x0 + xb;
            if x0 + xb < ROW_SIZE {
                put_byte(vo, line, col, count, key);
            }
            col += 8;
            xb += 1;
        }
    }
    PILOAD_ERR_OK
}
