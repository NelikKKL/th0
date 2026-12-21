//! Ports of text_clear.asm, text cursor/system line helpers.
//!
//! TODO(port): the text layer (TRAM) is stored but not rendered yet.

use crate::platform::x86real::pc98::machine::machine;

/// text_clear.asm
pub fn text_clear() {
    machine().clear_text();
}

pub fn text_systemline_hide() {}
pub fn text_cursor_hide() {}
