// operators/rust_scalar.rs
use crate::{operators::*, Integer, Scalar, ScalarConstants};
use core::ops::*;

// Rust primitive + Scalar (all reference combinations)
macro_rules! impl_rust_op_scalar {
    ($trait:ident, $method:ident, $scalar_method:ident, $($t:ty),*) => {
        $(
            // primitive op &Scalar
            impl<F: Integer, E: Integer> $trait<&Scalar<F, E>> for $t
            where
                Scalar<F, E>: ScalarConstants,
            {
                type Output = Scalar<F, E>;

                fn $method(self, rhs: &Scalar<F, E>) -> Self::Output {
                    let scalar_self = Scalar::<F, E>::from(self);
                    scalar_self.$scalar_method(rhs)
                }
            }

            // primitive op Scalar
            impl<F: Integer, E: Integer> $trait<Scalar<F, E>> for $t
            where
                Scalar<F, E>: ScalarConstants,
            {
                type Output = Scalar<F, E>;

                fn $method(self, rhs: Scalar<F, E>) -> Self::Output {
                    let scalar_self = Scalar::<F, E>::from(self);
                    scalar_self.$scalar_method(&rhs)
                }
            }

            // primitive op &mut Scalar
            impl<F: Integer, E: Integer> $trait<&mut Scalar<F, E>> for $t
            where
                Scalar<F, E>: ScalarConstants,
            {
                type Output = Scalar<F, E>;

                fn $method(self, rhs: &mut Scalar<F, E>) -> Self::Output {
                    let scalar_self = Scalar::<F, E>::from(self);
                    scalar_self.$scalar_method(rhs)
                }
            }
        )*
    }
}

// Implement for all primitive types and operations
impl_rust_op_scalar!(
    Add,
    add,
    scalar_add_scalar,
    i8,
    i16,
    i32,
    i64,
    i128,
    isize,
    u8,
    u16,
    u32,
    u64,
    u128,
    usize
);
impl_rust_op_scalar!(Add, add, scalar_add_scalar, f32, f64);
impl_rust_op_scalar!(
    Sub,
    sub,
    scalar_subtract_scalar,
    i8,
    i16,
    i32,
    i64,
    i128,
    isize,
    u8,
    u16,
    u32,
    u64,
    u128,
    usize
);
impl_rust_op_scalar!(Sub, sub, scalar_subtract_scalar, f32, f64);
impl_rust_op_scalar!(
    Mul,
    mul,
    scalar_multiply_scalar,
    i8,
    i16,
    i32,
    i64,
    i128,
    isize,
    u8,
    u16,
    u32,
    u64,
    u128,
    usize
);
impl_rust_op_scalar!(Mul, mul, scalar_multiply_scalar, f32, f64);
impl_rust_op_scalar!(
    Div,
    div,
    scalar_divide_scalar,
    i8,
    i16,
    i32,
    i64,
    i128,
    isize,
    u8,
    u16,
    u32,
    u64,
    u128,
    usize
);
impl_rust_op_scalar!(Div, div, scalar_divide_scalar, f32, f64);
impl_rust_op_scalar!(
    Rem,
    rem,
    scalar_modulus_scalar,
    i8,
    i16,
    i32,
    i64,
    i128,
    isize,
    u8,
    u16,
    u32,
    u64,
    u128,
    usize
);
impl_rust_op_scalar!(Rem, rem, scalar_modulus_scalar, f32, f64);

// Implement power operations for primitives
macro_rules! impl_rust_power_scalar {
    ($($t:ty),*) => {
        $(
            // primitive.pow(&Scalar)
            impl<F: Integer, E: Integer> Power<&Scalar<F, E>> for $t
            where
                Scalar<F, E>: ScalarConstants,
            {
                type Output = Scalar<F, E>;

                fn pow(&self, rhs: &Scalar<F, E>) -> Self::Output {
                    let scalar_self = Scalar::<F, E>::from(*self);
                    scalar_self.scalar_power_scalar(rhs)
                }
            }

            // primitive.pow(Scalar)
            impl<F: Integer, E: Integer> Power<Scalar<F, E>> for $t
            where
                Scalar<F, E>: ScalarConstants,
            {
                type Output = Scalar<F, E>;

                fn pow(&self, rhs: Scalar<F, E>) -> Self::Output {
                    let scalar_self = Scalar::<F, E>::from(*self);
                    scalar_self.scalar_power_scalar(&rhs)
                }
            }

            // primitive.pow(&mut Scalar)
            impl<F: Integer, E: Integer> Power<&mut Scalar<F, E>> for $t
            where
                Scalar<F, E>: ScalarConstants,
            {
                type Output = Scalar<F, E>;

                fn pow(&self, rhs: &mut Scalar<F, E>) -> Self::Output {
                    let scalar_self = Scalar::<F, E>::from(*self);
                    scalar_self.scalar_power_scalar(rhs)
                }
            }

            // Same pattern for logarithm primitive.log(&Scalar)
            impl<F: Integer, E: Integer> Logarithm<&Scalar<F, E>> for $t
            where
                Scalar<F, E>: ScalarConstants,
            {
                type Output = Scalar<F, E>;

                fn log(&self, rhs: &Scalar<F, E>) -> Self::Output {
                    let scalar_self = Scalar::<F, E>::from(*self);
                    scalar_self.scalar_logarithm_scalar(rhs)
                }
            }

            // primitive.log(Scalar)
            impl<F: Integer, E: Integer> Logarithm<Scalar<F, E>> for $t
            where
                Scalar<F, E>: ScalarConstants,
            {
                type Output = Scalar<F, E>;

                fn log(&self, rhs: Scalar<F, E>) -> Self::Output {
                    let scalar_self = Scalar::<F, E>::from(*self);
                    scalar_self.scalar_logarithm_scalar(&rhs)
                }
            }

            // primitive.log(&mut Scalar)
            impl<F: Integer, E: Integer> Logarithm<&mut Scalar<F, E>> for $t
            where
                Scalar<F, E>: ScalarConstants,
            {
                type Output = Scalar<F, E>;

                fn log(&self, rhs: &mut Scalar<F, E>) -> Self::Output {
                    let scalar_self = Scalar::<F, E>::from(*self);
                    scalar_self.scalar_logarithm_scalar(rhs)
                }
            }
        )*
    }
}

