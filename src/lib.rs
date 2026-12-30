//! Port of ReC98's `th01/` to Rust/WebAssembly.
//!
//! Directory layout mirrors the original repository:
//!   `th01/...`                         -> `src/th01/...`
//!   `platform/x86real/pc98/...`        -> `src/platform/x86real/pc98/...`
//!   `libs/master.lib/*.asm`            -> `src/libs/master_lib/*.rs` (grouped)
//! Files that exist only because we run in a browser are listed in README.md.

#![allow(
    unknown_lints,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    static_mut_refs,
    dead_code,
    unused_variables,
    unused_imports
)]

/// Marks a function that is called by already-ported code but not ported yet.
/// Logs once and does nothing else. Every use is tracked in PORTING.md.
#[macro_export]
macro_rules! todo_stub {
    ($name:expr) => {{
        static ONCE: ::std::sync::atomic::AtomicBool =
            ::std::sync::atomic::AtomicBool::new(false);
        if !ONCE.swap(true, ::std::sync::atomic::Ordering::Relaxed) {
            $crate::host::log(concat!("TODO(port): not yet ported: ", $name));
        }
    }};
}

pub mod host;
pub mod pc98;
pub mod planar;
pub mod shiftjis;
pub mod platform;
pub mod libs;
pub mod th01;

/// Entry point of ZUNSOFT.EXE (th01/zunsoft.cpp). Blocks until the logo is
/// done. Each original executable is a separate wasm instance, like a
/// separate DOS process.
#[no_mangle]
pub extern "C" fn zunsoft_main() {
    host::init();
    th01::zunsoft::main();
}

/// Entry point of OP.EXE (th01/op_01.cpp): title screen and menus.
#[no_mangle]
pub extern "C" fn op_main() {
    host::init();
    th01::op_01::main();
}

/// Entry point of FUUIN.EXE (th01/fuuin_01.cpp): endings, verdict screen, and
/// high score entry.
#[no_mangle]
pub extern "C" fn fuuin_main() {
    host::init();
    th01::fuuin_01::main();
}

/// Entry point of REIIDEN.EXE (th01/main_01.cpp). For now, a sandbox with the
/// player, the Orb and some pellets.
#[no_mangle]
pub extern "C" fn reiiden_main() {
    host::init();
    th01::main_01::main();
}
