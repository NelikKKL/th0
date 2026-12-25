//! Emulated PC-98 hardware state. WEB-ONLY FILE: has no counterpart in ReC98.
//!
//! Models just enough of the machine for the game's code to run unchanged:
//!   * 2 VRAM pages x 4 planes (B, R, G, I), 640x400, 80 bytes per row
//!   * GRCG (TDW and RMW modes), configured through ports 0x7C / 0x7E
//!   * page flipping through ports 0xA4 (shown) / 0xA6 (accessed)
//!   * the 16-color analog palette through ports 0xA8 / 0xAA / 0xAC / 0xAE
//!   * text RAM (not rendered yet)
//! The visible screen is rendered at every vsync wait.

use crate::host;
use crate::pc98::*;

pub struct Machine {
    /// [page][plane][PLANE_SIZE], flattened.
    pub vram: Vec<u8>,
    pub access_page: usize,
    pub show_page: usize,
    pub graph_shown: bool,

    pub grcg_mode: u8,
    pub grcg_tile: [u8; PLANE_COUNT],
    grcg_tile_idx: usize,

    /// GDC hardware scrolling: the VRAM line shown at the top of the screen.
    pub scroll_top: usize,

    /// EGC state. Only the "copy" usage of the EGC is emulated: a 16-dot read
    /// latches all 4 planes, a 16-dot write stores the latch (masked).
    pub egc_enabled: bool,
    mode_change: bool,
    pub egc_regs: [u16; 8],
    pub egc_mask: u16,
    pub egc_latch: [u16; PLANE_COUNT],

    /// CG ROM access (ports 0xA1, 0xA3, 0xA5)
    pub cg_code_lo: u8,
    pub cg_code_hi: u8,
    pub cg_line: u8,

    pub pal_index: usize,
    /// 4-bit R, G, B per hardware palette entry.
    pub pal_hw: [[u8; 3]; COLOR_COUNT],

    /// Text RAM: 2 bytes per cell, as at 0xA0000 (JIS) and 0xA2000 (attribute)
    pub tram_jis: [u8; TRAM_W * TRAM_H * 2],
    pub tram_atrb: [u8; TRAM_W * TRAM_H * 2],
    pub text_shown: bool,
    pub console: super::console::Console,
    /// The BIOS data area (0000:0000 - 0000:05FF)
    pub bios_data: [u8; 0x600],

    /// RGBA, little-endian u32 per pixel (0xAABBGGRR), RES_X x RES_Y.
    pub fb: Vec<u32>,
    pub vsync_count: u32,
}

const PL_B_INDEX: usize = 0;

#[inline]
fn pidx(page: usize, plane: usize) -> usize {
    (page * PLANE_COUNT + plane) * PLANE_SIZE
}

impl Machine {
    pub fn new() -> Self {
        Machine {
            vram: vec![0u8; PAGE_COUNT * PLANE_COUNT * PLANE_SIZE],
            access_page: 0,
            show_page: 0,
            graph_shown: false,
            grcg_mode: 0,
            grcg_tile: [0; PLANE_COUNT],
            grcg_tile_idx: 0,
            scroll_top: 0,
            egc_enabled: false,
            mode_change: false,
            egc_regs: [0; 8],
            egc_mask: 0xFFFF,
            egc_latch: [0; PLANE_COUNT],
            cg_code_lo: 0,
            cg_code_hi: 0,
            cg_line: 0,
            pal_index: 0,
            pal_hw: [[0; 3]; COLOR_COUNT],
            tram_jis: Self::blank_tram_jis(),
            tram_atrb: [0xE1; TRAM_W * TRAM_H * 2],
            text_shown: false,
            console: super::console::Console::new(),
            bios_data: [0; 0x600],
            fb: vec![0xFF00_0000; (RES_X as usize) * (RES_Y as usize)],
            vsync_count: 0,
        }
    }

