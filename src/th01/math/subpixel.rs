//! Port of th01/math/subpixel.hpp
//!
//! Fixed-point world coordinates, 4 bits of fractional resolution (Q12.4).
//! `int subpixel_t` — 16-bit Turbo C++ `int` → `i16`; арифметика — wrapping
//! (на 8086 переполнение 16-битного `int` молча оборачивается).

use crate::pc98::{pixel_delta_8_t, pixel_length_8_t, pixel_t};
use std::marker::PhantomData;

pub const PIXEL_NONE: i16 = -999;

pub type subpixel_length_8_t = u8;
pub type subpixel_t = i16;

pub const SUBPIXEL_FACTOR: subpixel_t = 16;
pub const SUBPIXEL_BITS: i8 = 4;

/// `TO_SP(v)`
#[inline]
pub fn TO_SP(v: i16) -> i16 { v.wrapping_shl(SUBPIXEL_BITS as u32) }

/// `TO_PIXEL(v)`
#[inline]
pub fn TO_PIXEL(v: i16) -> i16 { v.wrapping_shr(SUBPIXEL_BITS as u32) }

// ZUN bloat: In-place conversions between pixels and subpixels. Ugly, and
// should not exist.
/// `TO_SP_INPLACE(v)`
pub fn TO_SP_INPLACE(v: &mut i16) { *v = TO_SP(*v); }

/// `TO_PIXEL_INPLACE(v)`
pub fn TO_PIXEL_INPLACE(v: &mut i16) { *v = TO_PIXEL(*v); }

/// `to_sp(float pixel_v)`
#[inline]
pub fn to_sp(pixel_v: f32) -> subpixel_t {
    (pixel_v * (SUBPIXEL_FACTOR as f32)) as subpixel_t
}

/// `to_sp8(float pixel_v)`
#[inline]
pub fn to_sp8(pixel_v: f32) -> subpixel_length_8_t {
    to_sp(pixel_v) as subpixel_length_8_t
}

/// `template <class SubpixelType, class PixelType> class SubpixelBase`
///
/// Соответствие оригинальным операторам:
/// `operator+(float)` → [`add_px`], `operator-(Self)` → [`sub`],
/// `operator+=(float)` → [`add_assign_px`], `operator-=(float)` →
/// [`sub_assign_px`], `set(float)` → [`set_f32`], `set(PixelType)` →
/// [`set_int`], `operator SubpixelType()` → поле [`SubpixelBase::v`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SubpixelBase<SubpixelType: Copy, PixelType> {
    /// Direct access, as in the original.
    pub v: SubpixelType,
    _pixel: PhantomData<PixelType>,
}

impl<SubpixelType: Copy + Default, PixelType> Default
    for SubpixelBase<SubpixelType, PixelType>
{
    fn default() -> Self { Self { v: SubpixelType::default(), _pixel: PhantomData } }
}

impl<SubpixelType: Copy, PixelType> SubpixelBase<SubpixelType, PixelType> {
    /// For `static` initializers.
    pub const fn new(v: SubpixelType) -> Self { Self { v, _pixel: PhantomData } }
}

