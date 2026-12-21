//! Port of platform/x86real/pc98/page.hpp (VRAM page flipping).

use super::machine::outportb;
use crate::pc98::page_t;

pub fn page_show(page: page_t) {
    outportb(0xA4, page as u8);
}

pub fn page_access(page: page_t) {
    outportb(0xA6, page as u8);
}
