//! Port of th01/math/clamp.hpp
//!
//! ZUN bloat: In the original, these are macros that evaluate their arguments
//! multiple times (nesting them is the classic bad example from C tutorials).
//! They are ported as generic functions here, as the original already
//! recommends to MODDERS. The macros that modify their first argument take a
//! `&mut`; integer promotion and truncation behave like in C (comparisons
//! happen in `i32`, assignments truncate back to the variable's type).

/// Integer types the ring and clamp helpers work on.
pub trait RingInt: Copy {
    fn to_i32(self) -> i32;
    /// C-style assignment: truncates to the width of `Self`.
    fn from_i32(v: i32) -> Self;
}

macro_rules! impl_ring_int {
    ($($t:ty),*) => {
        $(impl RingInt for $t {
            fn to_i32(self) -> i32 { self as i32 }
            fn from_i32(v: i32) -> Self { v as $t }
        })*
    };
}
impl_ring_int!(i8, u8, i16, u16, i32, u32);

pub fn max_macro<T: PartialOrd>(a: T, b: T) -> T {
    if a > b { a } else { b }
}

pub fn clamp_max<T: PartialOrd + Copy>(v: T, max: T) -> T {
    if v < max { v } else { max }
}
pub fn clamp_min<T: PartialOrd + Copy>(v: T, min: T) -> T {
    if v > min { v } else { min }
}
pub fn clamp_max_2<T: PartialOrd + Copy>(v: T, max: T) -> T {
    if v > max { max } else { v }
}
pub fn clamp_min_2<T: PartialOrd + Copy>(v: T, min: T) -> T {
    if v < min { min } else { v }
}
pub fn clamp_max_2_ge<T: PartialOrd + Copy>(v: T, max: T) -> T {
    if v >= max { max } else { v }
}

pub fn clamp_minmax<T: PartialOrd + Copy>(v: &mut T, min: T, max: T) {
    if *v < min {
        *v = min;
    } else if *v > max {
        *v = max;
    }
}

pub fn clamp_inc<T: RingInt, M: RingInt>(v: &mut T, max: M) {
    *v = T::from_i32(v.to_i32().wrapping_add(1));
    if v.to_i32() > max.to_i32() {
        *v = T::from_i32(max.to_i32());
    }
}

pub fn clamp_dec<T: RingInt, M: RingInt>(v: &mut T, min: M) {
    *v = T::from_i32(v.to_i32().wrapping_sub(1));
    if v.to_i32() < min.to_i32() {
        *v = T::from_i32(min.to_i32());
    }
}

/// `ring_min()`: 0, as a `char`.
pub fn ring_min() -> i8 {
    0
}

pub fn ring_inc_range<T: RingInt, A: RingInt, B: RingInt>(val: &mut T, ring_min: A, ring_max: B) {
    *val = T::from_i32(val.to_i32().wrapping_add(1));
    if val.to_i32() > ring_max.to_i32() {
        *val = T::from_i32(ring_min.to_i32());
    }
}

pub fn ring_inc<T: RingInt, E: RingInt>(val: &mut T, ring_end: E) {
    ring_inc_range(val, 0, ring_end);
}

pub fn ring_inc_ge<T: RingInt, E: RingInt>(val: &mut T, ring_end: E) {
    *val = T::from_i32(val.to_i32().wrapping_add(1));
    if val.to_i32() >= ring_end.to_i32() {
        *val = T::from_i32(0);
    }
}

pub fn ring_inc_ge_range<T: RingInt, A: RingInt, B: RingInt>(val: &mut T, ring_min: A, ring_max: B) {
    *val = T::from_i32(val.to_i32().wrapping_add(1));
    if val.to_i32() >= ring_max.to_i32().wrapping_add(1) {
        *val = T::from_i32(ring_min.to_i32());
    }
}

/// The `GAME < 4` (TH01) variant: wraps to `ring_max` rather than to
/// `ring_max + 1`, then decrements.
pub fn ring_dec_range<T: RingInt, A: RingInt, B: RingInt>(val: &mut T, ring_min: A, ring_max: B) {
    if val.to_i32() == ring_min.to_i32() {
        *val = T::from_i32(ring_max.to_i32());
    } else {
        *val = T::from_i32(val.to_i32().wrapping_sub(1));
    }
}

/// Note that for unsigned types, `val < ring_min()` is never true.
pub fn ring_dec<T: RingInt, E: RingInt>(val: &mut T, ring_end: E) {
    *val = T::from_i32(val.to_i32().wrapping_sub(1));
    if val.to_i32() < ring_min() as i32 {
        *val = T::from_i32(ring_end.to_i32());
    }
}

pub fn ring_dec_16<T: RingInt, E: RingInt>(val: &mut T, ring_end: E) {
    *val = T::from_i32(val.to_i32().wrapping_sub(1));
    if val.to_i32() < 0 {
        *val = T::from_i32(ring_end.to_i32());
    }
}

pub fn ring_step(var: &mut u8, delta: i16, min: i16, max: i16) {
    let var_prev: u8 = *var;
    *var = if delta < 0 {
        if (var_prev as i16) <= min { max as u8 } else { (var_prev as i16).wrapping_add(delta) as u8 }
    } else {
        if (var_prev as i16) == max { min as u8 } else { (var_prev as i16).wrapping_add(delta) as u8 }
    };
}
