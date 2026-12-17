// Add this to the implementations/powers/circle_circle.rs file

use crate::core::integer::*;
use crate::core::undefined::*;
use crate::{Circle, CircleConstants, Integer, Scalar, ScalarConstants};

#[allow(private_bounds)]
impl<F: Integer, E: Integer> Circle<F, E>
where
    Circle<F, E>: CircleConstants,
    Scalar<F, E>: ScalarConstants,
{
    pub(crate) fn circle_power_circle(&self, exp: &Self) -> Self {
        // A purely-real exponent is the scalar-exponent op: reroute so all of circle_power_scalar's resolutions (zero base, escaped base thru the multiply chain / rotation, ∞ base) apply uniformly.
        if exp.is_normal() && exp.i().is_zero() {
            return self.circle_power_scalar(&exp.r());
        }
        if !self.is_normal() || !exp.is_normal() {
            if self.is_undefined() {
                return *self;
            }
            if exp.is_undefined() {
                return *exp;
            }
            // z^0 = 1 for any finite z (0^0 = 1 included). The old code fell past this: a zero exponent has real = 0, so the is_positive test below sent 0^0 to ℘.
            if exp.is_zero() {
                return Self::ONE;
            }
            // Zero base, complex exponent w: 0^w = e^(w·ln 0) — magnitude by the sign of Re(w) (Circle components are plain two's complement, so the raw sign test is the right one). Re > 0 → 0, Re < 0 → ∞, Re = 0 (pure imaginary) → oscillates → ℘.
            if self.is_zero() {
                if exp.is_normal() {
                    if exp.real > F::zero() {
                        return Self::ZERO;
                    }
                    if exp.real < F::zero() {
                        return Self::INFINITY;
                    }
                }
                let prefix: F = VANISHED_POWER.prefix.sa();
                return Self {
                    real: prefix,
                    imaginary: prefix,
                    exponent: Self::ambiguous_exponent(),
                };
            }
            // Escaped base with a truly-complex exponent w = a+bi: the result angle contains b·ln|z| with ln|z| unknowable → ℘ regardless of a. (b = 0 was rerouted above.)
            if self.exploded() {
                let prefix: F = TRANSFINITE_POWER.prefix.sa();
                return Self {
                    real: prefix,
                    imaginary: prefix,
                    exponent: Self::ambiguous_exponent(),
                };
            }
            if self.vanished() {
                let prefix: F = VANISHED_POWER.prefix.sa();
                return Self {
                    real: prefix,
                    imaginary: prefix,
                    exponent: Self::ambiguous_exponent(),
                };
            }
            // Infinite base (single point, no angle to lose): magnitude by sign of Re(w).
            if self.is_infinite() && exp.is_normal() {
                if exp.real > F::zero() {
                    return Self::INFINITY;
                }
                if exp.real < F::zero() {
                    return Self::ZERO;
                }
            }
            // Normal base on the positive real axis, exploded exponent on the real axis: no angle on either side, so the result is on the positive real axis and its magnitude resolves by dominance (see real_power_exploded). An exploded exponent off the real axis leaves the angle Im(w)·ln|z| unknowable, and stays undefined below.
            if self.is_normal()
                && self.imaginary == F::zero()
                && self.real > F::zero()
                && exp.exploded()
                && exp.imaginary == F::zero()
            {
                return Self::real_power_exploded(&self.r(), exp.real > F::zero());
            }
            // Normal (or ∞ with Re(w) = 0) base, non-normal exponent: transfinite exponents (exploded/∞) → ℘^⬆; vanished exponent → ℘^⬇ (was a single ℘^⬇ catch-all that mislabeled the transfinite cases).
            let prefix: F = if exp.vanished() {
                POWER_VANISHED.prefix.sa()
            } else {
                POWER_TRANSFINITE.prefix.sa()
            };
            return Self {
                real: prefix,
                imaginary: prefix,
                exponent: Self::ambiguous_exponent(),
            };
        }

        let ln_z = self.ln();
        let w_ln_z = exp * ln_z;
        w_ln_z.exp()
    }

    /// Computes the logarithm of a complex number with a complex base.
    ///
    /// Implements log_b(z) (logarithm of complex z with complex base b) using: log_b(z) = ln(z) / ln(b)
    ///
    /// # Special Cases:
    /// - Undefined or escaped values return appropriate undefined states
    /// - Exploded or vanished values return appropriate undefined states
    /// - log_b(0) returns ZERO_LOG undefined state
    /// - log_0(z) returns LOG_ZERO undefined state
    ///
    /// # Parameters:
    /// - `self`: The complex number to take the logarithm of
    /// - `base`: The complex base of the logarithm
    ///
    /// # Returns:
    /// - A complex number representing log_b(z)
    pub(crate) fn circle_logarithm_circle(&self, base: &Self) -> Self {
        if !self.is_normal() || !base.is_normal() {
            if self.is_undefined() {
                return *self;
            }
            if base.is_undefined() {
                return *base;
            }
            if self.is_zero() {
                let prefix: F = NEGLIGIBLE_LOG.prefix.sa();
                return Self {
                    real: prefix,
                    imaginary: prefix,
                    exponent: Self::ambiguous_exponent(),
                };
            }

            if base.is_zero() {
                let prefix: F = LOG_NEGLIGIBLE.prefix.sa();
                return Self {
                    real: prefix,
                    imaginary: prefix,
                    exponent: Self::ambiguous_exponent(),
                };
            }
            if self.exploded() {
                let prefix: F = TRANSFINITE_LOG.prefix.sa();
                return Self {
                    real: prefix,
                    imaginary: prefix,
                    exponent: Self::ambiguous_exponent(),
                };
            }
            if self.vanished() {
                let prefix: F = NEGLIGIBLE_LOG.prefix.sa();
                return Self {
                    real: prefix,
                    imaginary: prefix,
                    exponent: Self::ambiguous_exponent(),
                };
            }
            if base.exploded() {
                let prefix: F = LOG_TRANSFINITE.prefix.sa();
                return Self {
                    real: prefix,
                    imaginary: prefix,
                    exponent: Self::ambiguous_exponent(),
                };
            }
            if base.vanished() {
                let prefix: F = LOG_NEGLIGIBLE.prefix.sa();
                return Self {
                    real: prefix,
                    imaginary: prefix,
                    exponent: Self::ambiguous_exponent(),
                };
            }
        }

        let ln_z = self.ln();
        let ln_base = base.ln();

        ln_z / ln_base
    }
}
