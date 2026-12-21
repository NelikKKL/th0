//! Port of th01/hardware/vplanset.cpp
//!
//! The original fills the `VRAM_PLANE_*` far pointers declared in planar.h.
//! In the port, VRAM is accessed through functions in `planar.rs`, so there
//! is nothing to initialize.

pub fn vram_planes_set() {}
