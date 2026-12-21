//! Port of th01/zunsoft.cpp
//!
//! ZUN Soft logo used in TH01, TH02 and TH03.

use crate::libs::master_lib::*;
use crate::pc98::*;
use crate::platform::x86real::pc98::egc::egc_start;
use crate::platform::x86real::pc98::machine::{outportb, peekb};
use crate::platform::x86real::pc98::page::{page_access, page_show};
use crate::platform::x86real::pc98::vsync::vsync_wait;
use crate::th01::math::polar::{polar_x, polar_y};

pub const CIRCLE_COUNT: usize = 4;
pub const STAR_COUNT: usize = 50;

pub const LOGO_FILENAME: &str = "touhou.dat";
static CIRCLE_COLORS: [i8; CIRCLE_COUNT] = [4, 3, 2, 1];

pub static mut page_back: page_t = false;
pub static mut page_front: page_t = false;
pub static mut tone: i8 = 0;
pub static mut logo_patnum: i8 = 0;
pub static mut wave_len: i8 = 0;
pub static mut wave_phase: i8 = 0;
pub static mut wave_amp: i8 = 0;
pub static mut wave_padding: i8 = 0;
pub static mut circle_pos: [screen_point_t; CIRCLE_COUNT] =
    [screen_point_t { x: 0, y: 0 }; CIRCLE_COUNT];
pub static mut star_pos: [screen_point_t; STAR_COUNT] =
    [screen_point_t { x: 0, y: 0 }; STAR_COUNT];
pub static mut frame: i16 = 0;
pub static mut circle_speed_x: [i16; CIRCLE_COUNT] = [0; CIRCLE_COUNT];
pub static mut circle_speed_y: [i16; CIRCLE_COUNT] = [0; CIRCLE_COUNT];
pub static mut star_angle: u8 = 0;
pub static mut star_speed: [u8; STAR_COUNT] = [0; STAR_COUNT];

pub fn graph_clear_both() {
    graph_accesspage(1);
    graph_clear();
    graph_accesspage(0);
    graph_clear();
    graph_showpage(0);
}

pub fn zunsoft_init() {
    unsafe {
        mem_assign_all();
        graph_start();
        key_beep_off();
        text_systemline_hide();
        text_cursor_hide();
        egc_start();
        graph_clear_both();
        text_clear();
        page_back = false;
        page_front = true;
        grc_setclip(96, 100, 543, 299);
        graph_hide();
        super_entry_bfnt(LOGO_FILENAME);
        palette_show();
        palette_settone(0);
        graph_show();
    }
}

pub fn zunsoft_exit() {
    super_free();
    graph_clear_both();
    mem_unassign();
    text_clear();
    egc_start();
}

/// Different parameter list compared to the one from vector.hpp, but still
/// similar enough that Borland C++ can't resolve the ambiguity.
pub fn zunsoft_vector2(ret_x: &mut pixel_t, ret_y: &mut pixel_t, angle: u8, length: pixel_t) {
    *ret_x = polar_x(0, length, angle as i32);
    *ret_y = polar_y(0, length, angle as i32);
}

pub fn objects_setup() {
    unsafe {
        circle_pos[0].x = 128;
        circle_speed_x[0] = -8;
        circle_pos[0].y = 320;
        circle_speed_y[0] = 8;

        circle_pos[1].x = 256;
        circle_speed_x[1] = -8;
        circle_pos[1].y = 240;
        circle_speed_y[1] = 8;

        circle_pos[2].x = 384;
        circle_speed_x[2] = -8;
        circle_pos[2].y = 160;
        circle_speed_y[2] = 8;

        circle_pos[3].x = 512;
        circle_speed_x[3] = -8;
        circle_pos[3].y = 80;
        circle_speed_y[3] = 8;

        frame = 0;
        tone = 0;
        logo_patnum = 0;
        wave_len = 23;
        wave_phase = 0;
        wave_amp = 0;

        for i in 0..STAR_COUNT {
            star_pos[i].x = irand() % RES_X;
            star_pos[i].y = irand() % RES_Y;
            star_speed[i] = ((irand() % 32) + 6) as u8;
        }
        star_angle = 0x40;
    }
}

pub fn circles_render_and_update() {
    unsafe {
        let mut i: i16 = (CIRCLE_COUNT as i16) - 1;
        while i >= 0 {
            let u = i as usize;
            grcg_setcolor(GC_RMW, CIRCLE_COLORS[u] as i16);
            grcg_circlefill(circle_pos[u].x, circle_pos[u].y, 96);

            circle_pos[u].x = circle_pos[u].x.wrapping_add(circle_speed_x[u]);
            circle_pos[u].y = circle_pos[u].y.wrapping_add(circle_speed_y[u]);
            if circle_pos[u].x <= 32 || circle_pos[u].x > 607 {
                circle_speed_x[u] = circle_speed_x[u].wrapping_mul(-1);
            }
            if circle_pos[u].y <= 32 || circle_pos[u].y > 367 {
                circle_speed_y[u] = circle_speed_y[u].wrapping_mul(-1);
            }
            i -= 1;
        }
        grcg_off();
    }
}

