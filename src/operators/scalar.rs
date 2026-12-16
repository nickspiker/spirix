use crate::core::integer::*;
use crate::{Circle, CircleConstants, Scalar, ScalarConstants};
use core::ops::*;

impl<F: Integer, E: Integer> Neg for &Scalar<F, E>
where
    Scalar<F, E>: ScalarConstants,
{
    type Output = Scalar<F, E>;

    fn neg(self) -> Self::Output {
        let mut result = *self;
        result.scalar_negate();
        result
    }
}

impl<F: Integer, E: Integer> Neg for &mut Scalar<F, E>
where
    Scalar<F, E>: ScalarConstants,
{
    type Output = Scalar<F, E>;

    fn neg(self) -> Self::Output {
        let mut result = *self;
        result.scalar_negate();
        result
    }
}

impl<F: Integer, E: Integer> Neg for Scalar<F, E>
where
    Scalar<F, E>: ScalarConstants,
{
    type Output = Scalar<F, E>;

    fn neg(self) -> Self::Output {
        let mut result = self;
        result.scalar_negate();
        result
    }
}

impl<F: Integer, E: Integer> Not for &Scalar<F, E>
where
    Scalar<F, E>: ScalarConstants,
{
    type Output = Scalar<F, E>;

    fn not(self) -> Self::Output {
        self.not_scalar()
    }
}

impl<F: Integer, E: Integer> Not for &mut Scalar<F, E>
where
    Scalar<F, E>: ScalarConstants,
{
    type Output = Scalar<F, E>;

    fn not(self) -> Self::Output {
        self.not_scalar()
    }
}

impl<F: Integer, E: Integer> Not for Scalar<F, E>
where
    Scalar<F, E>: ScalarConstants,
{
    type Output = Scalar<F, E>;

    fn not(self) -> Self::Output {
        self.not_scalar()
    }
}

#[allow(private_bounds)]
impl<F: Integer, E: Integer> Scalar<F, E>
where
    Circle<F, E>: CircleConstants,
    Scalar<F, E>: ScalarConstants,
{
    pub fn pow<N>(&self, rhs: N) -> Self
    where
        Self: crate::operators::Power<N, Output = Self>,
    {
        crate::operators::Power::pow(self, rhs)
    }
    pub fn log<N>(&self, rhs: N) -> Self
    where
        Self: crate::operators::Logarithm<N, Output = Self>,
    {
        crate::operators::Logarithm::log(self, rhs)
    }

    pub fn modulo<N, O>(&self, rhs: N) -> O
    where
        Self: crate::operators::Modulo<N, Output = O>,
    {
        crate::operators::Modulo::modulo(self, rhs)
    }
}
