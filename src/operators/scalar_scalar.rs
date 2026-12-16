use crate::core::integer::*;
use crate::{operators::*, Scalar, ScalarConstants};
use core::cmp::Ordering;
use core::ops::*;
macro_rules! impl_scalar_op {
    ($trait:ident, $method:ident, $scalar_method:ident) => {
        // &Scalar op Scalar
        impl<F: Integer, E: Integer> $trait<Scalar<F, E>> for &Scalar<F, E>
        where
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Scalar<F, E>;
            fn $method(self, rhs: Scalar<F, E>) -> Self::Output {
                self.$scalar_method(&rhs)
            }
        }

        // &mut Scalar op Scalar
        impl<F: Integer, E: Integer> $trait<Scalar<F, E>> for &mut Scalar<F, E>
        where
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Scalar<F, E>;
            fn $method(self, rhs: Scalar<F, E>) -> Self::Output {
                self.$scalar_method(&rhs)
            }
        }
        // &Scalar op &Scalar
        impl<F: Integer, E: Integer> $trait for &Scalar<F, E>
        where
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Scalar<F, E>;
            fn $method(self, rhs: Self) -> Self::Output {
                self.$scalar_method(rhs)
            }
        }

        // &Scalar op &mut Scalar
        impl<F: Integer, E: Integer> $trait<&mut Scalar<F, E>> for &Scalar<F, E>
        where
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Scalar<F, E>;
            fn $method(self, rhs: &mut Scalar<F, E>) -> Self::Output {
                self.$scalar_method(rhs)
            }
        }

        // &mut Scalar op &Scalar
        impl<F: Integer, E: Integer> $trait<&Scalar<F, E>> for &mut Scalar<F, E>
        where
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Scalar<F, E>;
            fn $method(self, rhs: &Scalar<F, E>) -> Self::Output {
                self.$scalar_method(rhs)
            }
        }

        // &mut Scalar op &mut Scalar
        impl<F: Integer, E: Integer> $trait for &mut Scalar<F, E>
        where
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Scalar<F, E>;
            fn $method(self, rhs: Self) -> Self::Output {
                self.$scalar_method(rhs)
            }
        }

        // Scalar op &Scalar
        impl<F: Integer, E: Integer> $trait<&Scalar<F, E>> for Scalar<F, E>
        where
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Scalar<F, E>;
            fn $method(self, rhs: &Scalar<F, E>) -> Self::Output {
                (&self).$scalar_method(rhs)
            }
        }

        // Scalar op &mut Scalar
        impl<F: Integer, E: Integer> $trait<&mut Scalar<F, E>> for Scalar<F, E>
        where
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Scalar<F, E>;
            fn $method(self, rhs: &mut Scalar<F, E>) -> Self::Output {
                (&self).$scalar_method(rhs)
            }
        }

        // Scalar op Scalar
        impl<F: Integer, E: Integer> $trait for Scalar<F, E>
        where
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Scalar<F, E>;
            fn $method(self, rhs: Self) -> Self::Output {
                (&self).$scalar_method(&rhs)
            }
        }
    };
}

impl_scalar_op!(Add, add, scalar_add_scalar);
impl_scalar_op!(Sub, sub, scalar_subtract_scalar);
impl_scalar_op!(Mul, mul, scalar_multiply_scalar);
impl_scalar_op!(Div, div, scalar_divide_scalar);
impl_scalar_op!(Rem, rem, scalar_modulus_scalar);

macro_rules! impl_scalar_assign_op {
    ($trait:ident, $method:ident, $scalar_method:ident) => {
        // Scalar op= &Scalar
        impl<F: Integer, E: Integer> $trait<&Scalar<F, E>> for Scalar<F, E>
        where
            Scalar<F, E>: ScalarConstants,
        {
            fn $method(&mut self, rhs: &Scalar<F, E>) {
                *self = self.$scalar_method(rhs);
            }
        }

        // Scalar op= &mut Scalar
        impl<F: Integer, E: Integer> $trait<&mut Scalar<F, E>> for Scalar<F, E>
        where
            Scalar<F, E>: ScalarConstants,
        {
            fn $method(&mut self, rhs: &mut Scalar<F, E>) {
                *self = self.$scalar_method(rhs);
            }
        }

        // Scalar op= Scalar
        impl<F: Integer, E: Integer> $trait<Scalar<F, E>> for Scalar<F, E>
        where
            Scalar<F, E>: ScalarConstants,
        {
            fn $method(&mut self, rhs: Scalar<F, E>) {
                *self = self.$scalar_method(&rhs);
            }
        }
    };
}

