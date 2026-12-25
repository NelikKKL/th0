//! Ports of master.lib's file_ropen.asm, file_read.asm, file_seek.asm,
//! file_close.asm and file_exist.asm.
//!
//! master.lib has one global "current file" with a DOS file handle. Here the
//! whole file is read from the host at `file_ropen()` and served from memory.
//! Files that are created by the game (score files, configuration) are
//! written into memory and saved persistently by the host when they are
//! closed.

use crate::host;

struct OpenFile {
    data: Vec<u8>,
    pos: usize,
    /// Set for files opened for writing
    write_name: Option<String>,
}

static mut CURRENT: Option<OpenFile> = None;

pub const SEEK_SET: i16 = 0;
pub const SEEK_CUR: i16 = 1;
pub const SEEK_END: i16 = 2;

/// Opens `fn_` for reading. Returns `false` if it doesn't exist.
pub fn file_ropen(fn_: &str) -> bool {
    unsafe {
        match host::file_read_all(fn_) {
            Some(data) => {
                CURRENT = Some(OpenFile { data, pos: 0, write_name: None });
                true
            }
            None => {
                CURRENT = None;
                false
            }
        }
    }
}

/// Reads up to `buf.len()` bytes into `buf`, returns the number of bytes read.
pub fn file_read(buf: &mut [u8]) -> u16 {
    unsafe {
        let Some(f) = CURRENT.as_mut() else { return 0 };
        if f.pos >= f.data.len() {
            return 0;
        }
        let n = buf.len().min(f.data.len() - f.pos);
        buf[..n].copy_from_slice(&f.data[f.pos..f.pos + n]);
        f.pos += n;
        n as u16
    }
}

pub fn file_seek(pos: i32, whence: i16) {
    unsafe {
        let Some(f) = CURRENT.as_mut() else { return };
        let base: i64 = match whence {
            SEEK_CUR => f.pos as i64,
            SEEK_END => f.data.len() as i64,
            _ => 0,
        };
        f.pos = (base + pos as i64).max(0) as usize;
    }
}

/// Creates (or truncates) `fn_` for writing. Always succeeds.
pub fn file_create(fn_: &str) -> bool {
    unsafe {
        CURRENT = Some(OpenFile { data: Vec::new(), pos: 0, write_name: Some(fn_.to_string()) });
    }
    true
}

/// Writes `buf` at the current position of the file opened by `file_create()`.
pub fn file_write(buf: &[u8]) -> u16 {
    unsafe {
        let Some(f) = CURRENT.as_mut() else { return 0 };
        if f.write_name.is_none() {
            return 0;
        }
        let end = f.pos + buf.len();
        if f.data.len() < end {
            f.data.resize(end, 0);
        }
        f.data[f.pos..end].copy_from_slice(buf);
        f.pos = end;
        buf.len() as u16
    }
}

pub fn file_close() {
    unsafe {
        if let Some(f) = CURRENT.take() {
            if let Some(name) = f.write_name {
                host::file_save(&name, &f.data);
            }
        }
    }
}

/// file_exist.asm
pub fn file_exist(fn_: &str) -> bool {
    host::file_size(fn_).is_some()
}
