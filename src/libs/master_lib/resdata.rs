//! Ports of master.lib's resdata.asm / respal*.asm: resident data that
//! survives when one executable starts another (DOS TSR-style memory blocks
//! found by an ID string).
//!
//! The host keeps the blocks (see `host::resdata_get/set` and web/main.js),
//! and hands them to the next executable when it starts.

use crate::host;

/// `ResData<T>::exist()`: the bytes of the block, if it exists.
pub fn resdata_exist(id: &str) -> Option<Vec<u8>> {
    host::resdata_get(id)
}

/// `ResData<T>::create()` / writing back changes.
pub fn resdata_store(id: &str, data: &[u8]) {
    host::resdata_set(id, Some(data));
}

/// `resdata_free()`
pub fn resdata_free(id: &str) {
    host::resdata_set(id, None);
}

/// ID of the resident palette block
pub const RESPAL_ID: &str = "ReiidenPalette";

/// respal_create.asm: creates the resident palette if there is none, initialized
/// with the current `z_Palettes`.
pub fn respal_create() {
    if resdata_exist(RESPAL_ID).is_none() {
        let pal = unsafe { crate::th01::hardware::graph::z_Palettes };
        let mut b = Vec::with_capacity(48);
        for i in 0..crate::pc98::COLOR_COUNT {
            b.extend_from_slice(&[pal[i].r as u8, pal[i].g as u8, pal[i].b as u8]);
        }
        resdata_store(RESPAL_ID, &b);
    }
}

/// respal_free.asm
pub fn respal_free() {
    resdata_free(RESPAL_ID);
}