impl_scalar_assign_op!(AddAssign, add_assign, scalar_add_scalar);
impl_scalar_assign_op!(SubAssign, sub_assign, scalar_subtract_scalar);
impl_scalar_assign_op!(MulAssign, mul_assign, scalar_multiply_scalar);
impl_scalar_assign_op!(DivAssign, div_assign, scalar_divide_scalar);
impl_scalar_assign_op!(RemAssign, rem_assign, scalar_modulus_scalar);
macro_rules! impl_scalar_math_op {
    ($trait:ident, $method:ident, $scalar_method:ident) => {
        // Scalar op Scalar
        #[allow(private_bounds)]
        impl<F: Integer, E: Integer> $trait<Scalar<F, E>> for Scalar<F, E>
        where
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Scalar<F, E>;
            fn $method(&self, scalar: Scalar<F, E>) -> Self::Output {
                self.$scalar_method(&scalar)
            }
        }

        // Scalar op &Scalar
        #[allow(private_bounds)]
        impl<F: Integer, E: Integer> $trait<&Scalar<F, E>> for Scalar<F, E>
        where
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Scalar<F, E>;
            fn $method(&self, scalar: &Scalar<F, E>) -> Self::Output {
                self.$scalar_method(scalar)
            }
        }

        // Scalar op &mut Scalar
        #[allow(private_bounds)]
        impl<F: Integer, E: Integer> $trait<&mut Scalar<F, E>> for Scalar<F, E>
        where
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Scalar<F, E>;
            fn $method(&self, scalar: &mut Scalar<F, E>) -> Self::Output {
                self.$scalar_method(scalar)
            }
        }

        // &Scalar op Scalar
        #[allow(private_bounds)]
        impl<F: Integer, E: Integer> $trait<Scalar<F, E>> for &Scalar<F, E>
        where
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Scalar<F, E>;
            fn $method(&self, scalar: Scalar<F, E>) -> Self::Output {
                self.$scalar_method(&scalar)
            }
        }

        // &Scalar op &Scalar
        #[allow(private_bounds)]
        impl<F: Integer, E: Integer> $trait<&Scalar<F, E>> for &Scalar<F, E>
        where
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Scalar<F, E>;
            fn $method(&self, scalar: &Scalar<F, E>) -> Self::Output {
                self.$scalar_method(scalar)
            }
        }

        // &Scalar op &mut Scalar
        #[allow(private_bounds)]
        impl<F: Integer, E: Integer> $trait<&mut Scalar<F, E>> for &Scalar<F, E>
        where
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Scalar<F, E>;
            fn $method(&self, scalar: &mut Scalar<F, E>) -> Self::Output {
                self.$scalar_method(scalar)
            }
        }

        // &mut Scalar op Scalar
        #[allow(private_bounds)]
        impl<F: Integer, E: Integer> $trait<Scalar<F, E>> for &mut Scalar<F, E>
        where
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Scalar<F, E>;
            fn $method(&self, scalar: Scalar<F, E>) -> Self::Output {
                self.$scalar_method(&scalar)
            }
        }

        // &mut Scalar op &Scalar
        #[allow(private_bounds)]
        impl<F: Integer, E: Integer> $trait<&Scalar<F, E>> for &mut Scalar<F, E>
        where
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Scalar<F, E>;
            fn $method(&self, scalar: &Scalar<F, E>) -> Self::Output {
                self.$scalar_method(scalar)
            }
        }

        // &mut Scalar op &mut Scalar
        #[allow(private_bounds)]
        impl<F: Integer, E: Integer> $trait<&mut Scalar<F, E>> for &mut Scalar<F, E>
        where
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Scalar<F, E>;
            fn $method(&self, scalar: &mut Scalar<F, E>) -> Self::Output {
                self.$scalar_method(scalar)
            }
        }
    };
}

