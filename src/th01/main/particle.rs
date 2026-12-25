//! Port of th01/main/particle.cpp
//!
//! The original writes one element past its static arrays. That changes what
//! ends up on screen, so the accessors below redirect index PARTICLE_COUNT to
//! whatever follows the array in the original's declaration order.

use crate::libs::master_lib::grcg::{grcg_pset, grcg_setcolor};
use crate::libs::master_lib::random::irand;
use crate::pc98::*;
use crate::th01::hardware::egcrect::egc_copy_rect_1_to_0_16;
use crate::th01::hardware::grcg::grcg_setmode;
use crate::th01::math::overlap::overlap_xyxy_lrtb_le_ge;
use crate::th01::math::subpixel::{subpixel_t, to_sp, TO_PIXEL, TO_SP};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum particle_origin_t {
    PO_TOP = 0,
    PO_TOP_RIGHT = 1,
    PO_RIGHT = 2,
    PO_BOTTOM_RIGHT = 3,
    PO_BOTTOM = 4,
    PO_BOTTOM_LEFT = 5,
    PO_LEFT = 6,
    PO_TOP_LEFT = 7,
    PO_INITIALIZE = 255, // (renders nothing)
}
pub use particle_origin_t::*;

const PARTICLE_COUNT: usize = 40;

/// The function's `static` variables, in declaration order.
struct particles_t {
    spawn_interval: i16,
    velocity_base_max: pixel_t,
    x: [subpixel_t; PARTICLE_COUNT],
    y: [subpixel_t; PARTICLE_COUNT],
    velocity_x: [subpixel_t; PARTICLE_COUNT],
    velocity_y: [subpixel_t; PARTICLE_COUNT],
    alive: [bool; PARTICLE_COUNT],
    velocity_base: [u8; PARTICLE_COUNT],
    spawn_cycle: u8,
}

static mut particles: particles_t = particles_t {
    spawn_interval: 0,
    velocity_base_max: 0,
    x: [0; PARTICLE_COUNT],
    y: [0; PARTICLE_COUNT],
    velocity_x: [0; PARTICLE_COUNT],
    velocity_y: [0; PARTICLE_COUNT],
    alive: [false; PARTICLE_COUNT],
    velocity_base: [0; PARTICLE_COUNT],
    spawn_cycle: 0,
};

impl particles_t {
    fn set_x(&mut self, i: usize, v: subpixel_t) {
        match i.checked_sub(PARTICLE_COUNT) {
            None => self.x[i] = v,
            Some(over) => self.y[over] = v,
        }
    }

    fn set_y(&mut self, i: usize, v: subpixel_t) {
        match i.checked_sub(PARTICLE_COUNT) {
            None => self.y[i] = v,
            Some(over) => self.velocity_x[over] = v,
        }
    }

    fn set_velocity_x(&mut self, i: usize, v: subpixel_t) {
        match i.checked_sub(PARTICLE_COUNT) {
            None => self.velocity_x[i] = v,
            Some(over) => self.velocity_y[over] = v,
        }
    }

    fn set_velocity_y(&mut self, i: usize, v: subpixel_t) {
        match i.checked_sub(PARTICLE_COUNT) {
            None => self.velocity_y[i] = v,
            // A 16-bit write across two 1-byte flags
            Some(over) => {
                let [low, high] = v.to_le_bytes();
                self.alive[over] = low != 0;
                self.alive[over + 1] = high != 0;
            }
        }
    }

    fn is_alive(&self, i: usize) -> bool {
        match i.checked_sub(PARTICLE_COUNT) {
            None => self.alive[i],
            Some(over) => self.velocity_base[over] != 0,
        }
    }

    fn set_alive(&mut self, i: usize) {
        match i.checked_sub(PARTICLE_COUNT) {
            None => self.alive[i] = true,
            Some(over) => self.velocity_base[over] = 1,
        }
    }

    // [velocity_base[PARTICLE_COUNT]] is [spawn_cycle].
    fn set_velocity_base(&mut self, i: usize, v: u8) {
        if i < PARTICLE_COUNT {
            self.velocity_base[i] = v;
        } else {
            self.spawn_cycle = v;
        }
    }

    fn get_velocity_base(&self, i: usize) -> i16 {
        if i < PARTICLE_COUNT {
            self.velocity_base[i] as i16
        } else {
            self.spawn_cycle as i16
        }
    }

