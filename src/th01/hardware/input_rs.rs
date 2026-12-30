//! Port of th01/hardware/input_rs.cpp: the part of input_reset_sense() that
//! doesn't depend on the binary. The original then calls input_sense(true).

use super::input_mf::*;

pub fn input_reset_state() {
    unsafe {
        input_lr = 0;
        input_up = false;
        input_down = false;
        input_ok = false;
        paused = false;
        input_shot = false;
        input_strike = false;
        input_mem_enter = false;
        input_mem_leave = false;
    }
}
