//! Port of th01/fuuin_04.cpp: FUUIN.EXE's frame delay, the `BINARY == 'E'`
//! .GRP palette fades, and the text typing from th01/end/type.hpp.

use crate::pc98::*;
use crate::th01::end::type_::COL_TYPE;
use crate::th01::formats::img_data::grp_palette;
use crate::th01::hardware::graph::{graph_putsa_fx, z_Palettes, z_palette_set_all_show};
use crate::th01::hardware::grppsafx::FX_WEIGHT_NORMAL;
use crate::th01::hardware::vsync::{vsync_tick, z_vsync_Count1};

const TYPE_DELAY: u16 = 3;
const TYPE_FX: i16 = COL_TYPE | FX_WEIGHT_NORMAL;

const TONE_STEP_PER_FRAME: i16 = 5;

pub static mut grp_palette_tone: i16 = 0;

/// Special FUUIN.EXE version of frame_delay() that resets [z_vsync_Count1]
/// first.
pub fn frame_delay(frames: u16) {
    unsafe {
        z_vsync_Count1 = 0;
        while (z_vsync_Count1 as u16) < frames {
            vsync_tick();
        }
    }
}

/// Sets the hardware palette to [grp_palette], scaled by [tone]: 0 is black,
/// 100 the original colors, and 200 white. Leaves color #0 untouched.
pub fn grp_palette_settone(tone: i16) {
    let tone = tone.clamp(0, 200);
    unsafe {
        for col in 1..COLOR_COUNT {
            for comp in 0..COMPONENT_COUNT {
                let base = grp_palette[col].v(comp) as i16;
                let v = if tone > 100 {
                    base + (((RGB4::max() as i16 - base) * (tone - 100)) / 100)
                } else {
                    base - ((base * (100 - tone)) / 100)
                };
                z_Palettes[col].set_v(comp, v as svc_comp_t);
            }
        }
        grp_palette_tone = tone;
        let pal = z_Palettes;
        z_palette_set_all_show(&pal);
    }
}

fn fade_loop(tone_start: i16, step: i16, delay: u16) {
    let mut tone = tone_start;
    for _ in 0..(100 / TONE_STEP_PER_FRAME) {
        tone += step;
        grp_palette_settone(tone);
        frame_delay(delay);
    }
}

pub fn grp_palette_black_out(frame_delay_per_step: u16) {
    fade_loop(100, -TONE_STEP_PER_FRAME, frame_delay_per_step);
}

pub fn grp_palette_black_in(frame_delay_per_step: u16) {
    fade_loop(0, TONE_STEP_PER_FRAME, frame_delay_per_step);
}

pub fn grp_palette_white_out(frame_delay_per_step: u16) {
    fade_loop(100, TONE_STEP_PER_FRAME, frame_delay_per_step);
}

pub fn grp_palette_white_in(frame_delay_per_step: u16) {
    fade_loop(200, -TONE_STEP_PER_FRAME, frame_delay_per_step);
}

/// Types [len] halfwidth characters. Reading past the end of [str_] (which the
/// original does for one string) hits the terminator, and only delays.
pub fn graph_type_ank_n(left: screen_x_t, top: vram_y_t, len: usize, str_: &[shiftjis_t]) {
    for i in 0..len {
        if let Some(&c) = str_.get(i) {
            graph_putsa_fx(left + (i as i16 * GLYPH_HALF_W), top, TYPE_FX, &[c]);
        }
        frame_delay(TYPE_DELAY);
    }
}

/// Types [len] fullwidth characters.
pub fn graph_type_kanji_n(left: screen_x_t, top: vram_y_t, len: usize, str_: &[shiftjis_t]) {
    for i in 0..len {
        graph_putsa_fx(
            left + (i as i16 * GLYPH_FULL_W),
            top,
            TYPE_FX,
            &str_[(2 * i)..((2 * i) + 2)],
        );
        frame_delay(TYPE_DELAY);
    }
}
