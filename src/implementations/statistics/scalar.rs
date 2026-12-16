//! Statistical functions for Scalar types
use crate::{Integer, Scalar, ScalarConstants};

#[allow(private_bounds)]
impl<F: Integer, E: Integer> Scalar<F, E>
where
    Scalar<F, E>: ScalarConstants,
{
    /// Sigmoid (logistic) function: σ(x) = 1 / (1 + e^(-x))
    pub fn sigmoid(&self) -> Self {
        Self::ONE / (Self::ONE + (-self).exp())
    }
}
