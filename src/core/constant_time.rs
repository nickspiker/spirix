//! Constant-time types: `CtScalar` and `CtCircle`, for arithmetic on secrets.
//!
//! A `CtScalar` holds the same bits as a `Scalar` and every operation on it returns the same bits the `Scalar` operation returns. What differs is how the result is computed: every operation here runs the same instructions whatever its operands are, of any class, so its running time and its path thru the code say nothing about the values.
//!
//! The type is the boundary. A value becomes secret with `CtScalar::new` (or `From`) and stops being one with `expose`, and both are visible where they happen. An operation that has no constant-time kernel is not a method of these types, so using one on a secret is a compile error where it would otherwise be a quiet leak. Comparisons answer with a `CtMask`, which selects between values without a branch; a `bool` comes only from `CtMask::expose`.
//!
//! Covered: fractions and exponents of 64 bits or fewer (`CtField`). The wider rungs have no constant-time kernel, and these types do not exist for them.
//!
//! What stands behind "constant time" is the compiled code, which `tools/ct_check` inspects per target. A compiler is free to turn a mask select back into a branch, so the claim holds for the targets and compiler that check has passed on, and no further.
//!
//! ```rust
//! use spirix::{CtScalar, CtScalarF6E4, ScalarF6E4};
//!
//! let key = CtScalarF6E4::new(ScalarF6E4::from(3_i32));
//! let scaled = key * CtScalarF6E4::from(7_i32) + CtScalarF6E4::ONE;
//! let smaller = CtScalar::select(key.ct_lt(scaled), key, scaled);
//! assert!(scaled.expose() == 22_i32);
//! assert!(smaller.expose() == 3_i32);
//! ```

use crate::core::ct::{mask, sel, Mask};
use crate::{Circle, CircleConstants, Integer, Scalar, ScalarConstants};
use core::fmt;
use core::ops::{Add, AddAssign, BitAnd, BitOr, BitXor, Div, DivAssign, Mul, MulAssign, Neg, Not, Sub, SubAssign};

mod sealed {
    pub trait Sealed {}
    impl Sealed for i8 {}
    impl Sealed for i16 {}
    impl Sealed for i32 {}
    impl Sealed for i64 {}
}

/// A fraction or exponent width the constant-time kernels cover: `i8`, `i16`, `i32` and `i64`. Sealed: a width is added here when a kernel for it exists and has been checked.
pub trait CtField: Integer + sealed::Sealed {}
impl CtField for i8 {}
impl CtField for i16 {}
impl CtField for i32 {}
impl CtField for i64 {}

/// The answer to a constant-time question: set or clear, held as all ones or all zeros so that it selects between values without a branch.
///
/// Combine masks with `&`, `|`, `^` and `!`. `expose` turns one into a `bool`, and from there the program may branch on it: do that only where the answer is allowed to be known.
#[derive(Clone, Copy)]
pub struct CtMask(Mask);

impl CtMask {
    /// The set mask.
    pub const TRUE: Self = Self(-1);
    /// The clear mask.
    pub const FALSE: Self = Self(0);

    /// This mask as a `bool`. The value leaves constant-time handling here.
    #[inline]
    pub const fn expose(self) -> bool {
        self.0 != 0
    }
}

impl BitAnd for CtMask {
    type Output = Self;
    #[inline]
    fn bitand(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }
}

impl BitOr for CtMask {
    type Output = Self;
    #[inline]
    fn bitor(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}

impl BitXor for CtMask {
    type Output = Self;
    #[inline]
    fn bitxor(self, other: Self) -> Self {
        Self(self.0 ^ other.0)
    }
}

impl Not for CtMask {
    type Output = Self;
    #[inline]
    fn not(self) -> Self {
        Self(!self.0)
    }
}

impl fmt::Debug for CtMask {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CtMask(..)")
    }
}

/// A Scalar whose arithmetic is constant time. See the module documentation.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct CtScalar<F: CtField, E: CtField>(Scalar<F, E>);

