//! Port of th01/hardware/graph.cpp (+ graph.h, palette.h)
//!
//! (`graph_r_lineloop_put()` / `graph_r_lineloop_unput()` are declared in
//! graph.h, but implemented in shape.cpp, and therefore in main/shape.rs.)

use super::egcrect::egc_copy_rect_1_to_0_16;
use super::grcg::grcg_off;
use super::vsync::z_vsync_wait;
use crate::pc98::*;
use crate::planar::*;
use super::grppsafx::*;
use crate::platform::x86real::pc98::machine::{inportb, machine, outportb};
use crate::shiftjis::*;
use crate::host;
use crate::libs::master_lib::resdata::*;

pub const V_BLACK: vc2 = 0;
pub const V_GRAY: vc2 = 1;
pub const V_GREEN: vc2 = 3;
pub const V_WHITE: vc2 = 7;
pub const V_RED: vc2 = 10;

// Never read from, so it's supposedly only there for debugging purposes?
static mut graph_r_last_line_end: screen_point_t = screen_point_t { x: 0, y: 0 };
static mut page_accessed: page_t = false;

// Clipping helpers (macros in the original)
// -----------------------------------------

#[inline]
fn fix_order(low: &mut i16, high: &mut i16) {
    if *low > *high {
        core::mem::swap(low, high);
    }
}

/// `clip_min`. Returns `false` where the original returns from the function.
#[inline]
fn clip_min(low: &mut i16, high: &mut i16, minimum: i16) -> bool {
    if *low < minimum {
        if *high < minimum {
            return false;
        }
        *low = minimum;
    }
    true
}

#[inline]
fn clip_max(low: &mut i16, high: &mut i16, maximum: i16) -> bool {
    if *high > maximum {
        if *low > maximum {
            return false;
        }
        *high = maximum;
    }
    true
}

#[inline]
fn clip_x(left: &mut i16, right: &mut i16) -> bool {
    clip_min(left, right, 0) && clip_max(left, right, RES_X - 1)
}

#[inline]
fn clip_y(top: &mut i16, bottom: &mut i16) -> bool {
    clip_min(top, bottom, 0) && clip_max(top, bottom, RES_Y - 1)
}

// BIOS
// ----

fn graph_access_and_show_0() {
    graph_accesspage_func(0);
    graph_showpage_func(false);
}

fn cgrom_code_and_grcg_off() {
    outportb(0x68, 0xA); // CG ROM code access
    grcg_off();
}

fn z_graph_400line() {
    z_graph_hide();
    // INT 18h AH=42h: 640x400. The emulated machine is always in that mode.
    outportb(0x6A, 1); // 16-color, analog mode
}

fn z_graph_access_and_show_0() {
    graph_access_and_show_0();
    cgrom_code_and_grcg_off();
    z_graph_show();
}

pub fn z_graph_init() {
    z_graph_400line();
    unsafe { z_palette_set_all_show(&z_Palettes) };
    graph_access_and_show_0();
    z_graph_clear_0();
    cgrom_code_and_grcg_off();
    z_graph_show();
}

pub fn graph_400line_access_and_show_0() {
    z_graph_400line();
    z_graph_access_and_show_0();
}

pub fn z_graph_exit() {
    z_palette_black();
    z_graph_clear_0();
    graph_access_and_show_0();
    z_graph_show();
    cgrom_code_and_grcg_off();
}

pub fn z_graph_show() {
    machine().graph_shown = true;
}

pub fn z_graph_hide() {
    machine().graph_shown = false;
}

// Page flipping
// -------------

pub fn graph_showpage_func(page: page_t) {
    outportb(0xA4, page as u8);
}

pub fn graph_accesspage_func(page: i16) {
    // ZUN quirk: `page_accessed` is a bool, so page 2 is stored as 1 even
    // though the hardware treats it like page 0.
    unsafe { page_accessed = page != 0 };
    outportb(0xA6, page as u8);
}

/// master.lib's `graph_accesspage()` macro
fn graph_accesspage(page: i16) {
    outportb(0xA6, page as u8);
}

// Hardware
// --------

pub fn z_palette_show_single(col: vc2, r: svc_comp2, g: svc_comp2, b: svc_comp2) {
    outportb(0xA8, col as u8);
    outportb(0xAA, g as u8);
    outportb(0xAC, r as u8);
    outportb(0xAE, b as u8);
}

fn z_palette_show_single_col(col: vc2, rgb: &RGB4) {
    z_palette_show_single(col, rgb.r as i16, rgb.g as i16, rgb.b as i16);
}

fn grcg_setcolor_raw(mode: u8, col: vc2) {
    outportb(0x7C, mode);
    outportb(0x7E, if col & 1 != 0 { 0xFF } else { 0x00 });
    outportb(0x7E, if col & 2 != 0 { 0xFF } else { 0x00 });
    outportb(0x7E, if col & 4 != 0 { 0xFF } else { 0x00 });
    outportb(0x7E, if col & 8 != 0 { 0xFF } else { 0x00 });
}

pub fn grcg_setcolor_rmw(col: vc2) {
    grcg_setcolor_raw(0xC0, col);
}

