//! Port of th01/formats/grz.cpp and grz.h
//!
//! Run-length encoded, 16-color + alpha, 640×400 image format.
//!
//! In contrast to .GRF, .GRX decouples the RLE command stream from the pixel
//! data. This allows either multiple pixel streams (in Planar<dots8_t*>
//! format) to be used with the same RLE stream, or the RLE stream to be used
//! on its own for a monochrome byte-aligned pattern.

use crate::libs::master_lib::file::*;
use crate::pc98::*;
use crate::planar::*;
use crate::th01::hardware::graph::{grcg_off_func, grcg_setcolor_rmw};

// Static arrays
pub const GRX_COUNT: usize = 16;
pub const PLANAR_STREAM_PER_GRX_COUNT: usize = 16;

// File format limit
pub const GRZ_IMAGE_COUNT: usize = 16;

pub const HGRZ_MAGIC: &[u8; 4] = b"HGRZ";
pub const HGRX_MAGIC: &[u8; 4] = b"HGRX";

/// On-disk sizes of `grz_header_t` and `grx_header_t`
const GRZ_HEADER_SIZE: usize = 4 + 1 + 3 + 4 * GRZ_IMAGE_COUNT + 4 + 20;
const GRX_HEADER_SIZE: usize = 4 + 1 + 3 + 2 + 2 + 4 + 48;
const GRZ_OFFSETS_OFFSET: usize = 8;

// RLE stream format
/// Puts the next byte from the pixel data source. No parameters.
pub const GC_PUT: u8 = 0;
/// Followed by:
/// * a u8 with the length of this run in 8-dot units
/// * a u8 with the command to use for all runs (0 = put, everything else =
///   skip)
pub const GC_RUN: u8 = 1;

static mut planar_stream_id: i8 = 0;
static mut grx_col: svc_t = 0;

const NO_STREAM: Option<Vec<u8>> = None;
const NO_STREAMS: [Option<Vec<u8>>; PLANAR_STREAM_PER_GRX_COUNT] = [NO_STREAM; PLANAR_STREAM_PER_GRX_COUNT];

pub static mut rle_streams: [Option<Vec<u8>>; GRX_COUNT] = [NO_STREAM; GRX_COUNT];
pub static mut planar_streams: [[Option<Vec<dots8_t>>; PLANAR_STREAM_PER_GRX_COUNT]; GRX_COUNT] =
    [NO_STREAMS; GRX_COUNT];
pub static mut planar_stream_count: [u8; GRX_COUNT] = [0; GRX_COUNT];

/// Displays the planar stream with the given number of the image loaded into
/// the given GRX `slot`.
pub fn grx_put_stream(slot: u16, planar_stream: i16) {
    unsafe {
        if (planar_stream_count[slot as usize] as i16) > planar_stream {
            planar_stream_id = planar_stream as i8;
            grx_put(slot);
            planar_stream_id = 0;
        }
    }
}

/// Renders only the RLE stream in the given `col` via the GRCG, using a 0xFF
/// pattern for every 8 dots to be displayed.
pub fn grx_put_col(slot: u16, col: vc_t) {
    unsafe {
        grx_col = (col as i8).wrapping_add(1);
        grx_put(slot);
        grx_col = 0;
    }
}

/// Equivalent to `grx_put_stream(slot, 0)`.
pub fn grx_put(slot: u16) {
    unsafe {
        let Some(rle_all) = rle_streams[slot as usize].as_ref() else {
            return;
        };
        let planar_all: &[u8] = planar_streams[slot as usize][planar_stream_id as usize]
            .as_deref()
            .unwrap_or(&[]);
        let mut rle_pos: usize = 0;
        let mut planar_pos: usize = 0;
        // Reads past the end of a stream yield 0, instead of whatever
        // happens to be in memory behind it.
        let mut rle = || -> u8 {
            let b = rle_all.get(rle_pos).copied().unwrap_or(0);
            rle_pos += 1;
            b
        };
        let mut planar = || -> u8 {
            let b = planar_all.get(planar_pos).copied().unwrap_or(0);
            planar_pos += 1;
            b
        };

        // `put(vram_offset, vram_offset_last, planar)`
        let put = |vram_offset: u16, planar: &mut dyn FnMut() -> u8| {
            let o = vram_offset as vram_offset_t;
            if grx_col == 0 {
                vram_chunk_put8(PL_B, o, planar());
                vram_chunk_put8(PL_R, o, planar());
                vram_chunk_put8(PL_G, o, planar());
                vram_chunk_put8(PL_E, o, planar());
            } else {
                vram_chunk_put8(PL_B, o, 0xFF);
            }
        };

        if grx_col != 0 {
            grcg_setcolor_rmw((grx_col - 1) as i16 as u16);
        }
        let mut vram_offset: uvram_offset_t = 0;
        while vram_offset < PLANE_SIZE as u16 {
            // Effectively the same algorithm as used for .GRF files, except
            // for
            // • the fixed RLE run command byte, and
            // • adding another wasteful byte to define whether a run should
            //   put actually the next bytes from the planar stream, or just
            //   skip over them.
            let mut command: u8 = rle();
            if command == GC_RUN {
                let mut runs: u8 = rle();
                if runs != 0 {
                    command = rle();
                    while runs != 0 {
                        runs -= 1;
                        if command == GC_PUT {
                            put(vram_offset, &mut planar);
                            vram_offset = vram_offset.wrapping_add(1);
                        } else {
                            vram_offset = vram_offset.wrapping_add(1);
                        }
                    }
                }
            }
            // Yes, in case we just did a putting GC_RUN, we are in fact
            // putting one more byte!
            if command == GC_PUT {
                put(vram_offset, &mut planar);
            }
            vram_offset = vram_offset.wrapping_add(1);
        }
        if grx_col != 0 {
            grcg_off_func();
        }
    }
}

