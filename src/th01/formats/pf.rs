//! Port of th01/formats/pf.cpp and pf.hpp (+ game/pf.h)
//!
//! Broken C++ reimplementation of master.lib's PAR packfile format, including
//! the modifications for TH01.
//!
//! Differences to the original:
//!  * The archive is read into memory once, in `arc_load()`.
//!  * `arc_file_load()` of a file that isn't in the archive logs an error and
//!    loads an empty file instead of reading out of bounds.
//!  * The decompressor's output `Vec` may grow past `orgsize` like the
//!    original's overflowing writes (see the "landmine" comments), but is cut
//!    to `orgsize` afterwards, and a runaway stream is aborted.

use crate::host;

/// Maximum name of a file name inside a packfile. (8.3 + terminating \0)
pub const PF_FN_LEN: usize = 13;

const FILE_COUNT: usize = 64;
const CACHE_SIZE: usize = 0x100;
const HEADER_SIZE: usize = 32;

/// "封" in Shift-JIS
const PF_TYPE_COMPRESSED: [u8; 2] = [0x95, 0x95];

#[derive(Clone, Copy, Default, Debug)]
pub struct pf_header_t {
    pub type_: [u8; 2], // PF_TYPE_COMPRESSED if RLE-compressed
    pub aux: i8,        // Always 3, unused
    pub fn_: [u8; PF_FN_LEN],
    pub packsize: i32,
    pub orgsize: i32,
    pub offset: i32, // of the file data within the entire archive
    pub reserved: i32, // Always zero
}

impl pf_header_t {
    fn parse(b: &[u8]) -> pf_header_t {
        let i32_at = |o: usize| i32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]);
        let mut fn_ = [0u8; PF_FN_LEN];
        fn_.copy_from_slice(&b[3..3 + PF_FN_LEN]);
        pf_header_t {
            type_: [b[0], b[1]],
            aux: b[2] as i8,
            fn_,
            packsize: i32_at(16),
            orgsize: i32_at(20),
            offset: i32_at(24),
            reserved: i32_at(28),
        }
    }
}

/// Encraption key
pub static mut arc_key: u8 = 0;

static mut arc_pfs: Vec<pf_header_t> = Vec::new();
static mut file_pf: pf_header_t = pf_header_t {
    type_: [0; 2],
    aux: 0,
    fn_: [0; PF_FN_LEN],
    packsize: 0,
    orgsize: 0,
    offset: 0,
    reserved: 0,
};
static mut cur_file_id: i16 = 0;
static mut arc_pf_count: i16 = 0;
static mut file_compressed: bool = false;

static mut file_data: Vec<u8> = Vec::new();
static mut arc_fn: String = String::new();
static mut arc_data: Vec<u8> = Vec::new();
static mut arc_pos: usize = 0; // current read position inside the archive
static mut file_pos: usize = 0;
static mut cache: [u8; CACHE_SIZE] = [0; CACHE_SIZE];
static mut cache_bytes_read: usize = 0;

/// Initializes the internal archive state with the data from `fn_`'s header.
pub fn arc_load(fn_: &str) {
    unsafe {
        arc_fn = fn_.to_string();
        arc_pfs = vec![pf_header_t::default(); FILE_COUNT];
        arc_pf_count = 0;
        let Some(data) = host::file_read_all(fn_) else {
            host::log(&format!("arc_load: '{fn_}' not found (put the original game files into assets/)"));
            arc_data = Vec::new();
            return;
        };
        for i in 0..FILE_COUNT {
            let o = i * HEADER_SIZE;
            if o + HEADER_SIZE <= data.len() {
                arc_pfs[i] = pf_header_t::parse(&data[o..o + HEADER_SIZE]);
            }
        }
        arc_data = data;

        let mut i = 0;
        while i < FILE_COUNT {
            if arc_pfs[i].type_[0] == 0 {
                break;
            }
            for c in 0..PF_FN_LEN {
                if arc_pfs[i].fn_[c] == 0 {
                    break;
                }
                arc_pfs[i].fn_[c] = !arc_pfs[i].fn_[c];
            }
            i += 1;
        }
        arc_pf_count = i as i16;
    }
}

/// Frees all internal buffers allocated during `arc_load()`.
pub fn arc_free() {
    unsafe {
        arc_pfs = Vec::new();
        arc_data = Vec::new();
    }
}

fn at_pos_of(fn_: &str) -> bool {
    let b = fn_.as_bytes();
    unsafe {
        for i in 0..PF_FN_LEN {
            let c = if i < b.len() { b[i] } else { 0 };
            if arc_pfs[cur_file_id as usize].fn_[i] != c.to_ascii_uppercase() {
                return false;
            }
            if c == 0 {
                return true;
            }
        }
    }
    false
}

// Get it? En*crap*tion?
fn crapt(buf: &mut [u8]) {
    unsafe {
        for b in buf.iter_mut() {
            *b ^= arc_key;
        }
    }
}

/// Plain `file_read(buf, size)` on the archive, short reads leave the rest of
/// `buf` untouched.
fn arc_read(buf: &mut [u8]) {
    unsafe {
        if arc_pos < arc_data.len() {
            let n = buf.len().min(arc_data.len() - arc_pos);
            buf[..n].copy_from_slice(&arc_data[arc_pos..arc_pos + n]);
            arc_pos += n;
        }
    }
}