/// Enters TCR (Tile Compare Read / "color extraction") mode. VRAM reads will
/// return 1 for any dot whose corresponding pixel has the given `col`, and 0
/// otherwise.
pub fn grcg_setcolor_tcr(col: vc2) {
    grcg_setcolor_raw(0x80, col);
}

pub fn grcg_off_func() {
    grcg_off();
}

// Palette
// -------

pub static mut z_Palettes: Palette4 = Palette4 {
    colors: [
        RGB4 { r: 0x0, g: 0x0, b: 0x0 }, //  0: Black
        RGB4 { r: 0x0, g: 0x0, b: 0xF }, //  1: Blue
        RGB4 { r: 0x0, g: 0xF, b: 0x0 }, //  2: Green
        RGB4 { r: 0x0, g: 0xF, b: 0xF }, //  3: Cyan
        RGB4 { r: 0xF, g: 0x0, b: 0x0 }, //  4: Red
        RGB4 { r: 0xF, g: 0x0, b: 0xF }, //  5: Magenta
        RGB4 { r: 0xF, g: 0xF, b: 0x0 }, //  6: Yellow
        RGB4 { r: 0xF, g: 0xF, b: 0xF }, //  7: White
        RGB4 { r: 0x8, g: 0x8, b: 0x8 }, //  8: Gray
        RGB4 { r: 0x0, g: 0x0, b: 0xA }, //  9: Dark blue
        RGB4 { r: 0x0, g: 0xA, b: 0x0 }, // 10: Dark green
        RGB4 { r: 0x0, g: 0xA, b: 0xA }, // 11: Dark cyan
        RGB4 { r: 0xA, g: 0x0, b: 0x0 }, // 12: Dark red
        RGB4 { r: 0xA, g: 0x0, b: 0xA }, // 13: Purple
        RGB4 { r: 0xA, g: 0xA, b: 0x0 }, // 14: Gold
        RGB4 { r: 0xC, g: 0xC, b: 0xC }, // 15: Silver
    ],
};

/// Calls `z_palette_set_show()` for all colors in `pal`.
pub fn z_palette_set_all_show(pal: &Palette4) {
    for i in 0..COLOR_COUNT {
        z_palette_set_show(i as vc2, pal[i].r as i16, pal[i].g as i16, pal[i].b as i16);
    }
}

/// Clamps #`r``g``b` to the 4-bit 0-15 range, then sets the given `col` in
/// both `z_Palettes` and the hardware palette to that value.
pub fn z_palette_set_show(col: vc2, r: svc_comp2, g: svc_comp2, b: svc_comp2) {
    let max = RGB4::max() as i16;
    let min = RGB4::min() as i16;
    let clamp = |v: i16| -> i16 {
        let v = if v < max { v } else { max };
        if v > min { v } else { min }
    };
    let (r, g, b) = (clamp(r), clamp(g), clamp(b));
    unsafe {
        z_Palettes[col as usize].r = r as i8;
        z_Palettes[col as usize].g = g as i8;
        z_Palettes[col as usize].b = b as i8;
    }
    z_palette_show_single(col, r, g, b);
}

// Whole-page functions
// --------------------

fn fill_accessed_plane_b() {
    let m = machine();
    for off in 0..PLANE_SIZE {
        m.vram_plane_write8(PL_B, off, 0xFF);
    }
}

pub fn z_graph_clear() {
    grcg_setcolor_rmw(0);
    fill_accessed_plane_b();
    grcg_off_func();
}

pub fn z_graph_clear_0() {
    // Yes, page 2, twice. Which effectively is the same as page 0... at least
    // according to any real hardware and emulator tests I could come up with.
    graph_accesspage_func(2);
    z_graph_clear();
    graph_accesspage_func(2);
    z_graph_clear();
}

pub fn z_graph_clear_col(col: svc_t) {
    grcg_setcolor_rmw(col as i16 as u16);
    fill_accessed_plane_b();
    grcg_off_func();
}

/// Copies `w` bytes of one row of all 4 planes from the accessed page.
fn row_snap(off: usize, w: usize) -> [Vec<u8>; PLANE_COUNT] {
    let m = machine();
    let mut tmp: [Vec<u8>; PLANE_COUNT] = [vec![], vec![], vec![], vec![]];
    for p in 0..PLANE_COUNT {
        tmp[p] = (0..w).map(|i| m.vram_plane_read8(p, off + i)).collect();
    }
    tmp
}

fn row_put(off: usize, tmp: &[Vec<u8>; PLANE_COUNT]) {
    let m = machine();
    for p in 0..PLANE_COUNT {
        for (i, b) in tmp[p].iter().enumerate() {
            m.vram_plane_write8(p, off + i, *b);
        }
    }
}

/// Copies the content of the VRAM page that was set as the accessed one by the
/// last call to `graph_accesspage_func()` to the opposite one. Returns with the
/// accessed page unchanged.
pub fn graph_copy_accessed_page_to_other() {
    let accessed = unsafe { page_accessed };
    let page_front: i16 = (accessed as i16) ^ 1;
    let mut off: usize = 0;
    for _y in 0..RES_Y {
        let tmp = row_snap(off, ROW_SIZE);
        graph_accesspage(page_front);
        row_put(off, &tmp);
        graph_accesspage(accessed as i16);
        off += ROW_SIZE;
    }
}