    fn spawn(&mut self, i: usize, origin: particle_origin_t) {
        self.set_alive(i);
        let base = ((irand() % self.velocity_base_max) + 1) as u8;
        self.set_velocity_base(i, base);
        if (i % 2) == 0 {
            match origin {
                PO_TOP | PO_TOP_RIGHT | PO_TOP_LEFT => {
                    self.set_x(i, TO_SP(irand() % RES_X));
                    self.set_y(i, to_sp(0.0));
                }
                PO_BOTTOM_RIGHT | PO_BOTTOM | PO_BOTTOM_LEFT => {
                    self.set_x(i, TO_SP(irand() % RES_X));
                    self.set_y(i, to_sp(RES_Y as f32 - 1.0));
                }
                PO_RIGHT | PO_LEFT => {
                    let x = if origin == PO_RIGHT { to_sp(RES_X as f32 - 1.0) } else { 0 };
                    self.set_x(i, x);
                    self.set_y(i, TO_SP(irand() % RES_Y));
                }
                PO_INITIALIZE => {}
            }
        } else {
            match origin {
                PO_TOP_RIGHT | PO_RIGHT | PO_BOTTOM_RIGHT => {
                    self.set_x(i, to_sp(RES_X as f32 - 1.0));
                    self.set_y(i, TO_SP(irand() % RES_Y));
                }
                PO_BOTTOM_LEFT | PO_LEFT | PO_TOP_LEFT => {
                    self.set_x(i, to_sp(0.0));
                    self.set_y(i, TO_SP(irand() % RES_Y));
                }
                PO_TOP | PO_BOTTOM => {
                    self.set_x(i, TO_SP(irand() % RES_X));
                    let y = if origin == PO_TOP { 0 } else { to_sp(RES_Y as f32 - 1.0) };
                    self.set_y(i, y);
                }
                PO_INITIALIZE => {}
            }
        }

        // Due to the SoA layout, setting [velocity_y[PARTICLE_COUNT]] will
        // overwrite [alive[0]] and [alive[1]].
        let v = self.get_velocity_base(i);
        match origin {
            PO_TOP => {
                self.set_velocity_y(i, TO_SP(v));
                self.set_velocity_x(i, to_sp(0.0));
            }
            PO_TOP_RIGHT => {
                self.set_velocity_x(i, -(v * to_sp(0.8125)));
                self.set_velocity_y(i, v * to_sp(0.5));
            }
            PO_RIGHT => {
                self.set_velocity_x(i, TO_SP(-v));
                self.set_velocity_y(i, to_sp(0.0));
            }
            PO_BOTTOM_RIGHT => {
                self.set_velocity_x(i, -(v * to_sp(0.8125)));
                self.set_velocity_y(i, -v * to_sp(0.5));
            }
            PO_BOTTOM => {
                self.set_velocity_y(i, TO_SP(-v));
                self.set_velocity_x(i, to_sp(0.0));
            }
            PO_BOTTOM_LEFT => {
                self.set_velocity_x(i, v * to_sp(0.8125));
                self.set_velocity_y(i, -v * to_sp(0.5));
            }
            PO_LEFT => {
                self.set_velocity_x(i, TO_SP(v));
                self.set_velocity_y(i, to_sp(0.0));
            }
            PO_TOP_LEFT => {
                self.set_velocity_x(i, v * to_sp(0.8125));
                self.set_velocity_y(i, v * to_sp(0.5));
            }
            PO_INITIALIZE => {}
        }
    }
}

/// Runs a frame of the particle system, with new particles spawning from a
/// random position on the `origin` edge(s) and flying into the opposite
/// direction. Must be called with `origin` == PO_INITIALIZE first!
pub fn particles_unput_update_render(origin: particle_origin_t, col: vc2) {
    let p = unsafe { &mut particles };

    if origin == PO_INITIALIZE {
        p.alive = [false; PARTICLE_COUNT];
        p.spawn_interval = 2;
        p.velocity_base_max = 10;
        return;
    }

    // Spawn

    // ZUN bug: Should rather be done after spawning? Doing it here results in
    // the particle at slot 0 not being written on the first cycle. It also...
    p.spawn_cycle = p.spawn_cycle.wrapping_add(1);

    // ... turns the usage of > instead of >= into an off-by-one error...
    if (p.spawn_cycle as i16) > (p.spawn_interval * PARTICLE_COUNT as i16) {
        p.spawn_cycle = 0;
    }
    // ... which leads to this code still being run if [spawn_cycle] is
    // ([spawn_interval] * PARTICLE_COUNT), ...
    if (p.spawn_cycle as i16) % p.spawn_interval == 0 {
        // ...and to [i] == PARTICLE_COUNT setting the stage for out-of-bounds
        // structure accesses.
        let i = ((p.spawn_cycle as i16) / p.spawn_interval) as usize;
        if !p.is_alive(i) {
            p.spawn(i, origin);
        }
    }

    // Unput/Update
    for i in 0..PARTICLE_COUNT {
        if !p.alive[i] {
            continue;
        }
        egc_copy_rect_1_to_0_16(TO_PIXEL(p.x[i]), TO_PIXEL(p.y[i]), 8, 1);
        p.x[i] = p.x[i].wrapping_add(p.velocity_x[i]);
        p.y[i] = p.y[i].wrapping_add(p.velocity_y[i]);

        if !overlap_xyxy_lrtb_le_ge(
            p.x[i],
            p.y[i],
            0,
            0,
            to_sp((RES_X - 1) as f32),
            to_sp((RES_Y - 1) as f32),
        ) {
            p.alive[i] = false;
        }
    }

    // Render
    grcg_setcolor(GC_RMW, col as i16);
    for i in 0..PARTICLE_COUNT {
        if !p.alive[i] {
            continue;
        }
        grcg_pset(TO_PIXEL(p.x[i]), TO_PIXEL(p.y[i]));
    }
    grcg_setmode(0);
}
