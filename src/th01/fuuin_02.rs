//! Port of th01/fuuin_02.cpp: FUUIN.EXE's input handling. (The rest of that
//! file configures and includes the hiscore/ code; see the `regist_in_fuuin`
//! branches in hiscore/regist.rs.)

use crate::libs::master_lib::key::key_sense;
use crate::platform::x86real::pc98::keyboard::*;
use crate::th01::hardware::input::{INPUT_LEFT, INPUT_RIGHT};
use crate::th01::hardware::input_mf::*;
use crate::th01::hardware::input_rs::input_reset_state;

static mut input_prev: [u8; 10] = [0; 10];

fn sense(group: i16) -> i16 {
    key_sense(group) | key_sense(group)
}

/// `input_onchange()`
fn onchange(slot: usize, cur: i16, if_changed: impl FnOnce(bool)) {
    unsafe {
        if input_prev[slot] as i16 != cur {
            if_changed(cur != 0);
        }
        input_prev[slot] = cur as u8;
    }
}

fn set_lr(flag: u8, pressed: bool) {
    unsafe {
        if pressed {
            input_lr |= flag;
        } else {
            input_lr &= !flag;
        }
    }
}

pub fn input_sense(reset_repeat: bool) {
    unsafe {
        if reset_repeat {
            input_prev = [0; 10];
            return;
        }

        let group_1 = sense(7);
        let group_2 = sense(5);

        onchange(0, group_1 & K7_ARROW_UP, |p| unsafe { input_up = p });
        onchange(1, group_1 & K7_ARROW_DOWN, |p| unsafe { input_down = p });
        onchange(2, group_1 & K7_ARROW_LEFT, |p| set_lr(INPUT_LEFT, p));
        onchange(3, group_1 & K7_ARROW_RIGHT, |p| set_lr(INPUT_RIGHT, p));
        onchange(4, group_2 & K5_Z, |p| unsafe { input_shot = p });
        onchange(5, group_2 & K5_X, |p| unsafe { input_strike = p });

        // `input_pause_ok_sense()`
        let esc = sense(0);
        let ret = sense(3);
        onchange(6, esc & K0_ESC, |p| unsafe {
            if p {
                paused = !paused;
            }
        });
        onchange(7, ret & K3_RETURN, |p| unsafe {
            if p {
                if paused && input_shot {
                    player_is_hit = true;
                }
                input_ok = true;
            } else {
                input_ok = false;
            }
        });
    }
}

pub fn input_reset_sense() {
    input_reset_state();
    input_sense(true);
}