macro_rules! impl_subpixel_base {
    ($S:ty, $P:ty) => {
        impl SubpixelBase<$S, $P> {
            /// `operator+(float pixel_v)`
            pub fn add_px(&self, pixel_v: f32) -> $S {
                self.v.wrapping_add(to_sp(pixel_v) as $S)
            }

            /// `operator-(const SelfType &other)`
            pub fn sub(&self, other: &Self) -> $S {
                self.v.wrapping_sub(other.v)
            }

            /// `operator+=(float pixel_v)`
            pub fn add_assign_px(&mut self, pixel_v: f32) {
                self.v = self.v.wrapping_add(to_sp(pixel_v) as $S);
            }

            /// `operator-=(float pixel_v)`
            pub fn sub_assign_px(&mut self, pixel_v: f32) {
                self.v = self.v.wrapping_sub(to_sp(pixel_v) as $S);
            }

            /// `void set(float pixel_v)`
            pub fn set_f32(&mut self, pixel_v: f32) {
                self.v = to_sp(pixel_v) as $S;
            }

            /// `void set(const PixelType &pixel_v)`
            pub fn set_int(&mut self, pixel_v: $P) {
                self.v = TO_SP(pixel_v as i16) as $S;
            }

            /// `PixelType to_pixel() const` (`TO_PIXEL(v)`)
            pub fn to_pixel(&self) -> $P {
                TO_PIXEL(self.v as i16) as $P
            }

            /// `PixelType to_pixel_slow() const` — MODDERS: Delete
            pub fn to_pixel_slow(&self) -> $P {
                ((self.v as i16) / 16) as $P
            }

            /// `static SubpixelType None()` (`TO_SP(PIXEL_NONE)`)
            pub fn none() -> $S {
                TO_SP(PIXEL_NONE) as $S
            }
        }
    };
}

/// `template <class T> struct SPPointBase`
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SPPointBase<T: Copy> {
    pub x: T,
    pub y: T,
}

macro_rules! impl_sppoint_base {
    ($S:ty, $P:ty) => {
        impl SPPointBase<SubpixelBase<$S, $P>> {
            /// `void set(float screen_x, float screen_y)`
            pub fn set(&mut self, screen_x: f32, screen_y: f32) {
                self.x.set_f32(screen_x);
                self.y.set_f32(screen_y);
            }
        }
    };
}

// 16-bit (Q12.4)
impl_subpixel_base!(subpixel_t, pixel_t);
impl_sppoint_base!(subpixel_t, pixel_t);
pub type Subpixel = SubpixelBase<subpixel_t, pixel_t>;

/// `struct SPPoint` (`SPPointBase<Subpixel>` + `set_long()`)
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct SPPoint {
    pub x: Subpixel,
    pub y: Subpixel,
}

impl SPPoint {
    /// `void set(float screen_x, float screen_y)` (inherited from `SPPointBase`)
    pub fn set(&mut self, screen_x: f32, screen_y: f32) {
        self.x.set_f32(screen_x);
        self.y.set_f32(screen_y);
    }

    /// `void set_long(subpixel_t subpixel_x, subpixel_t subpixel_y)`
    ///
    /// ZUN bug: `subpixel_x | (static_cast<uint32_t>(subpixel_y) << 16)`
    /// sign-extends a negative `subpixel_x` to 32 bits, which sets the entire
    /// upper half, and with that `y` to -1, regardless of `subpixel_y`.
    pub fn set_long(&mut self, subpixel_x: subpixel_t, subpixel_y: subpixel_t) {
        let packed: u32 = (subpixel_x as i32 as u32) | ((subpixel_y as u32) << 16);
        self.x.v = packed as u16 as i16;
        self.y.v = (packed >> 16) as u16 as i16;
    }
}

// 8-bit (Q4.4)
impl_subpixel_base!(subpixel_length_8_t, pixel_length_8_t);
impl_subpixel_base!(i8, pixel_delta_8_t);
impl_sppoint_base!(i8, pixel_delta_8_t);
pub type SubpixelLength8 = SubpixelBase<subpixel_length_8_t, pixel_length_8_t>;
pub type Subpixel8 = SubpixelBase<i8, pixel_delta_8_t>;
pub type SPPoint8 = SPPointBase<Subpixel8>;

// -------------------------------------------------------------------------
// Subpixels with one decimal digit of fractional resolution?! Sure, if you
// absolutely want those precise multiples of 0.1 in your movement code...

pub type decimal_subpixel_t = i16;

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct DecimalSubpixel {
    pub v: decimal_subpixel_t,
}

impl DecimalSubpixel {
    pub fn to_pixel(&self) -> pixel_t {
        (self.v / 10) as pixel_t
    }
}

/// `to_dsp(float pixel_v)`
pub fn to_dsp(pixel_v: f32) -> decimal_subpixel_t {
    (pixel_v * 10.0) as decimal_subpixel_t
}
