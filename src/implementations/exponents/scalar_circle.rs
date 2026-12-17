use crate::core::integer::*;
use crate::core::undefined::*;
use crate::{Circle, CircleConstants, Integer, Scalar, ScalarConstants};
#[allow(private_bounds)]
impl<F: Integer, E: Integer> Scalar<F, E>
where
    Circle<F, E>: CircleConstants,
    Scalar<F, E>: ScalarConstants,
{
    /// Raises a scalar to a complex power.
    ///
    /// Implements s^z (scalar raised to complex power) using the formula: s^z = exp(z * ln(s))
    ///
    /// # Special Cases:
    /// - Undefined or escaped values return appropriate undefined states
    /// - 0^0 returns the ZERO_POWER_ZERO undefined state
    /// - 0^z returns 0 if z has a positive real part
    /// - 0^z returns ZERO_NEGATIVE_POWER undefined state if z has a negative real part
    /// - Negative scalar bases return NEGATIVE_POWER undefined state (for complex exponents)
    ///
    /// # Parameters:
    /// - `self`: The scalar base
    /// - `exp`: The complex exponent
    ///
    /// # Returns:
    /// - A complex number representing s^z
    pub(crate) fn scalar_power_circle(&self, exp: &Circle<F, E>) -> Circle<F, E> {
        if !self.is_normal() || !exp.is_normal() {
            if self.is_undefined() {
                return Circle {
                    real: self.fraction,
                    imaginary: self.fraction,
                    exponent: self.exponent,
                };
            }
            if exp.is_undefined() {
                return *exp;
            }
            if self.is_zero() {
                if exp.real.is_positive() {
                    return Circle::<F, E>::ZERO;
                }

                let prefix: F = VANISHED_POWER.prefix.sa();
                return Circle {
                    real: prefix,
                    imaginary: prefix,
                    exponent: Self::ambiguous_exponent(),
                };
            }
            if self.exploded() {
                let prefix: F = TRANSFINITE_POWER.prefix.sa();
                return Circle {
                    real: prefix,
                    imaginary: prefix,
                    exponent: Self::ambiguous_exponent(),
                };
            }
            if self.vanished() {
                let prefix: F = VANISHED_POWER.prefix.sa();
                return Circle {
                    real: prefix,
                    imaginary: prefix,
                    exponent: Self::ambiguous_exponent(),
                };
            }
            // Positive normal base, exploded exponent on the real axis: the same case as Circle^Scalar with a positive real base (see real_power_exploded). A negative base, or an exponent off the real axis, cannot commit an angle and stays undefined.
            if self.is_normal() && self.is_positive() && exp.exploded() && exp.imaginary == F::zero() {
                return Circle::<F, E>::real_power_exploded(self, exp.real > F::zero());
            }
            if exp.exploded() {
                let prefix: F = POWER_TRANSFINITE.prefix.sa();
                return Circle {
                    real: prefix,
                    imaginary: prefix,
                    exponent: Self::ambiguous_exponent(),
                };
            }
            let prefix: F = POWER_VANISHED.prefix.sa();
            return Circle {
                real: prefix,
                imaginary: prefix,
                exponent: Self::ambiguous_exponent(),
            };
        }

        if self.is_negative() {
            let prefix: F = NEGATIVE_POWER.prefix.sa();
            return Circle {
                real: prefix,
                imaginary: prefix,
                exponent: Self::ambiguous_exponent(),
            };
        }

        // Check if exponent is real and integer for exact computation
        if exp.i().is_zero() && exp.r().is_integer() {
            return Circle::from(self.integer_power(&exp.r()));
        }

        (exp * self.ln()).exp()
    }
    /// Computes the logarithm of a scalar with a complex base.
    ///
    /// Implements log_z(s) (logarithm of scalar s with complex base z) using: log_z(s) = ln(s) / ln(z)
    ///
    /// # Special Cases:
    /// - Undefined or escaped values return appropriate undefined states
    /// - Exploded or vanished values return appropriate undefined states
    /// - log_z(0) returns ZERO_LOG undefined state
    /// - log_0(s) returns LOG_ZERO undefined state
    /// - log_z(negative) returns NEGATIVE_LOG undefined state
    ///
    /// # Parameters:
    /// - `self`: The scalar number to take the logarithm of
    /// - `base`: The complex base of the logarithm
    ///
    /// # Returns:
    /// - A complex number representing log_z(s)
    pub(crate) fn scalar_logarithm_circle(&self, base: &Circle<F, E>) -> Circle<F, E> {
        if !self.is_normal() || !base.is_normal() {
            if self.is_undefined() {
                return Circle {
                    real: self.fraction,
                    imaginary: self.fraction,
                    exponent: self.exponent,
                };
            }
            if base.is_undefined() {
                return *base;
            }

            if self.is_zero() {
                let prefix: F = NEGLIGIBLE_LOG.prefix.sa();
                return Circle {
                    real: prefix,
                    imaginary: prefix,
                    exponent: Self::ambiguous_exponent(),
                };
            }

            if base.is_zero() {
                let prefix: F = LOG_NEGLIGIBLE.prefix.sa();
                return Circle {
                    real: prefix,
                    imaginary: prefix,
                    exponent: Self::ambiguous_exponent(),
                };
            }
            if self.exploded() {
                let prefix: F = TRANSFINITE_LOG.prefix.sa();
                return Circle {
                    real: prefix,
                    imaginary: prefix,
                    exponent: Self::ambiguous_exponent(),
                };
            }
            if self.vanished() {
                let prefix: F = NEGLIGIBLE_LOG.prefix.sa();
                return Circle {
                    real: prefix,
                    imaginary: prefix,
                    exponent: Self::ambiguous_exponent(),
                };
            }
            if base.exploded() {
                let prefix: F = LOG_TRANSFINITE.prefix.sa();
                return Circle {
                    real: prefix,
                    imaginary: prefix,
                    exponent: Self::ambiguous_exponent(),
                };
            }
            if base.vanished() {
                let prefix: F = LOG_NEGLIGIBLE.prefix.sa();
                return Circle {
                    real: prefix,
                    imaginary: prefix,
                    exponent: Self::ambiguous_exponent(),
                };
            }
        }

        if self.is_negative() {
            let prefix: F = NEGATIVE_LOG.prefix.sa();
            return Circle {
                real: prefix,
                imaginary: prefix,
                exponent: Self::ambiguous_exponent(),
            };
        }

        self.ln() / base.ln()
    }
}