// Palette fades
// -------------

const FADE_DELAY: u32 = 10;

fn fade_loop(fadepal: &mut Palette4, mut per_comp: impl FnMut(&mut Palette4, usize, usize)) {
    for _i in 0..Palette4::range() {
        z_vsync_wait();
        for col in 0..COLOR_COUNT {
            for comp in 0..COMPONENT_COUNT {
                per_comp(fadepal, col, comp);
            }
            z_palette_show_single_col(col as vc2, &fadepal[col]);
        }
        host::sleep_ms(FADE_DELAY);
    }
}

/// Sets all hardware colors to #000, without touching `z_Palettes`.
pub fn z_palette_black() {
    for col in 0..COLOR_COUNT {
        z_palette_show_single(col as vc2, 0, 0, 0);
    }
}

/// `z_palette_set_black()`: sets all colors in both the hardware palette and
/// [z_Palettes] to #000.
pub fn z_palette_set_black() {
    unsafe {
        z_Palettes = Palette4 { colors: [RGB4::default(); COLOR_COUNT] };
        let pal = z_Palettes;
        z_palette_set_all_show(&pal);
    }
}

/// `z_palette_black_out_step()`
pub fn z_palette_black_out_step() {
    unsafe {
        for col in 0..COLOR_COUNT {
            for comp in 0..COMPONENT_COUNT {
                let v = z_Palettes[col].v(comp);
                if v > 0 {
                    z_Palettes[col].set_v(comp, v - 1);
                }
            }
        }
        let pal = z_Palettes;
        z_palette_set_all_show(&pal);
    }
}

/// `z_palette_black_in_step_to()`: performs a single ramping step from
/// [z_Palettes] to [target].
pub fn z_palette_black_in_step_to(target: &Palette4) {
    unsafe {
        for col in 0..COLOR_COUNT {
            for comp in 0..COMPONENT_COUNT {
                let v = z_Palettes[col].v(comp);
                if target[col].v(comp) > v {
                    z_Palettes[col].set_v(comp, v + 1);
                }
            }
        }
        let pal = z_Palettes;
        z_palette_set_all_show(&pal);
    }
}

/// Fades all hardware colors from #000 to their value in `z_Palettes`.
pub fn z_palette_black_in() {
    let mut fadepal = Palette4 { colors: [RGB4::default(); COLOR_COUNT] };
    fade_loop(&mut fadepal, |pal, col, comp| unsafe {
        if pal[col].v(comp) < z_Palettes[col].v(comp) {
            let v = pal[col].v(comp);
            pal[col].set_v(comp, v + 1);
        }
    });
}

/// Fades all hardware colors from their value in `z_Palettes` to #000,
/// without modifying `z_Palettes`.
pub fn z_palette_black_out() {
    let mut fadepal = unsafe { z_Palettes };
    fade_loop(&mut fadepal, |pal, col, comp| {
        if pal[col].v(comp) > RGB4::min() {
            let v = pal[col].v(comp);
            pal[col].set_v(comp, v - 1);
        }
    });
}

/// Sets all hardware colors to #FFF, without touching `z_Palettes`.
pub fn z_palette_white() {
    let max = RGB4::max() as i16;
    for col in 0..COLOR_COUNT {
        z_palette_show_single(col as vc2, max, max, max);
    }
}

pub fn z_palette_white_in() {
    let mut fadepal = Palette4 {
        colors: [RGB4 { r: RGB4::max(), g: RGB4::max(), b: RGB4::max() }; COLOR_COUNT],
    };
    fade_loop(&mut fadepal, |pal, col, comp| unsafe {
        if pal[col].v(comp) > z_Palettes[col].v(comp) {
            let v = pal[col].v(comp);
            pal[col].set_v(comp, v - 1);
        }
    });
}

pub fn z_palette_white_out() {
    let mut fadepal = unsafe { z_Palettes };
    fade_loop(&mut fadepal, |pal, col, comp| {
        if pal[col].v(comp) < RGB4::max() {
            let v = pal[col].v(comp);
            pal[col].set_v(comp, v + 1);
        }
    });
}

pub fn z_palette_show() {
    unsafe {
        for i in 0..COLOR_COUNT {
            z_palette_show_single_col(i as vc2, &z_Palettes[i]);
        }
    }
}

