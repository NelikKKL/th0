//! Port of the constants of th01/hardware/input.hpp.
//!
//! (The `input_onchange*` / `input_pause_ok_sense` macros are ported together
//! with their only users: main_01.rs, op_01.rs, and fuuin_02.rs.)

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
