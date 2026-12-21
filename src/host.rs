//! Bridge to the JavaScript host (web/worker.js). Not part of the original code.
//!
//! On wasm32 these are imports provided by the Web Worker; the game runs on
//! the worker's thread and may block (`wait_vsync`), exactly like the DOS
//! original. On native targets everything is a headless stub so that
//! `cargo test` works.

#[cfg(target_arch = "wasm32")]
mod imp {
    // Explicit imports from the JS host (web/worker.js). Without the `link`
    // attribute, rust-lld treats these as undefined symbols and fails.
    #[link(wasm_import_module = "env")]
    extern "C" {
        fn host_present(ptr: *const u32, w: u32, h: u32);
        fn host_wait_vsync();
        fn host_sleep(ms: u32);
        fn host_key_group(group: u32) -> u32;
        fn host_log(ptr: *const u8, len: u32);
        fn host_file_size(name_ptr: *const u8, name_len: u32) -> i32;
        fn host_file_read(
            name_ptr: *const u8,
            name_len: u32,
            offset: u32,
            dst: *mut u8,
            len: u32,
        ) -> i32;
    }

    pub fn present(fb: &[u32], w: u32, h: u32) {
        unsafe { host_present(fb.as_ptr(), w, h) }
    }
    pub fn wait_vsync() {
        unsafe { host_wait_vsync() }
    }
    pub fn sleep_ms(ms: u32) {
        unsafe { host_sleep(ms) }
    }
    pub fn key_group(group: u32) -> u32 {
        unsafe { host_key_group(group) }
    }
    pub fn log(s: &str) {
        unsafe { host_log(s.as_ptr(), s.len() as u32) }
    }
    pub fn file_size(name: &str) -> Option<usize> {
        let r = unsafe { host_file_size(name.as_ptr(), name.len() as u32) };
        if r < 0 { None } else { Some(r as usize) }
    }
    pub fn file_read(name: &str, offset: usize, dst: &mut [u8]) -> usize {
        let r = unsafe {
            host_file_read(
                name.as_ptr(),
                name.len() as u32,
                offset as u32,
                dst.as_mut_ptr(),
                dst.len() as u32,
            )
        };
        if r < 0 { 0 } else { r as usize }
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod imp {
    use std::path::PathBuf;

    pub fn present(_fb: &[u32], _w: u32, _h: u32) {}
    pub fn wait_vsync() {}
    pub fn sleep_ms(_ms: u32) {}
    pub fn key_group(_group: u32) -> u32 {
        0
    }
    pub fn log(s: &str) {
        eprintln!("{s}");
    }

    /// Case-insensitive lookup in $TH01_ASSETS (default: ./assets).
    fn resolve(name: &str) -> Option<PathBuf> {
        let dir = std::env::var("TH01_ASSETS").unwrap_or_else(|_| "assets".into());
        for e in std::fs::read_dir(dir).ok()? {
            let e = e.ok()?;
            if e.file_name().to_string_lossy().eq_ignore_ascii_case(name) {
                return Some(e.path());
            }
        }
        None
    }
    pub fn file_size(name: &str) -> Option<usize> {
        std::fs::metadata(resolve(name)?).ok().map(|m| m.len() as usize)
    }
    pub fn file_read(name: &str, offset: usize, dst: &mut [u8]) -> usize {
        let Some(p) = resolve(name) else { return 0 };
        let Ok(data) = std::fs::read(p) else { return 0 };
        if offset >= data.len() {
            return 0;
        }
        let n = dst.len().min(data.len() - offset);
        dst[..n].copy_from_slice(&data[offset..offset + n]);
        n
    }
}

pub use imp::*;

/// Reads a whole file from the assets folder (DOS-style, case-insensitive name).
pub fn file_read_all(name: &str) -> Option<Vec<u8>> {
    let size = file_size(name)?;
    let mut buf = vec![0u8; size];
    let n = file_read(name, 0, &mut buf);
    buf.truncate(n);
    Some(buf)
}

/// Routes panic messages to the JS console.
pub fn init() {
    std::panic::set_hook(Box::new(|info| {
        log(&format!("PANIC: {info}"));
    }));
}