// Implement for all primitive types
impl_rust_power_scalar!(i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize);
impl_rust_power_scalar!(f32, f64);
// Comparison operations between Scalars and primitives should work? not sure why it doesn't
macro_rules! impl_scalar_cmp_rust {
    ($($t:ty),*) => {
        $(
            // Scalar == primitive
            impl<F: Integer, E: Integer> PartialEq<$t> for Scalar<F, E>
            where
                Scalar<F, E>: ScalarConstants,
            {
                fn eq(&self, other: &$t) -> bool {
                    let scalar_other = Scalar::<F, E>::from(*other);
                    matches!(self.compare(&scalar_other), Some(core::cmp::Ordering::Equal))
                }
            }

            // &Scalar == primitive
            impl<'a, F: Integer, E: Integer> PartialEq<$t> for &'a Scalar<F, E>
            where
                Scalar<F, E>: ScalarConstants,
            {
                fn eq(&self, other: &$t) -> bool {
                    let scalar_other = Scalar::<F, E>::from(*other);
                    matches!((*self).compare(&scalar_other), Some(core::cmp::Ordering::Equal))
                }
            }

            // &mut Scalar == primitive
            impl<'a, F: Integer, E: Integer> PartialEq<$t> for &'a mut Scalar<F, E>
            where
                Scalar<F, E>: ScalarConstants,
            {
                fn eq(&self, other: &$t) -> bool {
                    let scalar_other = Scalar::<F, E>::from(*other);
                    matches!((*self).compare(&scalar_other), Some(core::cmp::Ordering::Equal))
                }
            }

            // Scalar <=> primitive (PartialOrd)
            impl<F: Integer, E: Integer> PartialOrd<$t> for Scalar<F, E>
            where
                Scalar<F, E>: ScalarConstants + PartialEq<$t>,
            {
                fn partial_cmp(&self, other: &$t) -> Option<core::cmp::Ordering> {
                    let scalar_other = Scalar::<F, E>::from(*other);
                    self.compare(&scalar_other)
                }
            }

            // &Scalar <=> primitive
            impl<'a, F: Integer, E: Integer> PartialOrd<$t> for &'a Scalar<F, E>
            where
                Scalar<F, E>: ScalarConstants,
                &'a Scalar<F, E>: PartialEq<$t>,
            {
                fn partial_cmp(&self, other: &$t) -> Option<core::cmp::Ordering> {
                    let scalar_other = Scalar::<F, E>::from(*other);
                    (*self).compare(&scalar_other)
                }
            }

            // &mut Scalar <=> primitive
            impl<'a, F: Integer, E: Integer> PartialOrd<$t> for &'a mut Scalar<F, E>
            where
                Scalar<F, E>: ScalarConstants,
                &'a mut Scalar<F, E>: PartialEq<$t>,
            {
                fn partial_cmp(&self, other: &$t) -> Option<core::cmp::Ordering> {
                    let scalar_other = Scalar::<F, E>::from(*other);
                    (*self).compare(&scalar_other)
                }
            }
        )*
    }
}

// Implement for all primitive types
impl_scalar_cmp_rust!(i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize);
impl_scalar_cmp_rust!(f32, f64);

// Bitwise operations with primitives (primitive OP Scalar)
impl_rust_op_scalar!(
    BitAnd,
    bitand,
    aligned_and,
    i8,
    i16,
    i32,
    i64,
    i128,
    isize,
    u8,
    u16,
    u32,
    u64,
    u128,
    usize
);

impl_rust_op_scalar!(
    BitOr, bitor, aligned_or, i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize
);

impl_rust_op_scalar!(
    BitXor,
    bitxor,
    aligned_xor,
    i8,
    i16,
    i32,
    i64,
    i128,
    isize,
    u8,
    u16,
    u32,
    u64,
    u128,
    usize
);
