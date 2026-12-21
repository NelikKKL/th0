//! Port of th01/hardware/egcstart.cpp

use super::egc_impl::egc_setup_copy;
use crate::platform::x86real::pc98::egc::egc_on;

pub fn egc_start_copy() {
    egc_on();
    egc_setup_copy();
}