/// Fades each hardware palette color from the given RGB value to its
/// respective value in `z_Palettes`, blocking `step_ms` milliseconds at each
/// of the 16 fade steps. If `keep` is nonzero for a specific color number,
/// that color is excluded from the fade calculation and will stay at its
/// `z_Palettes` value throughout the function.
pub fn z_palette_fade_from(
    from_r: svc_comp_t,
    from_g: svc_comp_t,
    from_b: svc_comp_t,
    keep: &[vc2; COLOR_COUNT],
    step_ms: u16,
) {
    let mut fadepal = Palette4 { colors: [RGB4::default(); COLOR_COUNT] };
    unsafe {
        for i in 0..COLOR_COUNT {
            if keep[i] == 0 {
                fadepal[i] = RGB4 { r: from_r, g: from_g, b: from_b };
            } else {
                fadepal[i] = z_Palettes[i];
            }
        }
        for _i in 0..Palette4::range() {
            z_vsync_wait();
            for col in 0..COLOR_COUNT {
                for comp in 0..COMPONENT_COUNT {
                    let cur = fadepal[col].v(comp);
                    let target = z_Palettes[col].v(comp);
                    if cur != target {
                        fadepal[col].set_v(comp, cur + if cur < target { 1 } else { -1 });
                    }
                }
                z_palette_show_single_col(col as vc2, &fadepal[col]);
            }
            host::sleep_ms(step_ms as u32);
        }
    }
}

// Points
// ------

pub fn z_grcg_pset(x: screen_x_t, y: vram_y_t, col: vc2) {
    grcg_setcolor_rmw(col);
    vram_chunk_put8(PL_B, vram_offset_mulshift(x, y), 0x80u8 >> (x & BYTE_MASK));
    grcg_off_func();
}

/// Returns the color value at the given point on the current VRAM page.
pub fn z_graph_readdot(x: screen_x_t, y: vram_y_t) -> i16 {
    let o = vram_offset_mulshift(x, y);
    let mask: u8 = 0x80u8 >> (x & BYTE_MASK);
    let mut ret: i16 = 0;
    if vram_chunk_get8(PL_B, o) & mask != 0 {
        ret |= 1;
    }
    if vram_chunk_get8(PL_R, o) & mask != 0 {
        ret |= 2;
    }
    if vram_chunk_get8(PL_G, o) & mask != 0 {
        ret |= 4;
    }
    if vram_chunk_get8(PL_E, o) & mask != 0 {
        ret |= 8;
    }
    ret
}

// Restorable line drawing
// -----------------------

/// `true` copies the pixels to be drawn from the same position on page 1, thus
/// restoring them with the background image. `false` (the default) draws them
/// regularly in the given `col`.
static mut graph_r_unput: bool = false;

/// Not used for purely horizontal lines.
static mut graph_r_pattern: dots16_t = 0x80; // 1 pixel (*       )

fn shr16(v: u16, n: i16) -> u16 {
    if n >= 16 { 0 } else { v >> n }
}

fn shl16(v: u16, n: i16) -> u16 {
    if n >= 16 { 0 } else { v << n }
}

/// Draws straight horizontal lines.
pub fn graph_r_hline(mut left: screen_x_t, mut right: screen_x_t, y: vram_y_t, col: vc2) {
    fix_order(&mut left, &mut right);
    if !clip_x(&mut left, &mut right) {
        return;
    }
    unsafe {
        graph_r_last_line_end.x = right;
        graph_r_last_line_end.y = y;

        let vram_row: vram_offset_t = vram_offset_muldiv(left, y);
        let full_bytes_to_put: i16 = (right / BYTE_DOTS) - (left / BYTE_DOTS);
        let left_pixels: u8 = 0xFFu8 >> (left & BYTE_MASK);
        let right_pixels: u8 = (0xFFu16 << (BYTE_MASK - (right & BYTE_MASK))) as u8;

        if !graph_r_unput {
            grcg_setcolor_rmw(col);
        }
        if graph_r_unput {
            egc_copy_rect_1_to_0_16(left, y, RES_X - left, 1);
        } else if full_bytes_to_put == 0 {
            grcg_put8(vram_row, left_pixels & right_pixels);
        } else {
            grcg_put8(vram_row, left_pixels);
            let mut x: i16 = 1;
            while x < full_bytes_to_put {
                grcg_put8(vram_row.wrapping_add(x), 0xFF);
                x += 1;
            }
            grcg_put8(vram_row.wrapping_add(full_bytes_to_put), right_pixels);
        }
        if !graph_r_unput {
            grcg_off_func();
        }
    }
}

/// Draws straight vertical lines.
pub fn graph_r_vline(x: screen_x_t, mut top: vram_y_t, mut bottom: vram_y_t, col: vc2) {
    fix_order(&mut top, &mut bottom);
    if !clip_y(&mut top, &mut bottom) {
        return;
    }
    unsafe {
        graph_r_last_line_end.x = x;
        graph_r_last_line_end.y = bottom;

        if graph_r_unput {
            egc_copy_rect_1_to_0_16(x, top, (2 * BYTE_DOTS) as pixel_t, bottom - top);
            return;
        }
        let mut vram_row_offset: vram_offset_t = vram_offset_shift(x, top);
        let n = x & BYTE_MASK;
        let pattern: dots16_t = shr16(graph_r_pattern, n) | shl16(graph_r_pattern, 16 - n);

        grcg_setcolor_rmw(col);
        let mut y = top;
        while y <= bottom {
            grcg_put16(vram_row_offset, pattern);
            vram_row_offset = vram_row_offset.wrapping_add(ROW_SIZE as i16);
            y += 1;
        }
        grcg_off_func();
    }
}