fn cache_next_raw() -> u8 {
    unsafe {
        if cache_bytes_read == 0 {
            let mut tmp = cache;
            arc_read(&mut tmp);
            cache = tmp;
        }
        let mut b = cache[cache_bytes_read];
        b ^= arc_key;
        cache_bytes_read += 1;
        if cache_bytes_read >= CACHE_SIZE {
            cache_bytes_read = 0;
        }
        b
    }
}

fn cache_next(bytes_read: &mut i64) -> u8 {
    let ret = cache_next_raw();
    *bytes_read += 1;
    ret
}

/// Simple run-length encoding scheme, compressing runs of three or more
/// bytes. Example:
///
///   Compressed: "zz\x02z\x01yy\x00x"
/// Decompressed: "zzzzzzyy"
///
/// (The last byte, "x", is never output, see the original's comments.)
///
/// ZUN landmine: the inner loops ignore `input_size`, so a stream can run
/// into the next file of the archive and overflow the output buffer by a few
/// bytes. The output is therefore a growable `Vec` here.
fn unrle(input_size: usize, orgsize: usize) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::with_capacity(orgsize + 16);
    let limit = orgsize + 4096; // runaway guard, not in the original
    let mut bytes_read: i64 = 0;
    let mut literal_2 = cache_next(&mut bytes_read);

    while (input_size as i64) > bytes_read {
        let mut literal_1;
        loop {
            literal_1 = literal_2;
            out.push(literal_1);
            literal_2 = cache_next(&mut bytes_read);
            if literal_1 == literal_2 {
                break;
            }
            if out.len() > limit {
                return out;
            }
        }
        out.push(literal_2); // Second byte of same-byte run

        // Run mode. `literal_1` == `literal_2` during the whole loop.
        loop {
            let runs = cache_next(&mut bytes_read);
            for _ in 0..runs {
                out.push(literal_1);
            }
            // Stay in run mode if the compressed stream continues with the
            // same byte. If it doesn't and we're about to read the last byte
            // from the stream, the new `literal_2` is never written to the
            // decompressed buffer.
            literal_2 = cache_next(&mut bytes_read);
            if literal_2 != literal_1 {
                break;
            }
            out.push(literal_1);
            if out.len() > limit {
                return out;
            }
        }
    }
    out
}

/// Loads and decompresses or decrypts the given file inside the archive into
/// the internal file buffer, resetting the cursor to the start of the file.
pub fn arc_file_load(fn_: &str) {
    unsafe {
        cur_file_id = 0;
        let mut found = false;
        for _i in 0..arc_pf_count {
            if at_pos_of(fn_) {
                found = true;
                break;
            }
            cur_file_id += 1;
        }
        if !found {
            host::log(&format!("arc_file_load: '{fn_}' is not in the archive"));
            file_pf = pf_header_t::default();
            file_data = Vec::new();
            file_pos = 0;
            file_compressed = false;
            return;
        }

        file_pf = arc_pfs[cur_file_id as usize];
        arc_pos = file_pf.offset.max(0) as usize;
        file_compressed = file_pf.type_ == PF_TYPE_COMPRESSED;
        file_pos = 0;
        let orgsize = file_pf.orgsize.max(0) as usize;
        // `packsize` is truncated to 16 bits, as it is passed as a `size_t`.
        let packsize = (file_pf.packsize as u16) as usize;
        if file_compressed {
            cache_bytes_read = 0;
            file_data = unrle(packsize, orgsize);
            file_data.resize(orgsize, 0);
        } else {
            let mut d = vec![0u8; orgsize];
            let n = packsize.min(orgsize);
            arc_read(&mut d[..n]);
            crapt(&mut d[..n]);
            file_data = d;
        }
    }
}

/// Reads `buf.len()` bytes from the current position of the internal file
/// buffer into `buf`, advancing the cursor in the process. Stops at the end
/// of the file, leaving the rest of `buf` untouched.
pub fn arc_file_get(buf: &mut [u8]) {
    unsafe {
        for b in buf.iter_mut() {
            if file_pos >= file_pf.orgsize.max(0) as usize {
                break;
            }
            *b = file_data[file_pos];
            file_pos += 1;
        }
    }
}

/// Sets the file cursor to the given `pos`, relative to the start of the file.
/// (Yes, that is indeed a signed 8-bit parameter! Fairly limited, therefore.)
pub fn arc_file_seek(pos: i8) {
    unsafe { file_pos = (pos as i16) as u16 as usize };
}

/// Frees the internal file buffer.
pub fn arc_file_free() {
    unsafe { file_data = Vec::new() };
}

pub fn arc_file_size() -> i16 {
    unsafe { file_pf.orgsize as i16 }
}

// Typed reads, replacing the `arc_file_get_near()` / `arc_file_get_far()`
// macros, which read `sizeof(var)` bytes into a variable.

pub fn arc_file_get_u8() -> u8 {
    let mut b = [0u8; 1];
    arc_file_get(&mut b);
    b[0]
}

pub fn arc_file_get_u16() -> u16 {
    let mut b = [0u8; 2];
    arc_file_get(&mut b);
    u16::from_le_bytes(b)
}

pub fn arc_file_get_i16() -> i16 {
    arc_file_get_u16() as i16
}
