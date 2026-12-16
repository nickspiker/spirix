use crate::core::integer::*;
use crate::{operators::*, Circle, CircleConstants, Scalar, ScalarConstants};
use core::ops::*;
macro_rules! impl_circle_op {
    ($trait:ident, $method:ident, $circle_method:ident) => {
        // &Circle op &Circle
        impl<F: Integer, E: Integer> $trait for &Circle<F, E>
        where
            Circle<F, E>: CircleConstants,
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Circle<F, E>;
            fn $method(self, rhs: Self) -> Self::Output {
                self.$circle_method(rhs)
            }
        }

        // &Circle op &mut Circle
        impl<F: Integer, E: Integer> $trait<&mut Circle<F, E>> for &Circle<F, E>
        where
            Circle<F, E>: CircleConstants,
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Circle<F, E>;
            fn $method(self, rhs: &mut Circle<F, E>) -> Self::Output {
                self.$circle_method(rhs)
            }
        }

        // &mut Circle op &Circle
        impl<F: Integer, E: Integer> $trait<&Circle<F, E>> for &mut Circle<F, E>
        where
            Circle<F, E>: CircleConstants,
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Circle<F, E>;
            fn $method(self, rhs: &Circle<F, E>) -> Self::Output {
                self.$circle_method(rhs)
            }
        }

        // &mut Circle op &mut Circle
        impl<F: Integer, E: Integer> $trait for &mut Circle<F, E>
        where
            Circle<F, E>: CircleConstants,
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Circle<F, E>;
            fn $method(self, rhs: Self) -> Self::Output {
                self.$circle_method(rhs)
            }
        }

        // Circle op &Circle
        impl<F: Integer, E: Integer> $trait<&Circle<F, E>> for Circle<F, E>
        where
            Circle<F, E>: CircleConstants,
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Circle<F, E>;
            fn $method(self, rhs: &Circle<F, E>) -> Self::Output {
                (&self).$circle_method(rhs)
            }
        }

        // Circle op &mut Circle
        impl<F: Integer, E: Integer> $trait<&mut Circle<F, E>> for Circle<F, E>
        where
            Circle<F, E>: CircleConstants,
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Circle<F, E>;
            fn $method(self, rhs: &mut Circle<F, E>) -> Self::Output {
                (&self).$circle_method(rhs)
            }
        }

        // Circle op Circle
        impl<F: Integer, E: Integer> $trait for Circle<F, E>
        where
            Circle<F, E>: CircleConstants,
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Circle<F, E>;
            fn $method(self, rhs: Self) -> Self::Output {
                (&self).$circle_method(&rhs)
            }
        }

        // &Circle op Circle
        impl<F: Integer, E: Integer> $trait<Circle<F, E>> for &Circle<F, E>
        where
            Circle<F, E>: CircleConstants,
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Circle<F, E>;
            fn $method(self, rhs: Circle<F, E>) -> Self::Output {
                self.$circle_method(&rhs)
            }
        }
    };
}

impl_circle_op!(Add, add, circle_add_circle);
impl_circle_op!(Sub, sub, circle_subtract_circle);
impl_circle_op!(Mul, mul, circle_multiply_circle);
impl_circle_op!(Div, div, circle_divide_circle);
impl_circle_op!(Rem, rem, circle_modulus_circle); // %

#[allow(private_bounds)]
impl<F: Integer, E: Integer> Modulo<Circle<F, E>> for Circle<F, E>
where
    Circle<F, E>: CircleConstants,
    Scalar<F, E>: ScalarConstants,
{
    type Output = Circle<F, E>;

    fn modulo(&self, rhs: Circle<F, E>) -> Self::Output {
        self.circle_modulo_circle(&rhs)
    }
}
#[allow(private_bounds)]
impl<F: Integer, E: Integer> Modulo<Circle<F, E>> for &Circle<F, E>
where
    Circle<F, E>: CircleConstants,
    Scalar<F, E>: ScalarConstants,
{
    type Output = Circle<F, E>;

    fn modulo(&self, rhs: Circle<F, E>) -> Self::Output {
        self.circle_modulo_circle(&rhs)
    }
}
#[allow(private_bounds)]
impl<F: Integer, E: Integer> Modulo<Circle<F, E>> for &mut Circle<F, E>
where
    Circle<F, E>: CircleConstants,
    Scalar<F, E>: ScalarConstants,
{
    type Output = Circle<F, E>;

    fn modulo(&self, rhs: Circle<F, E>) -> Self::Output {
        self.circle_modulo_circle(&rhs)
    }
}