    /// Port output (`outportb` / `_outportb_`).
    pub fn outportb(&mut self, port: u16, val: u8) {
        match port {
            0x7C => {
                self.grcg_mode = val;
                self.grcg_tile_idx = 0;
            }
            0x7E => {
                self.grcg_tile[self.grcg_tile_idx & 3] = val;
                self.grcg_tile_idx += 1;
            }
            0x6A => match val {
                0x07 => self.mode_change = true,
                0x06 => self.mode_change = false,
                0x05 if self.mode_change => self.egc_enabled = true,
                0x04 if self.mode_change => self.egc_enabled = false,
                _ => {}
            },
            0xA1 => self.cg_code_lo = val,
            0xA3 => self.cg_code_hi = val,
            0xA5 => self.cg_line = val,
            0xA9 => {
                // Writes only reach the gaiji RAM
                super::font::cgrom_write(self.jis_code(), self.cg_line & 0x0F, self.cg_line & 0x20 != 0, val);
            }
            0xA4 => self.show_page = (val & 1) as usize,
            0xA6 => self.access_page = (val & 1) as usize,
            0xA8 => self.pal_index = (val & 15) as usize,
            0xAC => self.pal_hw[self.pal_index][COMPONENT_R] = val & 15,
            0xAA => self.pal_hw[self.pal_index][COMPONENT_G] = val & 15,
            0xAE => self.pal_hw[self.pal_index][COMPONENT_B] = val & 15,
            // 0x6A (graphics mode flip-flops), 0x5F (wait), 0x64 (vsync
            // trigger), ... have no effect here.
            _ => {}
        }
    }

    /// The JIS code selected through ports 0xA1 and 0xA3.
    pub fn jis_code(&self) -> u16 {
        (((self.cg_code_hi as u16) + 0x20) << 8 | self.cg_code_lo as u16) & 0xFFFF
    }

    /// Port input.
    pub fn inportb(&mut self, port: u16) -> u8 {
        match port {
            0xA9 => super::font::cgrom_read(self.jis_code(), self.cg_line & 0x0F, self.cg_line & 0x20 != 0),
            _ => 0,
        }
    }

    /// Port output, 16 bits (`outport`). Used for the EGC registers.
    pub fn outportw(&mut self, port: u16, val: u16) {
        if (0x04A0..=0x04AE).contains(&port) && port % 2 == 0 {
            self.egc_regs[((port - 0x04A0) / 2) as usize] = val;
            if port == 0x04A8 {
                self.egc_mask = val;
            }
        }
    }

    /// Writes one VRAM byte at `off` of the accessed page, going through the
    /// GRCG like a CPU write to the plane segments would.
    pub fn vram_write8(&mut self, off: usize, data: u8) {
        if off >= PLANE_SIZE {
            return;
        }
        let page = self.access_page;
        let mode = self.grcg_mode;
        if mode & 0x80 == 0 {
            // GRCG off: a plain write to the (blue) plane.
            self.vram[pidx(page, 0) + off] = data;
            return;
        }
        for p in 0..PLANE_COUNT {
            if mode & (1u8 << p) != 0 {
                continue; // plane disabled
            }
            let tile = self.grcg_tile[p];
            let cell = &mut self.vram[pidx(page, p) + off];
            *cell = if mode & 0x40 != 0 {
                // RMW: bits set in the written data take the tile's value.
                (*cell & !data) | (tile & data)
            } else {
                // TDW: the data is ignored, the tile is written.
                tile
            };
        }
    }

    /// CPU write of one byte to `off` of the given plane's segment on the
    /// accessed page. With the GRCG on, this is the same as `vram_write8()`.
    pub fn vram_plane_write8(&mut self, plane: usize, off: usize, data: u8) {
        if off >= PLANE_SIZE || plane >= PLANE_COUNT {
            return;
        }
        if self.grcg_mode & 0x80 != 0 {
            self.vram_write8(off, data);
        } else {
            let page = self.access_page;
            self.vram[pidx(page, plane) + off] = data;
        }
    }

    /// Plain plane write on the accessed page, ignoring the GRCG.
    pub fn vram_plane_write8_raw(&mut self, plane: usize, off: usize, data: u8) {
        if off < PLANE_SIZE && plane < PLANE_COUNT {
            let page = self.access_page;
            self.vram[pidx(page, plane) + off] = data;
        }
    }

    pub fn vram_plane_read8_raw(&self, plane: usize, off: usize) -> u8 {
        if off < PLANE_SIZE && plane < PLANE_COUNT {
            self.vram[pidx(self.access_page, plane) + off]
        } else {
            0
        }
    }

    /// CPU read of one byte from `off` of the given plane's segment on the
    /// accessed page. In GRCG TCR mode, returns a 1 for every dot whose color
    /// matches the tile.
    pub fn vram_plane_read8(&self, plane: usize, off: usize) -> u8 {
        if off >= PLANE_SIZE || plane >= PLANE_COUNT {
            return 0;
        }
        let page = self.access_page;
        if self.grcg_mode & 0xC0 == 0x80 {
            // TCR
            let mut eq = 0xFFu8;
            for p in 0..PLANE_COUNT {
                if self.grcg_mode & (1u8 << p) != 0 {
                    continue; // plane disabled
                }
                eq &= !(self.vram[pidx(page, p) + off] ^ self.grcg_tile[p]);
            }
            eq
        } else {
            self.vram[pidx(page, plane) + off]
        }
    }

