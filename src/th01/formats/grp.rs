//! Port of th01/formats/grp.cpp and grp.h
//!
//! /// .PI variant
//! /// -----------
//! .PI is a common lossless PC-98 image format that features efficient
//! compression for the often dithered 16-color pixel art typically associated
//! with the platform. This .GRP format only differs from regular .PI files in
//! two minor aspects:
//!
//! • The two magic header bytes are "ZN" instead of "Pi". (Lol)
//! • The palette uses PC-98-native 4-bit color component values from 0x0 to
//!   0xF, leaving the top 4 bits empty. .PI loaders that expect 8-bit color
//!   components will therefore interpret .GRP images as being very dark.
//!
//! These functions are just wrappers around the PiLoad library, which
//! implements the actual format by directly decoding an image to VRAM.
//! All .GRP images are assumed to be 640×400.
//!
//! TODO(port): the `BINARY == 'E'` functions (`grp_palette_tone`,
//! `grp_palette_settone()`, `grp_palette_black_out()`, ... ) exist only in the
//! ending's executable and are ported with th01/end/.

use super::img_data::*;
use crate::libs::master_lib::file::*;
use crate::libs::piloadc::piloadc::*;
use crate::pc98::*;
use crate::th01::hardware::graph::z_palette_set_all_show;

// The same size that master.lib uses in graph_pi_load_pack(), with no
// explanation for it given in either master.lib or PILOADC.DOC...
pub const GRP_BUFFER_SIZE: u16 = 0x4000;

// *Not* offsetof(PiHeader, palette)!
const PI_PALETTE_OFFSET: i32 = 0x12;

fn read_grp_palette() {
    let mut b = [0u8; 48];
    file_read(&mut b);
    unsafe {
        for i in 0..COLOR_COUNT {
            grp_palette[i] = RGB4 {
                r: b[i * 3] as i8,
                g: b[i * 3 + 1] as i8,
                b: b[i * 3 + 2] as i8,
            };
        }
    }
}

/// Sane version of `grp_palette_load_show()`. Returns 0 on success, 1 on file
/// opening failure.
pub fn grp_palette_load_show_sane(fn_: &str) -> i16 {
    if !file_ropen(fn_) {
        return 1;
    }
    file_seek(PI_PALETTE_OFFSET, 0);
    read_grp_palette();
    unsafe { z_palette_set_all_show(&grp_palette) };
    file_close();
    0
}

pub fn grp_palette_load(fn_: &str) -> i16 {
    if !file_ropen(fn_) {
        return 1;
    }
    file_seek(PI_PALETTE_OFFSET, 0);
    read_grp_palette();
    file_close();
    0
}

/// Overwrites `grp_palette` with `pal`.
pub fn grp_palette_set_all(pal: &Palette4) {
    unsafe { grp_palette = *pal };
}

pub fn grp_put_palette_show(fn_: &str) -> i16 {
    unsafe {
        let mut option: i16 = 0;
        let mut ret: i8 = 0; // uninitialized in the original if !flag_grp_put

        if flag_palette_show {
            // Setting bit 1 should set a resident palette of sorts, but this
            // is not actually supported by the PC-98 version of piloadc...
            option |= 2;
        }
        if flag_grp_colorkey {
            option = PILOAD_OPT_COLORKEY(15);
        }
        if flag_grp_put {
            ret = PiLoadL(fn_, 0, 0, 100, option) as i8;
        }
        if flag_palette_show {
            grp_palette_load_show_sane(fn_);
        } else {
            grp_palette_load(fn_);
        }
        ret as i16
    }
}

/// Displays the .GRP image loaded from `fn_` on the currently accessed VRAM
/// page, using the current hardware palette. Returns the return value from
/// PiLoad.
pub fn grp_put(fn_: &str) -> i16 {
    unsafe {
        flag_palette_show = false;
        let ret = grp_put_palette_show(fn_);
        flag_palette_show = true;
        ret
    }
}

/// Just loads `grp_palette` from the .GRP file with the given `fn_`, and
/// updates the hardware palette with it. Returns garbage.
pub fn grp_palette_load_show(fn_: &str) -> i16 {
    unsafe {
        flag_grp_put = false;
        let ret = grp_put_palette_show(fn_);
        flag_grp_put = true;
        ret
    }
}

/// Like `grp_put()`, but treats color #15 as transparent.
pub fn grp_put_colorkey(fn_: &str) -> i16 {
    unsafe {
        flag_grp_colorkey = true;
        flag_palette_show = false;
        let ret = grp_put_palette_show(fn_);
        flag_palette_show = true;
        flag_grp_colorkey = false;
        ret
    }
}