macro_rules! impl_circle_assign_op {
    ($trait:ident, $method:ident, $circle_method:ident) => {
        // Circle op= &Circle
        impl<F: Integer, E: Integer> $trait<&Circle<F, E>> for Circle<F, E>
        where
            Circle<F, E>: CircleConstants,
            Scalar<F, E>: ScalarConstants,
        {
            fn $method(&mut self, rhs: &Circle<F, E>) {
                *self = self.$circle_method(rhs);
            }
        }

        // Circle op= &mut Circle
        impl<F: Integer, E: Integer> $trait<&mut Circle<F, E>> for Circle<F, E>
        where
            Circle<F, E>: CircleConstants,
            Scalar<F, E>: ScalarConstants,
        {
            fn $method(&mut self, rhs: &mut Circle<F, E>) {
                *self = self.$circle_method(rhs);
            }
        }

        // Circle op= Scalar
        impl<F: Integer, E: Integer> $trait<Circle<F, E>> for Circle<F, E>
        where
            Circle<F, E>: CircleConstants,
            Scalar<F, E>: ScalarConstants,
        {
            fn $method(&mut self, rhs: Circle<F, E>) {
                *self = self.$circle_method(&rhs);
            }
        }
    };
}

impl_circle_assign_op!(AddAssign, add_assign, circle_add_circle);
impl_circle_assign_op!(SubAssign, sub_assign, circle_subtract_circle);
impl_circle_assign_op!(MulAssign, mul_assign, circle_multiply_circle);
impl_circle_assign_op!(DivAssign, div_assign, circle_divide_circle);
impl_circle_assign_op!(RemAssign, rem_assign, circle_modulus_circle);
#[allow(private_bounds)]
impl<F: Integer, E: Integer> Power<Circle<F, E>> for Circle<F, E>
where
    Circle<F, E>: CircleConstants,
    Scalar<F, E>: ScalarConstants,
{
    type Output = Circle<F, E>;
    fn pow(&self, circle: Circle<F, E>) -> Self::Output {
        self.circle_power_circle(&circle)
    }
}

// Implement for &Circle -> Circle
#[allow(private_bounds)]
impl<F: Integer, E: Integer> Power<&Circle<F, E>> for Circle<F, E>
where
    Circle<F, E>: CircleConstants,
    Scalar<F, E>: ScalarConstants,
{
    type Output = Circle<F, E>;
    fn pow(&self, circle: &Circle<F, E>) -> Self::Output {
        self.circle_power_circle(circle)
    }
}

// Implement for Circle -> &Circle
#[allow(private_bounds)]
impl<F: Integer, E: Integer> Power<Circle<F, E>> for &Circle<F, E>
where
    Circle<F, E>: CircleConstants,
    Scalar<F, E>: ScalarConstants,
{
    type Output = Circle<F, E>;
    fn pow(&self, circle: Circle<F, E>) -> Self::Output {
        self.circle_power_circle(&circle)
    }
}

// Implement for &Circle -> &Circle
#[allow(private_bounds)]
impl<F: Integer, E: Integer> Power<&Circle<F, E>> for &Circle<F, E>
where
    Circle<F, E>: CircleConstants,
    Scalar<F, E>: ScalarConstants,
{
    type Output = Circle<F, E>;
    fn pow(&self, circle: &Circle<F, E>) -> Self::Output {
        self.circle_power_circle(circle)
    }
}
// &mut Circle op Circle
impl<F: Integer, E: Integer> Power<Circle<F, E>> for &mut Circle<F, E>
where
    Circle<F, E>: CircleConstants,
    Scalar<F, E>: ScalarConstants,
{
    type Output = Circle<F, E>;
    fn pow(&self, circle: Circle<F, E>) -> Self::Output {
        self.circle_power_circle(&circle)
    }
}