impl<F: CtField, E: CtField> CtScalar<F, E> {
    /// Takes a Scalar into constant-time handling.
    #[inline]
    pub const fn new(value: Scalar<F, E>) -> Self {
        Self(value)
    }

    /// The Scalar itself. The value leaves constant-time handling here.
    #[inline]
    pub const fn expose(self) -> Scalar<F, E> {
        self.0
    }
}

impl<F: CtField, E: CtField> From<Scalar<F, E>> for CtScalar<F, E> {
    #[inline]
    fn from(value: Scalar<F, E>) -> Self {
        Self(value)
    }
}

/// Prints no part of the value.
impl<F: CtField, E: CtField> fmt::Debug for CtScalar<F, E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CtScalar(..)")
    }
}

#[allow(private_bounds)]
impl<F: CtField, E: CtField> CtScalar<F, E>
where
    Scalar<F, E>: ScalarConstants,
{
    /// Zero.
    pub const ZERO: Self = Self(<Scalar<F, E> as ScalarConstants>::ZERO);
    /// One.
    pub const ONE: Self = Self(<Scalar<F, E> as ScalarConstants>::ONE);

    /// `a` where the mask is set, `b` where it is clear.
    #[inline]
    pub fn select(m: CtMask, a: Self, b: Self) -> Self {
        Self(Scalar::ct_pick(m.0, a.0, b.0))
    }

    /// The square: the same bits as `Scalar::square`.
    #[inline]
    pub fn square(self) -> Self {
        Self(self.0.square_ct())
    }

    /// The square root: the same bits as `Scalar::sqrt`.
    #[inline]
    pub fn sqrt(self) -> Self {
        Self(self.0.sqrt_ct())
    }

    /// The largest integer value not above this one: the same bits as `Scalar::floor`.
    #[inline]
    pub fn floor(self) -> Self {
        Self(self.0.floor_ct())
    }

    /// The smallest integer value not below this one: the same bits as `Scalar::ceil`.
    #[inline]
    pub fn ceil(self) -> Self {
        Self(self.0.ceil_ct())
    }

    /// The nearest integer value, a tie going to the even one: the same bits as `Scalar::round`.
    #[inline]
    pub fn round(self) -> Self {
        Self(self.0.round_ct())
    }

    /// Set where the two are equal, as `Scalar`'s `==` answers. Undefined, Infinity and same-side escaped values equal nothing, themselves included.
    #[inline]
    pub fn ct_eq(self, other: Self) -> CtMask {
        CtMask(mask(self.0.ct_order(&other.0) == 0))
    }

    /// Set where this is below `other`, as `Scalar`'s `<` answers.
    #[inline]
    pub fn ct_lt(self, other: Self) -> CtMask {
        CtMask(mask(self.0.ct_order(&other.0) == -1))
    }

    /// Set where this is above `other`, as `Scalar`'s `>` answers.
    #[inline]
    pub fn ct_gt(self, other: Self) -> CtMask {
        CtMask(mask(self.0.ct_order(&other.0) == 1))
    }

    /// Set where this is below or equal to `other`, as `Scalar`'s `<=` answers.
    #[inline]
    pub fn ct_le(self, other: Self) -> CtMask {
        let order = self.0.ct_order(&other.0);
        CtMask(mask(order == -1) | mask(order == 0))
    }

    /// Set where this is above or equal to `other`, as `Scalar`'s `>=` answers.
    #[inline]
    pub fn ct_ge(self, other: Self) -> CtMask {
        let order = self.0.ct_order(&other.0);
        CtMask(mask(order == 1) | mask(order == 0))
    }

    /// Set where the two have no order: `Scalar`'s `partial_cmp` answers `None`.
    #[inline]
    pub fn ct_unordered(self, other: Self) -> CtMask {
        CtMask(mask(self.0.ct_order(&other.0) == 2))
    }
}

