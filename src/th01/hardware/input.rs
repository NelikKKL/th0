//! Port of the constants of th01/hardware/input.hpp.
//!
//! TODO(port): the `input_onchange*` / `input_pause_ok_sense` macros are
//! ported together with their only users (main_01.cpp, op_01.cpp, fuuin_*.cpp).

pub const INPUT_NONE: u8 = 0;
pub const INPUT_RIGHT: u8 = 1;
pub const INPUT_LEFT: u8 = 2;
pub const INPUT_RIGHT_LEFT: u8 = 3;
pub const INPUT_LEFT_RIGHT: u8 = 3;

pub fn input_reset_menu_related() {
    use super::input_mf::{input_lr, input_ok, input_shot};
    unsafe {
        input_lr = INPUT_NONE;
        input_shot = false;
        input_ok = false;
    }
}
