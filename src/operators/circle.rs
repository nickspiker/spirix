use crate::core::integer::*;
use crate::{operators::*, Circle, CircleConstants, Scalar, ScalarConstants};
use core::ops::*;
#[allow(private_bounds)]
impl<F: Integer, E: Integer> Circle<F, E>
where
    Circle<F, E>: CircleConstants,
    Scalar<F, E>: ScalarConstants,
{
    // Direct method that delegates to the Modulo trait with generic output
    pub fn modulo<N, O>(&self, rhs: N) -> O
    where
        Self: Modulo<N, Output = O>,
    {
        Modulo::modulo(self, rhs)
    }

    // Direct method that delegates to the Power trait
    pub fn pow<N>(&self, rhs: N) -> Self
    where
        Self: Power<N, Output = Self>,
    {
        Power::pow(self, rhs)
    }
}

impl<F: Integer, E: Integer> Neg for &Circle<F, E>
where
    Circle<F, E>: CircleConstants,
    Scalar<F, E>: ScalarConstants,
{
    type Output = Circle<F, E>;

    fn neg(self) -> Self::Output {
        let mut result = *self;
        result.circle_negate();
        result
    }
}

impl<F: Integer, E: Integer> Neg for &mut Circle<F, E>
where
    Circle<F, E>: CircleConstants,
    Scalar<F, E>: ScalarConstants,
{
    type Output = Circle<F, E>;

    fn neg(self) -> Self::Output {
        let mut result = *self;
        result.circle_negate();
        result
    }
}

impl<F: Integer, E: Integer> Neg for Circle<F, E>
where
    Circle<F, E>: CircleConstants,
    Scalar<F, E>: ScalarConstants,
{
    type Output = Circle<F, E>;

    fn neg(self) -> Self::Output {
        let mut result = self.clone();
        result.circle_negate();
        result
    }
}

// Implement unary operators (like Not)
macro_rules! impl_circle_unary_op {
    ($trait:ident, $method:ident, $circle_method:ident) => {
        // &Circle op
        impl<F: Integer, E: Integer> $trait for &Circle<F, E>
        where
            Circle<F, E>: CircleConstants,
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Circle<F, E>;
            fn $method(self) -> Self::Output {
                self.$circle_method()
            }
        }

        // &mut Circle op
        impl<F: Integer, E: Integer> $trait for &mut Circle<F, E>
        where
            Circle<F, E>: CircleConstants,
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Circle<F, E>;
            fn $method(self) -> Self::Output {
                self.$circle_method()
            }
        }

        // Circle op
        impl<F: Integer, E: Integer> $trait for Circle<F, E>
        where
            Circle<F, E>: CircleConstants,
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Circle<F, E>;
            fn $method(self) -> Self::Output {
                (&self).$circle_method()
            }
        }
    };
}

impl_circle_unary_op!(Not, not, not_circle);