macro_rules! ct_scalar_operator {
    ($op:ident, $method:ident, $assign:ident, $assign_method:ident, $kernel:ident) => {
        impl<F: CtField, E: CtField> $op for CtScalar<F, E>
        where
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Self;
            #[inline]
            fn $method(self, other: Self) -> Self {
                Self(self.0.$kernel(&other.0))
            }
        }

        impl<F: CtField, E: CtField> $assign for CtScalar<F, E>
        where
            Scalar<F, E>: ScalarConstants,
        {
            #[inline]
            fn $assign_method(&mut self, other: Self) {
                self.0 = self.0.$kernel(&other.0);
            }
        }
    };
}

ct_scalar_operator!(Add, add, AddAssign, add_assign, scalar_add_scalar_ct);
ct_scalar_operator!(Sub, sub, SubAssign, sub_assign, scalar_subtract_scalar_ct);
ct_scalar_operator!(Mul, mul, MulAssign, mul_assign, scalar_multiply_scalar_ct);
ct_scalar_operator!(Div, div, DivAssign, div_assign, scalar_divide_scalar_ct);

impl<F: CtField, E: CtField> Neg for CtScalar<F, E>
where
    Scalar<F, E>: ScalarConstants,
{
    type Output = Self;
    #[inline]
    fn neg(mut self) -> Self {
        self.0.scalar_negate_ct();
        self
    }
}

macro_rules! ct_scalar_integers {
    (signed: $($i:ty => $to:ident),*; unsigned: $($u:ty => $uto:ident),*) => {
        $(
            /// The same bits as `Scalar::from` of this integer.
            impl<F: CtField, E: CtField> From<$i> for CtScalar<F, E>
            where
                Scalar<F, E>: ScalarConstants,
            {
                #[inline]
                fn from(value: $i) -> Self {
                    let wide = value as i128;
                    let sign = wide >> 127;
                    Self(Scalar::ct_from_integer((wide ^ sign).wrapping_sub(sign) as u128, value < 0, value == <$i>::MIN, <$i>::BITS as isize))
                }
            }
        )*
        $(
            /// The same bits as `Scalar::from` of this integer.
            impl<F: CtField, E: CtField> From<$u> for CtScalar<F, E>
            where
                Scalar<F, E>: ScalarConstants,
            {
                #[inline]
                fn from(value: $u) -> Self {
                    Self(Scalar::ct_from_integer(value as u128, false, false, <$u>::BITS as isize))
                }
            }
        )*
        #[allow(private_bounds)]
        impl<F: CtField, E: CtField> CtScalar<F, E>
        where
            Scalar<F, E>: ScalarConstants,
        {
            $(
                /// This value as an integer, as the `Scalar` method of the same name answers: the floor of a value in range, the nearest end of the range past it.
                #[inline]
                pub fn $to(self) -> $i {
                    self.0.ct_to_integer()
                }
            )*
            $(
                /// This value as an integer, as the `Scalar` method of the same name answers: the floor of a value in range, the nearest end of the range past it.
                #[inline]
                pub fn $uto(self) -> $u {
                    self.0.ct_to_integer()
                }
            )*
        }
    };
}

ct_scalar_integers!(
    signed: i8 => to_i8, i16 => to_i16, i32 => to_i32, i64 => to_i64, i128 => to_i128, isize => to_isize;
    unsigned: u8 => to_u8, u16 => to_u16, u32 => to_u32, u64 => to_u64, u128 => to_u128, usize => to_usize
);

/// A Circle whose arithmetic is constant time. See the module documentation.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct CtCircle<F: CtField, E: CtField>(Circle<F, E>);

impl<F: CtField, E: CtField> CtCircle<F, E> {
    /// Takes a Circle into constant-time handling.
    #[inline]
    pub const fn new(value: Circle<F, E>) -> Self {
        Self(value)
    }

    /// The Circle itself. The value leaves constant-time handling here.
    #[inline]
    pub const fn expose(self) -> Circle<F, E> {
        self.0
    }

    /// `a` where the mask is set, `b` where it is clear.
    #[inline]
    pub fn select(m: CtMask, a: Self, b: Self) -> Self {
        Self(Circle {
            real: sel(m.0, a.0.real, b.0.real),
            imaginary: sel(m.0, a.0.imaginary, b.0.imaginary),
            exponent: sel(m.0, a.0.exponent, b.0.exponent),
        })
    }
}