/// Recovers horizontal 32-pixel chunks along on the given arbitrary-angled
/// line from page 1. The `right` and `bottom` points are included in the line.
///
/// ZUN bug: Will raise a General Protection Fault if it ever writes to the
/// topmost byte of VRAM, corresponding to the pixel coordinates from (0, 0) to
/// (0, 7) inclusive. Thanks to an off-by-one error, this also happens for any
/// lines ending at ((RES_X - 1), 0). (Here, such writes are silently dropped.)
pub fn graph_r_line_unput(left: screen_x_t, top: vram_y_t, right: screen_x_t, bottom: vram_y_t) {
    unsafe {
        graph_r_unput = true;
        graph_r_line(left, top, right, bottom, V_WHITE);
        graph_r_unput = false;
    }
}

/// Draws a line with an arbitrary angle and an arbitrary 16-pixel pattern
/// between the two points.
pub fn graph_r_line_patterned(
    left: screen_x_t,
    top: vram_y_t,
    right: screen_x_t,
    bottom: vram_y_t,
    col: vc2,
    pattern: dots16_t,
) {
    unsafe {
        graph_r_pattern = pattern;
        graph_r_line(left, top, right, bottom, col);
        graph_r_pattern = 0x80;
    }
}

/// `lerp(m, x)`
fn lerp(m: i16, x: i16) -> i16 {
    ((m as f32) * (x as f32)) as i16
}

fn unput32_at(vram_offset: vram_offset_t) {
    graph_accesspage_func(1);
    let page1 = vram_snap_planar32(vram_offset);
    graph_accesspage_func(0);
    vram_put_planar32(vram_offset, &page1);
}

/// Draws a line with an arbitrary angle between the two points.
pub fn graph_r_line(
    mut left: screen_x_t,
    mut top: vram_y_t,
    mut right: screen_x_t,
    mut bottom: vram_y_t,
    col: vc2,
) {
    unsafe {
        if !graph_r_unput && left == right {
            graph_r_vline(left, top, bottom, col);
            return;
        }
        if !graph_r_unput && top == bottom {
            graph_r_hline(left, right, top, col);
            return;
        }
        if left > right {
            core::mem::swap(&mut left, &mut right);
            core::mem::swap(&mut top, &mut bottom);
        }

        // Clipping with ZUN's inaccurate integer-slope lerps. (A division by
        // zero, which would crash the original, ends the function here.)
        macro_rules! div_or_return {
            ($a:expr, $b:expr) => {{
                let d: i16 = $b;
                if d == 0 {
                    return;
                }
                ($a).wrapping_div(d)
            }};
        }

        // clip_lerp_min(left, right, top, (bottom - top), 0)
        if left < 0 {
            if right < 0 {
                return;
            }
            let slope = div_or_return!(bottom.wrapping_sub(top), right.wrapping_sub(left));
            top = top.wrapping_add(lerp(slope, 0i16.wrapping_sub(left)));
            left = 0;
        }
        // clip_lerp_max(left, right, bottom, (bottom - top), RES_X - 1)
        if right > RES_X - 1 {
            if left > RES_X - 1 {
                return;
            }
            let slope = div_or_return!(bottom.wrapping_sub(top), right.wrapping_sub(left));
            bottom = bottom.wrapping_sub(lerp(slope, right - (RES_X - 1)));
            right = RES_X - 1;
        }
        // clip_lerp_min(top, bottom, left, (right - left), 0)
        if top < 0 {
            if bottom < 0 {
                return;
            }
            let slope = div_or_return!(right.wrapping_sub(left), bottom.wrapping_sub(top));
            left = left.wrapping_add(lerp(slope, 0i16.wrapping_sub(top)));
            top = 0;
        }
        // clip_lerp_max(top, bottom, right, (right - left), RES_Y - 1)
        if bottom > RES_Y - 1 {
            if top > RES_Y - 1 {
                return;
            }
            let slope = div_or_return!(right.wrapping_sub(left), bottom.wrapping_sub(top));
            right = right.wrapping_sub(lerp(slope, bottom - (RES_Y - 1)));
            bottom = RES_Y - 1;
        }

        // This division is safe at this point. (Unless unput; see above.)
        if bottom < 0 {
            let slope_y = div_or_return!(right.wrapping_sub(left), bottom.wrapping_sub(top));
            right = right.wrapping_add(lerp(slope_y, 0i16.wrapping_sub(bottom)));
            bottom = 0;
        }
        if top > RES_Y - 1 {
            let slope_y = div_or_return!(right.wrapping_sub(left), bottom.wrapping_sub(top));
            left = left.wrapping_sub(lerp(slope_y, top - (RES_Y - 1)));
            top = RES_Y - 1;
        }
        graph_r_last_line_end.x = right;
        graph_r_last_line_end.y = bottom;
        let mut x_cur: screen_x_t = left;
        let mut y_cur: vram_y_t = top;
        let y_direction: i16 = if top < bottom { 1 } else { -1 };
        let w: pixel_t = right.wrapping_sub(left);
        let h: pixel_t = bottom.wrapping_sub(top).wrapping_mul(y_direction);
        let mut pixels: dots16_t = 0;
        let mut x_vram: vram_x_t = x_cur >> BYTE_BITS;
        let mut y_vram: vram_y_t = y_cur;

        if !graph_r_unput {
            grcg_setcolor_rmw(col);
        }

        let x_major = w > h;
        let (step_len, plotted_len) = if x_major { (w, h) } else { (h, w) };
        let mut error: i16 = step_len >> 1;
        let mut i: i16 = 0;
        while i <= step_len {
            // Advanced past the VRAM cursor?
            if (x_cur >> 3) != x_vram || y_vram != y_cur {
                let mut vram_offset: vram_offset_t =
                    y_vram.wrapping_mul(ROW_SIZE as i16).wrapping_add(x_vram);
                if !graph_r_unput {
                    grcg_put16(vram_offset, pixels);
                    pixels = 0;
                } else {
                    // ZUN bug: Getting here with a `vram_offset` of 0x0000
                    // will cause a 4-byte write starting at 0xFFFF, which
                    // raises a General Protection Fault on real hardware.
                    vram_offset = vram_offset.wrapping_sub(1);
                    unput32_at(vram_offset);
                }
                y_vram = y_cur;
                x_vram = x_cur >> BYTE_BITS;
            }
            let n = x_cur & BYTE_MASK;
            pixels |= shr16(graph_r_pattern, n);
            pixels |= shl16(graph_r_pattern, 16 - n);
            error = error.wrapping_sub(plotted_len);
            if x_major {
                x_cur = x_cur.wrapping_add(1);
            } else {
                y_cur = y_cur.wrapping_add(y_direction);
            }
            if error < 0 {
                error = error.wrapping_add(step_len);
                if x_major {
                    y_cur = y_cur.wrapping_add(y_direction);
                } else {
                    x_cur = x_cur.wrapping_add(1);
                }
            }
            i += 1;
        }

        if graph_r_unput {
            // ZUN bug: Off-by-one error, as `x_cur` and `y_cur` are one past
            // the intended right / bottom coordinates after the plot loop.
            let vram_offset = vram_offset_shift(x_cur, y_cur).wrapping_sub(1);
            unput32_at(vram_offset);
        } else {
            grcg_off_func();
        }
    }
}