// Loading and freeing
// -------------------

struct GrxHeader {
    planar_stream_count: u8,
    rle_stream_size: u16,
    planar_stream_size: u16,
}

/// `grx_header_read()`: returns `None` after closing the file on failure.
fn grx_header_read(slot: u16) -> Option<GrxHeader> {
    let mut b = [0u8; GRX_HEADER_SIZE];
    file_read(&mut b);
    if &b[0..4] != HGRX_MAGIC || b[4] < 1 {
        file_close();
        return None;
    }
    unsafe { planar_stream_count[slot as usize] = b[4] };
    Some(GrxHeader {
        planar_stream_count: b[4],
        rle_stream_size: u16::from_le_bytes([b[8], b[9]]),
        planar_stream_size: u16::from_le_bytes([b[10], b[11]]),
    })
}

/// Reads the RLE stream and (optionally) the planar streams from the current
/// position of the file. Returns 0.
fn grx_read_streams(slot: u16, h: &GrxHeader, planar: bool) {
    unsafe {
        let s = slot as usize;
        if rle_streams[s].is_some() {
            grx_free(slot);
        }
        let mut rle = vec![0u8; h.rle_stream_size as usize];
        if planar {
            for i in 0..(h.planar_stream_count as usize).min(PLANAR_STREAM_PER_GRX_COUNT) {
                if planar_streams[s][i].is_some() {
                    grx_free(slot);
                }
            }
        }
        file_read(&mut rle);
        rle_streams[s] = Some(rle);
        if planar {
            for i in 0..(h.planar_stream_count as usize).min(PLANAR_STREAM_PER_GRX_COUNT) {
                let mut d = vec![0u8; h.planar_stream_size as usize];
                file_read(&mut d);
                planar_streams[s][i] = Some(d);
            }
        }
    }
}

/// Loads the given .GRX file, with all of its planar streams. Frees any
/// previously loaded image in the `slot`. Returns 0 on success or 1 on
/// failure.
pub fn grx_load(slot: u16, fn_: &str) -> i16 {
    if !file_ropen(fn_) {
        return 1;
    }
    let Some(h) = grx_header_read(slot) else {
        return 1;
    };
    grx_read_streams(slot, &h, true);
    file_close();
    0
}

/// Loads only the RLE stream of the given .GRX file.
pub fn grx_load_noplanar(slot: u16, fn_: &str) -> i16 {
    if !file_ropen(fn_) {
        return 1;
    }
    let Some(h) = grx_header_read(slot) else {
        return 1;
    };
    grx_read_streams(slot, &h, false);
    file_close();
    0
}

/// Frees both the RLE and any planar streams in the given GRX `slot`.
pub fn grx_free(slot: u16) {
    unsafe {
        let s = slot as usize;
        rle_streams[s] = None;
        for i in 0..PLANAR_STREAM_PER_GRX_COUNT {
            planar_streams[s][i] = None;
        }
    }
}

/// Loads the `n`th GRX image, with all of its planar streams, from a .GRZ
/// file.
pub fn grz_load_single(slot: u16, fn_: &str, n: i16) -> i16 {
    if !file_ropen(fn_) {
        return 1;
    }
    let mut hdr = [0u8; GRZ_HEADER_SIZE];
    file_read(&mut hdr);
    if &hdr[0..4] != HGRZ_MAGIC {
        file_close();
        return 1;
    }

    let image_count = hdr[4];
    if (image_count as i16) > n {
        // TODO: Srsly?
        let i = GRZ_OFFSETS_OFFSET + (n.max(0) as usize) * 4;
        let offset = i32::from_le_bytes([hdr[i], hdr[i + 1], hdr[i + 2], hdr[i + 3]]);
        file_seek(offset, SEEK_SET);

        let Some(h) = grx_header_read(slot) else {
            return 1;
        };
        grx_read_streams(slot, &h, true);
    }
    file_close();
    0
}
