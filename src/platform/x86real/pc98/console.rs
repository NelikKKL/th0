//! A minimal emulation of the PC-98 MS-DOS console (the ANSI escape sequence
//! driver reached through INT DCh) writing to the text RAM. WEB-ONLY FILE.
//!
//! Supported: printable ANK and Shift-JIS text, CR/LF/BS/TAB, `ESC[y;xH`,
//! `ESC[2J` and `ESC*` (clear screen), `ESC[...m` (colors and attributes) and
//! the `ESC[>1h/l` and `ESC[>3h/l` mode switches (recorded only).

use super::machine::Machine;
use crate::pc98::*;
use crate::shiftjis::{ismbblead, mbcjmstojis};

const DEFAULT_ATRB: u8 = 0xE1; // white, visible

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Normal,
    Esc,
    Csi,
}

pub struct Console {
    pub x: usize,
    pub y: usize,
    pub atrb: u8,
    state: State,
    params: Vec<i32>,
    cur_param: Option<i32>,
    private: bool,
    lead: Option<u8>,
    /// `ESC[>3h` (20-line mode) is active
    pub lines_20: bool,
    /// `ESC[>1l` (system line shown) is active
    pub systemline: bool,
}

impl Console {
    pub fn new() -> Self {
        Console {
            x: 0,
            y: 0,
            atrb: DEFAULT_ATRB,
            state: State::Normal,
            params: Vec::new(),
            cur_param: None,
            private: false,
            lead: None,
            lines_20: false,
            systemline: true,
        }
    }
}

fn color_bits(n: i32) -> u8 {
    // PC-98: 0 black, 1 red, 2 green, 3 yellow, 4 blue, 5 magenta, 6 cyan, 7 white
    let c = n as u8;
    let mut bits = 0;
    if c & 1 != 0 {
        bits |= 0x40; // red
    }
    if c & 2 != 0 {
        bits |= 0x80; // green
    }
    if c & 4 != 0 {
        bits |= 0x20; // blue
    }
    bits
}

impl Machine {
    /// Writes to the console, like `z_text_print()` does via INT DCh.
    pub fn console_write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.console_byte(b);
        }
    }

    fn console_clear(&mut self) {
        self.clear_text();
        self.console.x = 0;
        self.console.y = 0;
    }

    fn console_scroll(&mut self) {
        let row = TRAM_W * 2;
        self.tram_jis.copy_within(row.., 0);
        self.tram_atrb.copy_within(row.., 0);
        let last = (TRAM_H - 1) * row;
        for i in 0..TRAM_W {
            self.tram_jis[last + i * 2] = 0x20;
            self.tram_jis[last + i * 2 + 1] = 0;
            self.tram_atrb[last + i * 2] = DEFAULT_ATRB;
            self.tram_atrb[last + i * 2 + 1] = 0;
        }
    }

    fn console_put_cell(&mut self, b0: u8, b1: u8) {
        if self.console.y >= TRAM_H {
            self.console_scroll();
            self.console.y = TRAM_H - 1;
        }
        let i = (self.console.y * TRAM_W + self.console.x) * 2;
        self.tram_jis[i] = b0;
        self.tram_jis[i + 1] = b1;
        self.tram_atrb[i] = self.console.atrb;
        self.tram_atrb[i + 1] = self.console.atrb;
        self.console.x += 1;
        if self.console.x >= TRAM_W {
            self.console.x = 0;
            self.console.y += 1;
        }
    }

    fn console_byte(&mut self, b: u8) {
        match self.console.state {
            State::Esc => {
                match b {
                    b'[' => {
                        self.console.state = State::Csi;
                        self.console.params.clear();
                        self.console.cur_param = None;
                        self.console.private = false;
                    }
                    b'*' => {
                        self.console_clear();
                        self.console.state = State::Normal;
                    }
                    _ => self.console.state = State::Normal,
                }
                return;
            }
            State::Csi => {
                match b {
                    b'0'..=b'9' => {
                        let d = (b - b'0') as i32;
                        self.console.cur_param = Some(self.console.cur_param.unwrap_or(0) * 10 + d);
                    }
                    b';' => {
                        let p = self.console.cur_param.take().unwrap_or(0);
                        self.console.params.push(p);
                    }
                    b'>' | b'?' => self.console.private = true,
                    0x40..=0x7E => {
                        if let Some(p) = self.console.cur_param.take() {
                            self.console.params.push(p);
                        }
                        self.console_csi(b);
                        self.console.state = State::Normal;
                    }
                    _ => self.console.state = State::Normal,
                }
                return;
            }
            State::Normal => {}
        }

        if let Some(lead) = self.console.lead.take() {
            let cp = mbcjmstojis(((lead as u16) << 8) | b as u16);
            if cp == 0 {
                return;
            }
            if self.console.x == TRAM_W - 1 {
                self.console_put_cell(b' ', 0);
            }
            let hi = ((cp >> 8) as u8).wrapping_add(0xE0);
            self.console_put_cell(hi, cp as u8);
            self.console_put_cell(hi | 0x80, cp as u8);
            return;
        }
        match b {
            0x1B => self.console.state = State::Esc,
            b'\r' => self.console.x = 0,
            b'\n' => {
                self.console.x = 0;
                self.console.y += 1;
                if self.console.y >= TRAM_H {
                    self.console_scroll();
                    self.console.y = TRAM_H - 1;
                }
            }
            0x08 => self.console.x = self.console.x.saturating_sub(1),
            0x07 => {}
            0x09 => self.console.x = ((self.console.x / 8) + 1) * 8,
            _ if ismbblead(b) => self.console.lead = Some(b),
            _ => self.console_put_cell(b, 0),
        }
    }

    fn console_csi(&mut self, final_byte: u8) {
        let p = self.console.params.clone();
        let arg = |i: usize, default: i32| -> i32 { p.get(i).copied().filter(|v| *v != 0).unwrap_or(default) };
        match final_byte {
            b'H' | b'f' => {
                self.console.y = (arg(0, 1) - 1).clamp(0, TRAM_H as i32 - 1) as usize;
                self.console.x = (arg(1, 1) - 1).clamp(0, TRAM_W as i32 - 1) as usize;
            }
            b'J' => {
                if p.first().copied() == Some(2) {
                    self.console_clear();
                }
            }
            b'm' => {
                if p.is_empty() {
                    self.console.atrb = DEFAULT_ATRB;
                }
                for &n in &p {
                    match n {
                        0 => self.console.atrb = DEFAULT_ATRB,
                        4 => self.console.atrb |= 0x08, // underline
                        5 => self.console.atrb |= 0x02, // blink
                        7 => self.console.atrb |= 0x04, // reverse
                        8 => self.console.atrb &= !0x01, // secret
                        30..=37 => self.console.atrb = (self.console.atrb & 0x1F) | color_bits(n - 30),
                        // Background colors are reverse video in that color
                        40..=47 => {
                            self.console.atrb = (self.console.atrb & 0x1B) | 0x04 | color_bits(n - 40);
                        }
                        _ => {}
                    }
                }
            }
            b'h' | b'l' if self.console.private => {
                let on = final_byte == b'h';
                match p.first().copied() {
                    Some(1) => self.console.systemline = !on,
                    Some(3) => self.console.lines_20 = on,
                    _ => {}
                }
            }
            _ => {}
        }
    }
}