pub fn z_grcg_boxfill(
    mut left: screen_x_t,
    mut top: vram_y_t,
    mut right: screen_x_t,
    mut bottom: vram_y_t,
    col: vc2,
) {
    fix_order(&mut left, &mut right);
    fix_order(&mut top, &mut bottom);
    if !clip_x(&mut left, &mut right) || !clip_y(&mut top, &mut bottom) {
        return;
    }

    grcg_setcolor_rmw(col);
    let mut vram_row: vram_offset_t = vram_offset_mulshift(left, top);
    let mut y = top;
    while y <= bottom {
        let full_bytes_to_put: i16 = (right >> BYTE_BITS) - (left >> BYTE_BITS);
        let left_pixels: u8 = 0xFFu8 >> (left & BYTE_MASK);
        let right_pixels: u8 = (0xFFu16 << (BYTE_MASK - (right & BYTE_MASK))) as u8;

        if full_bytes_to_put == 0 {
            grcg_put8(vram_row, left_pixels & right_pixels);
        } else {
            grcg_put8(vram_row, left_pixels);
            let mut x: i16 = 1;
            while x < full_bytes_to_put {
                grcg_put8(vram_row.wrapping_add(x), 0xFF);
                x += 1;
            }
            grcg_put8(vram_row.wrapping_add(full_bytes_to_put), right_pixels);
        }
        vram_row = vram_row.wrapping_add(ROW_SIZE as i16);
        y += 1;
    }
    grcg_off_func();
}

/// Draws the outline of a rectangle.
pub fn graph_r_box(left: screen_x_t, top: vram_y_t, right: screen_x_t, bottom: vram_y_t, col: vc2) {
    graph_r_hline(left, right, top, col);
    graph_r_vline(left, top, bottom, col);
    graph_r_vline(right, top, bottom, col);
    graph_r_hline(left, right, bottom, col);
}

// Text
// ----

#[inline]
fn fx_weight_from(col_and_fx: i16) -> i16 {
    (col_and_fx / 0x10) % 4
}

#[inline]
fn fx_spacing_from(col_and_fx: i16) -> pixel_t {
    (col_and_fx / 0x40) % 8
}

/// Width of the given NUL-terminated (or slice-terminated) Shift-JIS string.
pub fn text_extent_fx(col_and_fx: i16, str_: &[shiftjis_t]) -> pixel_t {
    let mut ret: pixel_t = 0;
    let spacing = fx_spacing_from(col_and_fx);
    let mut i = 0;
    while i < str_.len() && str_[i] != 0 {
        let b = str_[i];
        if (0x81..=0x9F).contains(&b) || (0xE0..=0xFC).contains(&b) {
            // ZUN bug: the codepoint is built from the lead byte twice.
            let codepoint: u16 = ((b as u16) << 8).wrapping_add(b as u16);
            i += 2;
            if codepoint < 0x8540 {
                ret += GLYPH_FULL_W;
            } else if codepoint > 0x869E {
                ret += GLYPH_FULL_W;
            } else {
                ret += GLYPH_HALF_W;
            }
        } else {
            ret += GLYPH_HALF_W;
            i += 1;
        }
        ret += spacing;
    }
    ret - spacing
}