    pub fn vram_plane_read16(&self, plane: usize, off: usize) -> u16 {
        (self.vram_plane_read8(plane, off) as u16) | ((self.vram_plane_read8(plane, off + 1) as u16) << 8)
    }

    pub fn vram_plane_write16(&mut self, plane: usize, off: usize, data: u16) {
        self.vram_plane_write8(plane, off, data as u8);
        self.vram_plane_write8(plane, off + 1, (data >> 8) as u8);
    }

    /// 16-dot access through the EGC window (B plane segment). Reads latch
    /// all 4 planes; writes store the latch under the EGC mask. Without the
    /// EGC, these are regular B plane accesses.
    pub fn egc_read16(&mut self, off: usize) -> u16 {
        if !self.egc_enabled {
            return self.vram_plane_read16(PL_B_INDEX, off);
        }
        let page = self.access_page;
        for p in 0..PLANE_COUNT {
            let b = pidx(page, p) + off;
            if off + 1 < PLANE_SIZE {
                self.egc_latch[p] = (self.vram[b] as u16) | ((self.vram[b + 1] as u16) << 8);
            }
        }
        self.egc_latch[0]
    }

    pub fn egc_write16(&mut self, off: usize, data: u16) {
        if !self.egc_enabled {
            self.vram_plane_write16(PL_B_INDEX, off, data);
            return;
        }
        if off + 1 >= PLANE_SIZE {
            return;
        }
        let page = self.access_page;
        let mask = self.egc_mask;
        for p in 0..PLANE_COUNT {
            let b = pidx(page, p) + off;
            let dst = (self.vram[b] as u16) | ((self.vram[b + 1] as u16) << 8);
            let new = (dst & !mask) | (self.egc_latch[p] & mask);
            self.vram[b] = new as u8;
            self.vram[b + 1] = (new >> 8) as u8;
        }
    }

    /// Clears all planes of the accessed page.
    pub fn clear_access_page(&mut self) {
        let base = pidx(self.access_page, 0);
        for b in &mut self.vram[base..base + PLANE_COUNT * PLANE_SIZE] {
            *b = 0;
        }
    }

    /// Color index (0..16) of a pixel on the given page. For tests/debugging.
    pub fn pixel(&self, page: usize, x: usize, y: usize) -> u8 {
        let off = y * ROW_SIZE + (x >> 3);
        let sh = 7 - (x & 7);
        let mut c = 0u8;
        for p in 0..PLANE_COUNT {
            c |= ((self.vram[pidx(page, p) + off] >> sh) & 1) << p;
        }
        c
    }

    fn blank_tram_jis() -> [u8; TRAM_W * TRAM_H * 2] {
        let mut a = [0u8; TRAM_W * TRAM_H * 2];
        for i in 0..(TRAM_W * TRAM_H) {
            a[i * 2] = 0x20;
        }
        a
    }

    pub fn clear_text(&mut self) {
        self.tram_jis = Self::blank_tram_jis();
        self.tram_atrb = [0xE1; TRAM_W * TRAM_H * 2];
    }

    /// Draws the text layer over the rendered graphics.
    fn render_text(&mut self) {
        for cell in 0..(TRAM_W * TRAM_H) {
            let (cx, cy) = (cell % TRAM_W, cell / TRAM_W);
            let atrb = self.tram_atrb[cell * 2];
            if atrb & 1 == 0 {
                continue; // secret
            }
            let (b0, b1) = (self.tram_jis[cell * 2], self.tram_jis[cell * 2 + 1]);
            let fg: u32 = 0xFF00_0000
                | if atrb & 0x20 != 0 { 0xFF_0000 } else { 0 } // blue
                | if atrb & 0x40 != 0 { 0x00_00FF } else { 0 } // red
                | if atrb & 0x80 != 0 { 0x00_FF00 } else { 0 }; // green
            let reverse = atrb & 0x04 != 0;
            let underline = atrb & 0x08 != 0;
            let vline = atrb & 0x10 != 0;
            // The glyph of this cell: 8 pixels wide, 16 rows
            let glyph = |line: usize| -> u8 {
                if b1 == 0 {
                    super::font::ank_read(b0, line)
                } else {
                    let jis = (((b0 & 0x7F) as u16 + 0x20) << 8) | b1 as u16;
                    super::font::cgrom_read(jis, line as u8, b0 & 0x80 == 0)
                }
            };
            for line in 0..16usize {
                let mut bits = glyph(line);
                if underline && line == 15 {
                    bits = 0xFF;
                }
                if vline {
                    bits |= 0x08;
                }
                for k in 0..8usize {
                    let on = bits & (0x80 >> k) != 0;
                    let px = cx * 8 + k;
                    let py = cy * 16 + line;
                    if on != reverse {
                        self.fb[py * (RES_X as usize) + px] = fg;
                    } else if reverse {
                        self.fb[py * (RES_X as usize) + px] = 0xFF00_0000;
                    }
                }
            }
        }
    }