impl<F: CtField, E: CtField> From<Circle<F, E>> for CtCircle<F, E> {
    #[inline]
    fn from(value: Circle<F, E>) -> Self {
        Self(value)
    }
}

/// Prints no part of the value.
impl<F: CtField, E: CtField> fmt::Debug for CtCircle<F, E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CtCircle(..)")
    }
}

#[allow(private_bounds)]
impl<F: CtField, E: CtField> CtCircle<F, E>
where
    Circle<F, E>: CircleConstants,
    Scalar<F, E>: ScalarConstants,
{
    /// Zero.
    pub const ZERO: Self = Self(<Circle<F, E> as CircleConstants>::ZERO);
    /// One.
    pub const ONE: Self = Self(<Circle<F, E> as CircleConstants>::ONE);
}

macro_rules! ct_circle_operator {
    ($op:ident, $method:ident, $assign:ident, $assign_method:ident, $kernel:ident) => {
        impl<F: CtField, E: CtField> $op for CtCircle<F, E>
        where
            Circle<F, E>: CircleConstants,
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Self;
            #[inline]
            fn $method(self, other: Self) -> Self {
                Self(self.0.$kernel(&other.0))
            }
        }

        impl<F: CtField, E: CtField> $assign for CtCircle<F, E>
        where
            Circle<F, E>: CircleConstants,
            Scalar<F, E>: ScalarConstants,
        {
            #[inline]
            fn $assign_method(&mut self, other: Self) {
                self.0 = self.0.$kernel(&other.0);
            }
        }
    };
}

ct_circle_operator!(Add, add, AddAssign, add_assign, circle_add_circle_ct);
ct_circle_operator!(Sub, sub, SubAssign, sub_assign, circle_subtract_circle_ct);
ct_circle_operator!(Mul, mul, MulAssign, mul_assign, circle_multiply_circle_ct);
ct_circle_operator!(Div, div, DivAssign, div_assign, circle_divide_circle_ct);

impl<F: CtField, E: CtField> Neg for CtCircle<F, E>
where
    Circle<F, E>: CircleConstants,
    Scalar<F, E>: ScalarConstants,
{
    type Output = Self;
    #[inline]
    fn neg(mut self) -> Self {
        self.0.circle_negate_ct();
        self
    }
}

macro_rules! ct_aliases {
    ($($scalar:ident $circle:ident $f:ty, $e:ty);* $(;)?) => {
        $(
            /// The constant-time Scalar of this fraction and exponent width.
            pub type $scalar = CtScalar<$f, $e>;
            /// The constant-time Circle of this fraction and exponent width.
            pub type $circle = CtCircle<$f, $e>;
        )*
    };
}

ct_aliases! {
    CtScalarF3E3 CtCircleF3E3 i8, i8;
    CtScalarF3E4 CtCircleF3E4 i8, i16;
    CtScalarF3E5 CtCircleF3E5 i8, i32;
    CtScalarF3E6 CtCircleF3E6 i8, i64;
    CtScalarF4E3 CtCircleF4E3 i16, i8;
    CtScalarF4E4 CtCircleF4E4 i16, i16;
    CtScalarF4E5 CtCircleF4E5 i16, i32;
    CtScalarF4E6 CtCircleF4E6 i16, i64;
    CtScalarF5E3 CtCircleF5E3 i32, i8;
    CtScalarF5E4 CtCircleF5E4 i32, i16;
    CtScalarF5E5 CtCircleF5E5 i32, i32;
    CtScalarF5E6 CtCircleF5E6 i32, i64;
    CtScalarF6E3 CtCircleF6E3 i64, i8;
    CtScalarF6E4 CtCircleF6E4 i64, i16;
    CtScalarF6E5 CtCircleF6E5 i64, i32;
    CtScalarF6E6 CtCircleF6E6 i64, i64;
}