// Text
// ----

// Shared parts from all graph_putsa_fx() implementations (grppsafx.cpp)

/// `apply_weight()`
fn apply_weight(row_in: u16, weight: i16) -> u16 {
    fn glyph_double(row: &mut u16, tmp: &mut u16) {
        *tmp = *row;
        *row |= (*tmp).wrapping_shl(1);
    }
    let mut row_out = row_in;
    let mut row_tmp: u16 = 0;
    match weight {
        WEIGHT_HEAVY => glyph_double(&mut row_out, &mut row_tmp),
        WEIGHT_BLACK | WEIGHT_BOLD => {
            if weight == WEIGHT_BLACK {
                glyph_double(&mut row_out, &mut row_tmp);
            }
            glyph_double(&mut row_out, &mut row_tmp);
            row_tmp ^= row_out;
            row_out &= !(row_tmp.wrapping_shl(1));
        }
        _ => {}
    }
    row_out
}

/// Puts the given NUL-terminated (or slice-terminated) Shift-JIS `str_` onto
/// the graphics RAM at the given position, with the given graphics color and
/// effect.
///
/// ZUN bug: The left shifts and additions in `apply_weight()` can generate new
/// dots to the left of the glyph, which are cut off. A bold glyph can (and with
/// FX_WEIGHT_BLACK, actually does) extend into the VRAM byte to the left of the
/// calculated offset.
pub fn graph_putsa_fx(left: screen_x_t, top: vram_y_t, col_and_fx: i16, str_: &[shiftjis_t]) {
    let mut x: screen_x_t = left;
    let weight = fx_weight_from(col_and_fx);
    let spacing = fx_spacing_from(col_and_fx);
    let clear_bg = (col_and_fx & FX_CLEAR_BG) != 0;
    let underline = (col_and_fx & FX_UNDERLINE) != 0;
    let reverse = (col_and_fx & FX_REVERSE) != 0;

    if clear_bg {
        let w = text_extent_fx(col_and_fx, str_);
        if underline {
            z_grcg_boxfill(x, top, x + w - 1, top + GLYPH_H + 1, 0);
            graph_r_hline(x, x + w - 1, top + GLYPH_H + 1, V_WHITE);
        } else {
            z_grcg_boxfill(x, top, x + w - 1, top + GLYPH_H - 1, 0);
        }
    } else if underline {
        let w = text_extent_fx(col_and_fx, str_);
        graph_r_hline(x, x + w - 1, top + GLYPH_H + 1, V_WHITE);
    }

    grcg_setcolor_rmw(col_and_fx as vc2);
    outportb(0x68, 0xB); // CG ROM dot access

    let mut p: usize = 0;
    while p < str_.len() && str_[p] != 0 {
        let mut vram_offset: vram_offset_t = vram_offset_muldiv(x, top);
        let first_bit: i16 = x.rem_euclid(BYTE_DOTS);

        // get_glyph()
        let b0 = str_[p];
        let b1 = if p + 1 < str_.len() { str_[p + 1] } else { 0 };
        let codepoint: jis_t;
        if ismbblead(b0) {
            codepoint = mbcjmstojis(((b0 as u16) << 8) + b1 as u16);
            p += 2;
        } else if ismbbkana(b0) {
            codepoint = b0 as u16 + 0x2980;
            p += 1;
        } else if isgraph(b0) {
            codepoint = b0 as u16 + 0x2900;
            p += 1;
        } else {
            // TH03's win messages rely on control characters being filtered
            // to halfwidth spaces here.
            codepoint = 0x2B21;
            p += 1;
        }

        // ZUN landmine: This still gets executed if _mbcjmstojis() returned
        // 0x0000 for an illegal Shift-JIS codepoint. In that case, the
        // codepoint calculation overflows to 0xE0, which reliably returns the
        // `=` from NEC's single-byte JIS X 0201 extensions.
        outportb(0xA1, (codepoint & 0xFF) as u8);
        outportb(0xA3, ((codepoint >> 8) as u8).wrapping_sub(0x20));
        let mut glyph = [0u16; GLYPH_H as usize];
        let fullwidth: bool;
        if (0x2921..=0x2B7E).contains(&codepoint) {
            if left_ok(x, GLYPH_HALF_W) {
                for line in 0..(GLYPH_H as usize) {
                    outportb(0xA5, line as u8 | 0x20);
                    glyph[line] = (inportb(0xA9) as u16) << 8;
                }
                fullwidth = false;
            } else {
                break;
            }
        } else if left_ok(x, GLYPH_FULL_W) {
            for line in 0..(GLYPH_H as usize) {
                outportb(0xA5, line as u8 | 0x20);
                glyph[line] = (inportb(0xA9) as u16) << 8;
                outportb(0xA5, line as u8);
                glyph[line] += inportb(0xA9) as u16;
            }
            fullwidth = true;
        } else {
            break;
        }

        for line in 0..(GLYPH_H as usize) {
            let mut glyph_row = apply_weight(glyph[line], weight);
            if reverse {
                glyph_row ^= if fullwidth { 0xFFFF } else { 0xFF00 };
            }
            // put_row_and_advance()
            if first_bit != 0 {
                grcg_put8(vram_offset, (glyph_row >> (first_bit + BYTE_DOTS)) as u8);
                grcg_put8(vram_offset.wrapping_add(1), (glyph_row >> first_bit) as u8);
                grcg_put8(vram_offset.wrapping_add(2), (glyph_row << (BYTE_DOTS - first_bit)) as u8);
            } else {
                grcg_put8(vram_offset, (glyph_row >> BYTE_DOTS) as u8);
                grcg_put8(vram_offset.wrapping_add(1), glyph_row as u8);
            }
            vram_offset = vram_offset.wrapping_add(ROW_SIZE as i16);
        }

        // advance_left()
        if fullwidth {
            x += GLYPH_HALF_W;
        }
        x += spacing + GLYPH_HALF_W;
    }

    outportb(0x68, 0xA); // CG ROM code access
    grcg_off_func();
}