// Use the macro to implement Power and Logarithm traits
impl_scalar_math_op!(Power, pow, scalar_power_scalar);
impl_scalar_math_op!(Logarithm, log, scalar_logarithm_scalar);
macro_rules! impl_scalar_bitwise_op {
    ($trait:ident, $method:ident, $scalar_method:ident) => {
        // &Scalar op &Scalar
        impl<F: Integer, E: Integer> $trait for &Scalar<F, E>
        where
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Scalar<F, E>;
            fn $method(self, rhs: Self) -> Self::Output {
                self.$scalar_method(rhs)
            }
        }

        // &Scalar op &mut Scalar
        impl<F: Integer, E: Integer> $trait<&mut Scalar<F, E>> for &Scalar<F, E>
        where
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Scalar<F, E>;
            fn $method(self, rhs: &mut Scalar<F, E>) -> Self::Output {
                self.$scalar_method(rhs)
            }
        }

        // &mut Scalar op &Scalar
        impl<F: Integer, E: Integer> $trait<&Scalar<F, E>> for &mut Scalar<F, E>
        where
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Scalar<F, E>;
            fn $method(self, rhs: &Scalar<F, E>) -> Self::Output {
                self.$scalar_method(rhs)
            }
        }

        // &mut Scalar op &mut Scalar
        impl<F: Integer, E: Integer> $trait for &mut Scalar<F, E>
        where
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Scalar<F, E>;
            fn $method(self, rhs: Self) -> Self::Output {
                self.$scalar_method(rhs)
            }
        }

        // Scalar op &Scalar
        impl<F: Integer, E: Integer> $trait<&Scalar<F, E>> for Scalar<F, E>
        where
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Scalar<F, E>;
            fn $method(self, rhs: &Scalar<F, E>) -> Self::Output {
                (&self).$scalar_method(rhs)
            }
        }

        // Scalar op &mut Scalar
        impl<F: Integer, E: Integer> $trait<&mut Scalar<F, E>> for Scalar<F, E>
        where
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Scalar<F, E>;
            fn $method(self, rhs: &mut Scalar<F, E>) -> Self::Output {
                (&self).$scalar_method(rhs)
            }
        }
        // &Scalar op Scalar
        impl<F: Integer, E: Integer> $trait<Scalar<F, E>> for &Scalar<F, E>
        where
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Scalar<F, E>;
            fn $method(self, rhs: Scalar<F, E>) -> Self::Output {
                self.$scalar_method(&rhs)
            }
        }

        // &mut Scalar op Scalar
        impl<F: Integer, E: Integer> $trait<Scalar<F, E>> for &mut Scalar<F, E>
        where
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Scalar<F, E>;
            fn $method(self, rhs: Scalar<F, E>) -> Self::Output {
                self.$scalar_method(&rhs)
            }
        }
        // Scalar op Scalar
        impl<F: Integer, E: Integer> $trait for Scalar<F, E>
        where
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Scalar<F, E>;
            fn $method(self, rhs: Self) -> Self::Output {
                (&self).$scalar_method(&rhs)
            }
        }
    };
}
impl_scalar_bitwise_op!(BitAnd, bitand, aligned_and);
impl_scalar_bitwise_op!(BitOr, bitor, aligned_or);
impl_scalar_bitwise_op!(BitXor, bitxor, aligned_xor);

macro_rules! impl_scalar_bitwise_assign_op {
    ($trait:ident, $method:ident, $scalar_method:ident) => {
        // Scalar op= &Scalar
        impl<F: Integer, E: Integer> $trait<&Scalar<F, E>> for Scalar<F, E>
        where
            Scalar<F, E>: ScalarConstants,
        {
            fn $method(&mut self, rhs: &Scalar<F, E>) {
                *self = self.$scalar_method(rhs);
            }
        }

        // Scalar op= &mut Scalar
        impl<F: Integer, E: Integer> $trait<&mut Scalar<F, E>> for Scalar<F, E>
        where
            Scalar<F, E>: ScalarConstants,
        {
            fn $method(&mut self, rhs: &mut Scalar<F, E>) {
                *self = self.$scalar_method(rhs);
            }
        }

        // Scalar op= Scalar
        impl<F: Integer, E: Integer> $trait<Scalar<F, E>> for Scalar<F, E>
        where
            Scalar<F, E>: ScalarConstants,
        {
            fn $method(&mut self, rhs: Scalar<F, E>) {
                *self = self.$scalar_method(&rhs);
            }
        }
    };
}