// &mut Circle op &mut Circle
impl<F: Integer, E: Integer> Power<&mut Circle<F, E>> for &mut Circle<F, E>
where
    Circle<F, E>: CircleConstants,
    Scalar<F, E>: ScalarConstants,
{
    type Output = Circle<F, E>;
    fn pow(&self, circle: &mut Circle<F, E>) -> Self::Output {
        self.circle_power_circle(circle)
    }
}
#[allow(private_bounds)]
impl<F: Integer, E: Integer> Logarithm<Circle<F, E>> for Circle<F, E>
where
    Circle<F, E>: CircleConstants,
    Scalar<F, E>: ScalarConstants,
{
    type Output = Circle<F, E>;
    fn log(&self, circle: Circle<F, E>) -> Self::Output {
        self.circle_logarithm_circle(&circle)
    }
}

// Implement for &Circle -> Circle
#[allow(private_bounds)]
impl<F: Integer, E: Integer> Logarithm<&Circle<F, E>> for Circle<F, E>
where
    Circle<F, E>: CircleConstants,
    Scalar<F, E>: ScalarConstants,
{
    type Output = Circle<F, E>;
    fn log(&self, circle: &Circle<F, E>) -> Self::Output {
        self.circle_logarithm_circle(circle)
    }
}

// Implement for Circle -> &Circle
#[allow(private_bounds)]
impl<F: Integer, E: Integer> Logarithm<Circle<F, E>> for &Circle<F, E>
where
    Circle<F, E>: CircleConstants,
    Scalar<F, E>: ScalarConstants,
{
    type Output = Circle<F, E>;
    fn log(&self, circle: Circle<F, E>) -> Self::Output {
        self.circle_logarithm_circle(&circle)
    }
}

// Implement for &Circle -> &Circle
#[allow(private_bounds)]
impl<F: Integer, E: Integer> Logarithm<&Circle<F, E>> for &Circle<F, E>
where
    Circle<F, E>: CircleConstants,
    Scalar<F, E>: ScalarConstants,
{
    type Output = Circle<F, E>;
    fn log(&self, circle: &Circle<F, E>) -> Self::Output {
        self.circle_logarithm_circle(circle)
    }
}
#[allow(private_bounds)]
impl<F: Integer, E: Integer> Logarithm<Circle<F, E>> for &mut Circle<F, E>
where
    Circle<F, E>: CircleConstants,
    Scalar<F, E>: ScalarConstants,
{
    type Output = Circle<F, E>;

    fn log(&self, rhs: Circle<F, E>) -> Self::Output {
        self.circle_logarithm_circle(&rhs)
    }
}

// &mut Circle op &mut Circle
impl<F: Integer, E: Integer> Logarithm<&mut Circle<F, E>> for &mut Circle<F, E>
where
    Circle<F, E>: CircleConstants,
    Scalar<F, E>: ScalarConstants,
{
    type Output = Circle<F, E>;
    fn log(&self, circle: &mut Circle<F, E>) -> Self::Output {
        self.circle_logarithm_circle(circle)
    }
}

