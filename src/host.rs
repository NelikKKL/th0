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
        fn host_exec(name_ptr: *const u8, name_len: u32);
        fn host_resdata_get(id_ptr: *const u8, id_len: u32, dst: *mut u8, cap: u32) -> i32;
        fn host_resdata_set(id_ptr: *const u8, id_len: u32, src: *const u8, len: i32);
        fn host_key_group(group: u32) -> u32;
        fn host_key_events() -> u32;
        fn host_file_save(name_ptr: *const u8, name_len: u32, src: *const u8, len: u32);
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
    /// Asks the host to start another executable. The JS import throws and
    /// never returns.
    pub fn exec(name: &str) -> ! {
        unsafe { host_exec(name.as_ptr(), name.len() as u32) };
        unreachable!("host_exec returned")
    }
    /// DOS `exit()`: same as `exec`, with an empty name.
    pub fn exec_exit(code: i32) -> ! {
        let _ = code;
        exec("")
    }
    /// Reads the resident data block `id` (-1 if there is none).
    pub fn resdata_get(id: &str) -> Option<Vec<u8>> {
        let n = unsafe { host_resdata_get(id.as_ptr(), id.len() as u32, core::ptr::null_mut(), 0) };
        if n < 0 {
            return None;
        }
        let mut buf = vec![0u8; n as usize];
        unsafe { host_resdata_get(id.as_ptr(), id.len() as u32, buf.as_mut_ptr(), n as u32) };
        Some(buf)
    }
    /// Stores the resident data block `id`; `None` frees it.
    pub fn resdata_set(id: &str, data: Option<&[u8]>) {
        match data {
            Some(d) => unsafe { host_resdata_set(id.as_ptr(), id.len() as u32, d.as_ptr(), d.len() as i32) },
            None => unsafe { host_resdata_set(id.as_ptr(), id.len() as u32, core::ptr::null(), -1) },
        }
    }
    pub fn key_group(group: u32) -> u32 {
        unsafe { host_key_group(group) }
    }
    /// Number of keystrokes so far (what would have gone into the BIOS keyboard buffer).
    pub fn key_events() -> u32 {
        unsafe { host_key_events() }
    }
    /// Saves a file persistently (score files, configuration, ...); later
    /// reads of the same name return it instead of the file from assets/.
    pub fn file_save(name: &str, data: &[u8]) {
        unsafe { host_file_save(name.as_ptr(), name.len() as u32, data.as_ptr(), data.len() as u32) }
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
    pub fn wait_vsync() {
        unsafe {
            let t = TICKS;
            TICKS += 1;
            if let Some(h) = TICK_HOOK {
                h(t);
            }
        }
    }
    pub fn sleep_ms(_ms: u32) {}

    use std::collections::HashMap;
    static mut LAST_EXEC: Option<String> = None;
    static mut RESDATA: Option<HashMap<String, Vec<u8>>> = None;

    /// Native stand-in: records the request and unwinds, so that tests can
    /// catch it with `catch_unwind` and look at `last_exec()`.
    pub fn exec(name: &str) -> ! {
        unsafe { LAST_EXEC = Some(name.to_string()) };
        std::panic::panic_any(ExecRequest(name.to_string()))
    }

    pub fn exec_exit(code: i32) -> ! {
        let _ = code;
        exec("")
    }

    /// The payload of the panic that `exec()` raises on native targets.
    #[derive(Debug)]
    pub struct ExecRequest(pub String);

    pub fn last_exec() -> Option<String> {
        unsafe { LAST_EXEC.clone() }
    }

    fn store() -> &'static mut HashMap<String, Vec<u8>> {
        unsafe { RESDATA.get_or_insert_with(HashMap::new) }
    }
    pub fn resdata_get(id: &str) -> Option<Vec<u8>> {
        store().get(id).cloned()
    }
    pub fn resdata_set(id: &str, data: Option<&[u8]>) {
        match data {
            Some(d) => {
                store().insert(id.to_string(), d.to_vec());
            }
            None => {
                store().remove(id);
            }
        }
    }
    /// For tests: forgets all resident data, like a reboot.
    pub fn resdata_clear() {
        store().clear();
    }
    static mut TEST_KEYS: [u8; 16] = [0; 16];
    static mut TEST_KEY_EVENTS: u32 = 0;
    static mut TICK_HOOK: Option<fn(u32)> = None;
    static mut TICKS: u32 = 0;

    pub fn key_group(group: u32) -> u32 {
        unsafe { TEST_KEYS.get(group as usize).copied().unwrap_or(0) as u32 }
    }
    pub fn key_events() -> u32 {
        unsafe { TEST_KEY_EVENTS }
    }
    /// For tests: the keys held in a key group.
    pub fn test_set_keys(group: usize, mask: u8) {
        unsafe { TEST_KEYS[group] = mask };
    }
    /// For tests: a keystroke was typed.
    pub fn test_press_key() {
        unsafe { TEST_KEY_EVENTS += 1 };
    }
    /// For tests: `hook(tick)` is called at every `wait_vsync()`.
    pub fn test_set_tick_hook(hook: Option<fn(u32)>) {
        unsafe {
            TICK_HOOK = hook;
            TICKS = 0;
        }
    }
    pub fn file_save(name: &str, data: &[u8]) {
        saved().insert(name.to_ascii_lowercase(), data.to_vec());
    }
    pub fn test_saved_file(name: &str) -> Option<Vec<u8>> {
        saved().get(&name.to_ascii_lowercase()).cloned()
    }
    pub fn test_clear_saved_files() {
        saved().clear();
    }
    static mut SAVED: Option<std::collections::HashMap<String, Vec<u8>>> = None;
    fn saved() -> &'static mut std::collections::HashMap<String, Vec<u8>> {
        unsafe { SAVED.get_or_insert_with(Default::default) }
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
        if let Some(d) = saved().get(&name.to_ascii_lowercase()) {
            return Some(d.len());
        }
        std::fs::metadata(resolve(name)?).ok().map(|m| m.len() as usize)
    }
    pub fn file_read(name: &str, offset: usize, dst: &mut [u8]) -> usize {
        let data = if let Some(d) = saved().get(&name.to_ascii_lowercase()) {
            d.clone()
        } else {
            let Some(p) = resolve(name) else { return 0 };
            let Ok(data) = std::fs::read(p) else { return 0 };
            data
        };
        if offset >= data.len() {
            return 0;
        }
        let n = dst.len().min(data.len() - offset);
        dst[..n].copy_from_slice(&data[offset..offset + n]);
        n
    }
}

pub use imp::*;

/// Called before the process ends or another executable is started.
/// (Nothing to flush: resident data is stored as soon as it's set.)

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