// Implement bitwise assignment operators
impl_scalar_bitwise_assign_op!(BitAndAssign, bitand_assign, aligned_and);
impl_scalar_bitwise_assign_op!(BitOrAssign, bitor_assign, aligned_or);
impl_scalar_bitwise_assign_op!(BitXorAssign, bitxor_assign, aligned_xor);
impl<F: Integer, E: Integer> PartialEq for Scalar<F, E>
where
    Scalar<F, E>: ScalarConstants,
{
    fn eq(&self, other: &Self) -> bool {
        matches!(self.compare(other), Some(Ordering::Equal))
    }
}

// PartialEq implementation for different reference combinations
impl<F: Integer, E: Integer> PartialEq<&Scalar<F, E>> for Scalar<F, E>
where
    Scalar<F, E>: ScalarConstants,
{
    fn eq(&self, other: &&Self) -> bool {
        matches!(self.compare(*other), Some(Ordering::Equal))
    }
}

impl<F: Integer, E: Integer> PartialEq<Scalar<F, E>> for &Scalar<F, E>
where
    Scalar<F, E>: ScalarConstants,
{
    fn eq(&self, other: &Scalar<F, E>) -> bool {
        matches!(self.compare(other), Some(Ordering::Equal))
    }
}

// PartialOrd implementation
impl<F: Integer, E: Integer> PartialOrd for Scalar<F, E>
where
    Scalar<F, E>: ScalarConstants,
{
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.compare(other)
    }
}
// Scalar == &mut Scalar
impl<F: Integer, E: Integer> PartialEq<&mut Scalar<F, E>> for Scalar<F, E>
where
    Scalar<F, E>: ScalarConstants,
{
    fn eq(&self, other: &&mut Self) -> bool {
        matches!(self.compare(*other), Some(core::cmp::Ordering::Equal))
    }
}

// &mut Scalar == Scalar
impl<F: Integer, E: Integer> PartialEq<Scalar<F, E>> for &mut Scalar<F, E>
where
    Scalar<F, E>: ScalarConstants,
{
    fn eq(&self, other: &Scalar<F, E>) -> bool {
        matches!((*self).compare(other), Some(core::cmp::Ordering::Equal))
    }
}
// Value vs reference
impl<F: Integer, E: Integer> PartialOrd<&Scalar<F, E>> for Scalar<F, E>
where
    Scalar<F, E>: ScalarConstants,
{
    fn partial_cmp(&self, other: &&Scalar<F, E>) -> Option<core::cmp::Ordering> {
        self.compare(*other)
    }
}

// Reference vs value
impl<F: Integer, E: Integer> PartialOrd<Scalar<F, E>> for &Scalar<F, E>
where
    Scalar<F, E>: ScalarConstants,
{
    fn partial_cmp(&self, other: &Scalar<F, E>) -> Option<core::cmp::Ordering> {
        (*self).compare(other)
    }
}

// With mutable references (these are likely to be needed)
impl<F: Integer, E: Integer> PartialOrd<&mut Scalar<F, E>> for Scalar<F, E>
where
    Scalar<F, E>: ScalarConstants,
{
    fn partial_cmp(&self, other: &&mut Scalar<F, E>) -> Option<core::cmp::Ordering> {
        self.compare(*other)
    }
}

impl<F: Integer, E: Integer> PartialOrd<Scalar<F, E>> for &mut Scalar<F, E>
where
    Scalar<F, E>: ScalarConstants,
{
    fn partial_cmp(&self, other: &Scalar<F, E>) -> Option<core::cmp::Ordering> {
        (*self).compare(other)
    }
}
