// operators/rust_circle.rs
use crate::constants::{CircleConstants, ScalarConstants};
use crate::{Circle, Integer, Scalar};
use core::ops::*;

// Rust primitive + Circle operations
macro_rules! impl_rust_add_circle {
    ($($t:ty),*) => {
        $(
impl<F: Integer, E: Integer> Add<&Circle<F, E>> for $t
            where
    Circle<F, E>: CircleConstants,
    Scalar<F, E>: ScalarConstants,
{
                type Output = Circle<F, E>;

                fn add(self, rhs: &Circle<F, E>) -> Self::Output {
                    let scalar_self = Scalar::<F, E>::from(self);
                    scalar_self.scalar_add_circle(rhs)
                }
            }

impl<F: Integer, E: Integer> Add<Circle<F, E>> for $t
            where
    Circle<F, E>: CircleConstants,
    Scalar<F, E>: ScalarConstants,
{
                type Output = Circle<F, E>;

                fn add(self, rhs: Circle<F, E>) -> Self::Output {
                    let scalar_self = Scalar::<F, E>::from(self);
                    scalar_self.scalar_add_circle(&rhs)
                }
            }
        )*
    }
}

macro_rules! impl_rust_sub_circle {
    ($($t:ty),*) => {
        $(
impl<F: Integer, E: Integer> Sub<&Circle<F, E>> for $t
            where
    Circle<F, E>: CircleConstants,
    Scalar<F, E>: ScalarConstants,
{
                type Output = Circle<F, E>;

                fn sub(self, rhs: &Circle<F, E>) -> Self::Output {
                    let scalar_self = Scalar::<F, E>::from(self);
                    scalar_self.scalar_subtract_circle(rhs)
                }
            }

impl<F: Integer, E: Integer> Sub<Circle<F, E>> for $t
            where
    Circle<F, E>: CircleConstants,
    Scalar<F, E>: ScalarConstants,
{
                type Output = Circle<F, E>;

                fn sub(self, rhs: Circle<F, E>) -> Self::Output {
                    let scalar_self = Scalar::<F, E>::from(self);
                    scalar_self.scalar_subtract_circle(&rhs)
                }
            }
        )*
    }
}

macro_rules! impl_rust_mul_circle {
    ($($t:ty),*) => {
        $(
impl<F: Integer, E: Integer> Mul<&Circle<F, E>> for $t
            where
    Circle<F, E>: CircleConstants,
    Scalar<F, E>: ScalarConstants,
{
                type Output = Circle<F, E>;

                fn mul(self, rhs: &Circle<F, E>) -> Self::Output {
                    let scalar_self = Scalar::<F, E>::from(self);
                    scalar_self.scalar_multiply_circle(rhs)
                }
            }

impl<F: Integer, E: Integer> Mul<Circle<F, E>> for $t
            where
    Circle<F, E>: CircleConstants,
    Scalar<F, E>: ScalarConstants,
{
                type Output = Circle<F, E>;

                fn mul(self, rhs: Circle<F, E>) -> Self::Output {
                    let scalar_self = Scalar::<F, E>::from(self);
                    scalar_self.scalar_multiply_circle(&rhs)
                }
            }
        )*
    }
}

macro_rules! impl_rust_div_circle {
    ($($t:ty),*) => {
        $(
impl<F: Integer, E: Integer> Div<&Circle<F, E>> for $t
            where
    Circle<F, E>: CircleConstants,
    Scalar<F, E>: ScalarConstants,
{
                type Output = Circle<F, E>;

                fn div(self, rhs: &Circle<F, E>) -> Self::Output {
                    let scalar_self = Scalar::<F, E>::from(self);
                    scalar_self.scalar_divide_circle(rhs)
                }
            }

impl<F: Integer, E: Integer> Div<Circle<F, E>> for $t
            where
    Circle<F, E>: CircleConstants,
    Scalar<F, E>: ScalarConstants,
{
                type Output = Circle<F, E>;

                fn div(self, rhs: Circle<F, E>) -> Self::Output {
                    let scalar_self = Scalar::<F, E>::from(self);
                    scalar_self.scalar_divide_circle(&rhs)
                }
            }
        )*
    }
}

macro_rules! impl_rust_rem_circle {
    ($($t:ty),*) => {
        $(
impl<F: Integer, E: Integer> Rem<&Circle<F, E>> for $t
            where
    Circle<F, E>: CircleConstants,
    Scalar<F, E>: ScalarConstants,
{
                type Output = Circle<F, E>;

                fn rem(self, rhs: &Circle<F, E>) -> Self::Output {
                    let scalar_self = Scalar::<F, E>::from(self);
                    scalar_self.scalar_modulus_circle(rhs)
                }
            }

impl<F: Integer, E: Integer> Rem<Circle<F, E>> for $t
            where
    Circle<F, E>: CircleConstants,
    Scalar<F, E>: ScalarConstants,
{
                type Output = Circle<F, E>;

                fn rem(self, rhs: Circle<F, E>) -> Self::Output {
                    let scalar_self = Scalar::<F, E>::from(self);
                    scalar_self.scalar_modulus_circle(&rhs)
                }
            }
        )*
    }
}

// Implement for all primitive types
impl_rust_add_circle!(i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize);
impl_rust_add_circle!(f32, f64);
impl_rust_sub_circle!(i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize);
impl_rust_sub_circle!(f32, f64);
impl_rust_mul_circle!(i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize);
impl_rust_mul_circle!(f32, f64);
impl_rust_div_circle!(i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize);
impl_rust_div_circle!(f32, f64);
impl_rust_rem_circle!(i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize);
impl_rust_rem_circle!(f32, f64);