#[inline]
fn left_ok(x: screen_x_t, glyph_w: i16) -> bool {
    x <= (RES_X - glyph_w)
}

// Blitting
// --------

/// Copies the given rectangle on the current from
///     (⌊left/8⌋*8, top)
/// to
///     (⌊left/8⌋*8 + ⌊(right-left)/8⌋*8, bottom)
/// from the VRAM page that was previously set as the accessed one via a call
/// to `graph_accesspage_func()` to the same position on the opposite page.
pub fn graph_copy_byterect_from_accessed_page_to_other(
    left: screen_x_t,
    top: vram_y_t,
    right: screen_x_t,
    bottom: vram_y_t,
) {
    let w = ((right - left) / BYTE_DOTS) as usize;
    let h = bottom - top;
    let accessed = unsafe { page_accessed };
    let page_front: i16 = (accessed as i16) ^ 1;
    let mut off = vram_offset_divmul(left, top) as usize;
    let mut row: pixel_t = 0;
    while row < h {
        let tmp = row_snap(off, w);
        graph_accesspage(page_front);
        row_put(off, &tmp);
        graph_accesspage(accessed as i16);
        off += ROW_SIZE;
        row += 1;
    }
}

/// Moves the given source rectangle from
///     (⌊left/8⌋*8, top)
/// on the `src` page to
///     (⌊left/8⌋*8 + ⌊(right-left)/8⌋*8, bottom)
/// on the `dst` page. Already assumes `src` to be the currently accessed page,
/// and returns with the accessed page equal to the one set by the last call to
/// `graph_accesspage_func()`.
pub fn graph_move_byterect_interpage(
    src_left: screen_x_t,
    src_top: vram_y_t,
    src_right: screen_x_t,
    src_bottom: vram_y_t,
    dst_left: screen_x_t,
    dst_top: vram_y_t,
    src: i16,
    dst: i16,
) {
    let w = ((src_right - src_left) / BYTE_DOTS) as usize;
    let h = src_bottom - src_top;
    let mut src_off = vram_offset_divmul(src_left, src_top) as usize;
    let mut dst_off = vram_offset_divmul(dst_left, dst_top) as usize;
    let mut row: pixel_t = 0;
    while row < h {
        let tmp = row_snap(src_off, w);
        graph_accesspage(dst);
        row_put(dst_off, &tmp);
        graph_accesspage(src);
        src_off += ROW_SIZE;
        dst_off += ROW_SIZE;
        row += 1;
    }
    graph_accesspage(unsafe { page_accessed } as i16);
}

// Resident palette
// ----------------

fn respal_bytes() -> Option<Vec<u8>> {
    resdata_exist(RESPAL_ID).filter(|b| b.len() >= 48)
}

/// Copies the resident palette to `z_Palettes` and sets all hardware colors.
/// Returns 0 on success, 1 on failure.
pub fn z_respal_get_show() -> i16 {
    match respal_bytes() {
        Some(b) => {
            for i in 0..COLOR_COUNT {
                z_palette_set_show(i as vc2, b[i * 3] as i8 as i16, b[i * 3 + 1] as i8 as i16, b[i * 3 + 2] as i8 as i16);
            }
            0
        }
        None => 1,
    }
}

/// Copies `z_Palettes` to the resident palette. Returns 0 on success, 1 on
/// failure (there is no resident palette).
pub fn z_respal_set() -> i16 {
    if respal_bytes().is_none() {
        return 1;
    }
    let mut b = Vec::with_capacity(48);
    unsafe {
        for i in 0..COLOR_COUNT {
            b.extend_from_slice(&[z_Palettes[i].r as u8, z_Palettes[i].g as u8, z_Palettes[i].b as u8]);
        }
    }
    resdata_store(RESPAL_ID, &b);
    0
}