macro_rules! impl_circle_bitwise_op {
    ($trait:ident, $method:ident, $circle_method:ident) => {
        // &Circle op &Circle
        impl<F: Integer, E: Integer> $trait for &Circle<F, E>
        where
            Circle<F, E>: CircleConstants,
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Circle<F, E>;
            fn $method(self, rhs: Self) -> Self::Output {
                self.$circle_method(rhs)
            }
        }

        // &Circle op &mut Circle
        impl<F: Integer, E: Integer> $trait<&mut Circle<F, E>> for &Circle<F, E>
        where
            Circle<F, E>: CircleConstants,
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Circle<F, E>;
            fn $method(self, rhs: &mut Circle<F, E>) -> Self::Output {
                self.$circle_method(rhs)
            }
        }

        // &mut Circle op &Circle
        impl<F: Integer, E: Integer> $trait<&Circle<F, E>> for &mut Circle<F, E>
        where
            Circle<F, E>: CircleConstants,
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Circle<F, E>;
            fn $method(self, rhs: &Circle<F, E>) -> Self::Output {
                self.$circle_method(rhs)
            }
        }

        // &mut Circle op &mut Circle
        impl<F: Integer, E: Integer> $trait for &mut Circle<F, E>
        where
            Circle<F, E>: CircleConstants,
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Circle<F, E>;
            fn $method(self, rhs: Self) -> Self::Output {
                self.$circle_method(rhs)
            }
        }

        // Circle op &Circle
        impl<F: Integer, E: Integer> $trait<&Circle<F, E>> for Circle<F, E>
        where
            Circle<F, E>: CircleConstants,
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Circle<F, E>;
            fn $method(self, rhs: &Circle<F, E>) -> Self::Output {
                (&self).$circle_method(rhs)
            }
        }

        // Circle op &mut Circle
        impl<F: Integer, E: Integer> $trait<&mut Circle<F, E>> for Circle<F, E>
        where
            Circle<F, E>: CircleConstants,
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Circle<F, E>;
            fn $method(self, rhs: &mut Circle<F, E>) -> Self::Output {
                (&self).$circle_method(rhs)
            }
        }

        // Circle op Circle
        impl<F: Integer, E: Integer> $trait for Circle<F, E>
        where
            Circle<F, E>: CircleConstants,
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Circle<F, E>;
            fn $method(self, rhs: Self) -> Self::Output {
                (&self).$circle_method(&rhs)
            }
        }
        // &Circle op Circle
        impl<F: Integer, E: Integer> $trait<Circle<F, E>> for &Circle<F, E>
        where
            Circle<F, E>: CircleConstants,
            Scalar<F, E>: ScalarConstants,
        {
            type Output = Circle<F, E>;
            fn $method(self, rhs: Circle<F, E>) -> Self::Output {
                self.$circle_method(&rhs)
            }
        }
    };
}

impl_circle_bitwise_op!(BitAnd, bitand, aligned_and);
impl_circle_bitwise_op!(BitOr, bitor, aligned_or);
impl_circle_bitwise_op!(BitXor, bitxor, aligned_xor);

macro_rules! impl_circle_bitwise_assign_op {
    ($trait:ident, $method:ident, $circle_method:ident) => {
        // Circle op= &Circle
        impl<F: Integer, E: Integer> $trait<&Circle<F, E>> for Circle<F, E>
        where
            Circle<F, E>: CircleConstants,
            Scalar<F, E>: ScalarConstants,
        {
            fn $method(&mut self, rhs: &Circle<F, E>) {
                *self = self.$circle_method(rhs);
            }
        }

        // Circle op= &mut Circle
        impl<F: Integer, E: Integer> $trait<&mut Circle<F, E>> for Circle<F, E>
        where
            Circle<F, E>: CircleConstants,
            Scalar<F, E>: ScalarConstants,
        {
            fn $method(&mut self, rhs: &mut Circle<F, E>) {
                *self = self.$circle_method(rhs);
            }
        }

        // Circle op= Circle
        impl<F: Integer, E: Integer> $trait<Circle<F, E>> for Circle<F, E>
        where
            Circle<F, E>: CircleConstants,
            Scalar<F, E>: ScalarConstants,
        {
            fn $method(&mut self, rhs: Circle<F, E>) {
                *self = self.$circle_method(&rhs);
            }
        }
    };
}

impl_circle_bitwise_assign_op!(BitAndAssign, bitand_assign, aligned_and);
impl_circle_bitwise_assign_op!(BitOrAssign, bitor_assign, aligned_or);
impl_circle_bitwise_assign_op!(BitXorAssign, bitxor_assign, aligned_xor);

impl<F: Integer, E: Integer> PartialEq for Circle<F, E>
where
    Circle<F, E>: CircleConstants,
    Scalar<F, E>: ScalarConstants,
{
    fn eq(&self, other: &Self) -> bool {
        self.equals(other)
    }
}