pub fn stars_render_and_update() {
    unsafe {
        grcg_setcolor(GC_RMW, 5);
        for i in 0..STAR_COUNT {
            let mut dx: pixel_t = 0;
            let mut dy: pixel_t = 0;

            grcg_pset(star_pos[i].x, star_pos[i].y);

            zunsoft_vector2(&mut dx, &mut dy, star_angle, star_speed[i] as pixel_t);
            star_pos[i].x = star_pos[i].x.wrapping_add(dx);
            star_pos[i].y = star_pos[i].y.wrapping_add(dy);
            if star_pos[i].x < 0 {
                star_pos[i].x += 640;
            } else if star_pos[i].x >= 640 {
                star_pos[i].x -= 640;
            }
            if star_pos[i].y < 0 {
                star_pos[i].y += 400;
            } else if star_pos[i].y >= 400 {
                star_pos[i].y -= 400;
            }
        }
        star_angle = star_angle.wrapping_add(1);
        grcg_off();
    }
}

/// Waits for the next vertical blanking.
///
/// The original polls bit 5 of GDC status port 0xA0 twice (first until the
/// beam has left vsync, then until the next vsync starts). In the browser
/// this is a single blocking call to the host's frame timer.
pub fn wait() {
    vsync_wait();
}

pub fn logo_render_and_update() {
    unsafe {
        if frame < 50 {
            return;
        }
        let pn = logo_patnum as i16;
        if frame < 90 {
            if frame == 55 || frame == 60 || frame == 65 {
                logo_patnum = logo_patnum.wrapping_add(2);
            }
            let pn = logo_patnum as i16;
            super_put_8(256, 192, pn + 0);
            super_put_8(320, 192, pn + 1);
        } else if frame < 110 {
            let (l, a, p) = (wave_len as i16, wave_amp as i16, wave_phase as i16);
            super_wave_put(256, 192, pn + 0, l, a, p);
            super_wave_put(320, 192, pn + 1, l, a, p);
            wave_len = wave_len.wrapping_sub(1);
            wave_phase = wave_phase.wrapping_add(4);
            wave_amp = wave_amp.wrapping_add(4);
        } else if frame < 130 {
            if frame == 110 {
                logo_patnum = logo_patnum.wrapping_add(2);
            }
            let pn = logo_patnum as i16;
            let (l, a, p) = (wave_len as i16, wave_amp as i16, wave_phase as i16);
            super_wave_put(256, 192, pn + 0, l, a, p);
            super_wave_put(320, 192, pn + 1, l, a, p);
            wave_len = wave_len.wrapping_add(1);
            wave_phase = wave_phase.wrapping_add(4);
            wave_amp = wave_amp.wrapping_sub(4);
        } else if frame < 170 {
            if frame == 155 || frame == 160 || frame == 165 {
                logo_patnum = logo_patnum.wrapping_add(2);
            }
            let pn = logo_patnum as i16;
            super_put_8(256, 192, pn + 0);
            super_put_8(320, 192, pn + 1);
        }
    }
}

pub fn main() {
    unsafe {
        // Do some setup if we are running on a PC-9821. The emulated machine
        // is not one, so peekb() reads 0 and this is skipped.
        if peekb(0, 0x45C) & 0x40 != 0 {
            graph_mode_change(true);
            outportb(0x6A, 0x20); // Disable 256-color mode
            graph_mode_change(false);
        }
        zunsoft_init();
        objects_setup();
        loop {
            if frame > 180 {
                if tone <= tone_black() {
                    break;
                }
                tone = tone.wrapping_sub(2);
                palette_settone(tone as i16);
            } else if tone < tone_100() {
                tone = tone.wrapping_add(2);
                palette_settone(tone as i16);
            }

            grcg_setcolor(GC_RMW, 0);
            grcg_byteboxfill_x(12, 100, 67, 299);
            stars_render_and_update();
            circles_render_and_update();
            logo_render_and_update();
            wait();
            wait();

            page_front = page_back;
            page_show(page_back);
            page_back = !page_back;
            page_access(page_back);

            let mut quit: i16 = 0;
            for keygroup in 0..8 {
                quit |= key_sense(keygroup);
            }
            if quit != 0 {
                break;
            }
            frame += 1;
        }
        zunsoft_exit();
    }
}
