use crate::core::integer::*;
use crate::{operators::*, Circle, CircleConstants, Scalar, ScalarConstants};
use core::ops::*;

macro_rules! impl_scalar_op_circle {
    ($trait:ident, $method:ident, $scalar_method:ident) => {
        // &Scalar op &Circle
        impl<F: Integer, E: Integer> $trait<&Circle<F, E>> for &Scalar<F, E>
        where
            Circle<F, E>: CircleConstants,
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Circle<F, E>;
            fn $method(self, rhs: &Circle<F, E>) -> Self::Output {
                self.$scalar_method(rhs)
            }
        }

        // &Scalar op Circle
        impl<F: Integer, E: Integer> $trait<Circle<F, E>> for &Scalar<F, E>
        where
            Circle<F, E>: CircleConstants,
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Circle<F, E>;
            fn $method(self, rhs: Circle<F, E>) -> Self::Output {
                self.$scalar_method(&rhs)
            }
        }

        // &mut Scalar op &Circle
        impl<F: Integer, E: Integer> $trait<&Circle<F, E>> for &mut Scalar<F, E>
        where
            Circle<F, E>: CircleConstants,
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Circle<F, E>;
            fn $method(self, rhs: &Circle<F, E>) -> Self::Output {
                self.$scalar_method(rhs)
            }
        }

        // &mut Scalar op Circle
        impl<F: Integer, E: Integer> $trait<Circle<F, E>> for &mut Scalar<F, E>
        where
            Circle<F, E>: CircleConstants,
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Circle<F, E>;
            fn $method(self, rhs: Circle<F, E>) -> Self::Output {
                self.$scalar_method(&rhs)
            }
        }

        // Scalar op &Circle
        impl<F: Integer, E: Integer> $trait<&Circle<F, E>> for Scalar<F, E>
        where
            Circle<F, E>: CircleConstants,
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Circle<F, E>;
            fn $method(self, rhs: &Circle<F, E>) -> Self::Output {
                (&self).$scalar_method(rhs)
            }
        }

        // Scalar op Circle
        impl<F: Integer, E: Integer> $trait<Circle<F, E>> for Scalar<F, E>
        where
            Circle<F, E>: CircleConstants,
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Circle<F, E>;
            fn $method(self, rhs: Circle<F, E>) -> Self::Output {
                (&self).$scalar_method(&rhs)
            }
        }
    };
}

impl_scalar_op_circle!(Add, add, scalar_add_circle);
impl_scalar_op_circle!(Sub, sub, scalar_subtract_circle);
impl_scalar_op_circle!(Mul, mul, scalar_multiply_circle);
impl_scalar_op_circle!(Div, div, scalar_divide_circle);
impl_scalar_op_circle!(Rem, rem, scalar_modulus_circle);
#[allow(private_bounds)]
impl<F: Integer, E: Integer> Modulo<Circle<F, E>> for Scalar<F, E>
where
    Circle<F, E>: CircleConstants,
    Scalar<F, E>: ScalarConstants,
{
    type Output = Circle<F, E>;
    fn modulo(&self, circle: Circle<F, E>) -> Circle<F, E> {
        self.scalar_modulo_circle(&circle)
    }
}
macro_rules! impl_scalar_math_op_circle {
    ($trait:ident, $method:ident, $scalar_method:ident) => {
        // 1. Owned Scalar, Owned Circle
        #[allow(private_bounds)]
        impl<F: Integer, E: Integer> $trait<Circle<F, E>> for Scalar<F, E>
        where
            Circle<F, E>: CircleConstants,
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Circle<F, E>;
            fn $method(&self, circle: Circle<F, E>) -> Circle<F, E> {
                self.$scalar_method(&circle)
            }
        }

        // 2. Owned Scalar, Referenced Circle
        #[allow(private_bounds)]
        impl<F: Integer, E: Integer> $trait<&Circle<F, E>> for Scalar<F, E>
        where
            Circle<F, E>: CircleConstants,
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Circle<F, E>;
            fn $method(&self, circle: &Circle<F, E>) -> Circle<F, E> {
                self.$scalar_method(circle)
            }
        }

        // 3. Referenced Scalar, Owned Circle
        #[allow(private_bounds)]
        impl<F: Integer, E: Integer> $trait<Circle<F, E>> for &Scalar<F, E>
        where
            Circle<F, E>: CircleConstants,
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Circle<F, E>;
            fn $method(&self, circle: Circle<F, E>) -> Circle<F, E> {
                self.$scalar_method(&circle)
            }
        }

        // 4. Referenced Scalar, Referenced Circle
        #[allow(private_bounds)]
        impl<F: Integer, E: Integer> $trait<&Circle<F, E>> for &Scalar<F, E>
        where
            Circle<F, E>: CircleConstants,
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Circle<F, E>;
            fn $method(&self, circle: &Circle<F, E>) -> Circle<F, E> {
                self.$scalar_method(circle)
            }
        }
    };
}

// Use the macro to implement Power and Logarithm traits
impl_scalar_math_op_circle!(Power, pow, scalar_power_circle);
impl_scalar_math_op_circle!(Logarithm, log, scalar_logarithm_circle);