    /// Converts the shown page + hardware palette into `fb`.
    pub fn render(&mut self) {
        let mut pal = [0u32; COLOR_COUNT];
        for (i, c) in self.pal_hw.iter().enumerate() {
            pal[i] = (c[COMPONENT_R] as u32 * 17)
                | ((c[COMPONENT_G] as u32 * 17) << 8)
                | ((c[COMPONENT_B] as u32 * 17) << 16)
                | 0xFF00_0000;
        }
        if !self.graph_shown {
            for px in self.fb.iter_mut() {
                *px = 0xFF00_0000;
            }
            if self.text_shown {
                self.render_text();
            }
            return;
        }
        let base = pidx(self.show_page, 0);
        let top = self.scroll_top % (RES_Y as usize);
        for i in 0..PLANE_SIZE {
            // Screen row -> VRAM row, with GDC hardware scrolling
            let row = i / ROW_SIZE;
            let src = ((row + top) % (RES_Y as usize)) * ROW_SIZE + (i % ROW_SIZE);
            let b0 = self.vram[base + src];
            let b1 = self.vram[base + PLANE_SIZE + src];
            let b2 = self.vram[base + 2 * PLANE_SIZE + src];
            let b3 = self.vram[base + 3 * PLANE_SIZE + src];
            for bit in 0..8usize {
                let sh = 7 - bit;
                let col = (((b0 >> sh) & 1) as usize)
                    | ((((b1 >> sh) & 1) as usize) << 1)
                    | ((((b2 >> sh) & 1) as usize) << 2)
                    | ((((b3 >> sh) & 1) as usize) << 3);
                self.fb[i * 8 + bit] = pal[col];
            }
        }
        if self.text_shown {
            self.render_text();
        }
    }

    /// Shows the current frame right away, without waiting for a vsync.
    pub fn present(&mut self) {
        self.render();
        host::present(&self.fb, RES_X as u32, RES_Y as u32);
    }

    /// Blocks until the next vertical blanking, then shows the current frame.
    pub fn wait_vsync(&mut self) {
        host::wait_vsync();
        self.vsync_count = self.vsync_count.wrapping_add(1);
        self.render();
        host::present(&self.fb, RES_X as u32, RES_Y as u32);
    }
}

static mut MACHINE: Option<Machine> = None;

/// The one and only machine (the process is single-threaded).
pub fn machine() -> &'static mut Machine {
    unsafe { MACHINE.get_or_insert_with(Machine::new) }
}

/// Replaces the machine with a fresh one (used by tests).
pub fn machine_reset() {
    unsafe { MACHINE = Some(Machine::new()) }
}

pub fn outportb(port: u16, val: u8) {
    machine().outportb(port, val);
}

pub fn inportb(port: u16) -> u8 {
    machine().inportb(port)
}

pub fn outportw(port: u16, val: u16) {
    machine().outportw(port, val);
}

/// `peekb()` on the BIOS data area (segment 0). The emulated machine is a
/// plain 16-color PC-9801: most of it reads as 0.
pub fn peekb(seg: u16, off: u16) -> u8 {
    if seg == 0 && (off as usize) < 0x600 {
        machine().bios_data[off as usize]
    } else {
        0
    }
}

pub fn peek(seg: u16, off: u16) -> u16 {
    peekb(seg, off) as u16 | ((peekb(seg, off.wrapping_add(1)) as u16) << 8)
}

pub fn pokeb(seg: u16, off: u16, val: u8) {
    if seg == 0 && (off as usize) < 0x600 {
        machine().bios_data[off as usize] = val;
        // KB_COUNT: the game empties the BIOS keyboard buffer this way
        if off == 0x0528 && val == 0 {
            crate::libs::master_lib::key::key_buffer_clear();
        }
    }
}

pub fn poke(seg: u16, off: u16, val: u16) {
    pokeb(seg, off, val as u8);
    pokeb(seg, off.wrapping_add(1), (val >> 8) as u8);
}
