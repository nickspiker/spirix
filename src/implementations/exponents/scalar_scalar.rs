use crate::core::integer::*;
use crate::core::undefined::*;
use crate::{Integer, Scalar, ScalarConstants};
#[allow(private_bounds)]
impl<F: Integer, E: Integer> Scalar<F, E>
where
    Scalar<F, E>: ScalarConstants,
{
    pub(crate) fn scalar_power_scalar(&self, exp: &Self) -> Self {
        if !self.is_normal() || !exp.is_normal() {
            if self.is_undefined() {
                return *self;
            }
            if exp.is_undefined() {
                return *exp;
            }
            // x^0 = 1 for any finite x (mathematical identity)
            if exp.is_zero() {
                return Self::ONE;
            }
            if self == 1 {
                return *self;
            }
            // Zero base: 0^0 = 1 (handled above); otherwise only the exponent's SIGN matters — 0^(+) = 0 and 0^(−) = ∞ — for any positive/negative exponent, normal or escaped.
            // (Without this, zero falls into the `is_negligible` catch-all below and 0^2 comes back undefined; a zero base is definite where a vanished base is not.)
            if self.is_zero() {
                return if exp.is_negative() {
                    Self::INFINITY
                } else {
                    Self::ZERO
                };
            }

            // Infinite base (single unsigned point, no orientation to lose): pure sign dominance — ∞^(+) = ∞, ∞^(−) = 0, for any positive/negative exponent, normal or escaped. (∞^0 = 1 returned above.) The old `exp.exponent.is_positive()` test predated AMBIG=0 and read stored positives for every |p| < 1, sending ∞^0.5 to ZERO.
            if self.is_infinite() {
                if exp.is_negative() {
                    return Self::ZERO;
                }
                return *self;
            }
            if exp.is_infinite() {
                if self.is_zero() {
                    return Self::ZERO;
                }
            }

            // Escaped BASE (vanished or exploded): an escaped value is m·2^E with the significand m (phase) known and the integer exponent E hidden past the range boundary. Resolve everything that stays determinate:
            //  - integer p:  (m·2^E)^p = m^p · 2^(pE) — pE is still an integer, still hidden, so class, two's-complement sign (parity), AND phase all survive. Route thru integer_power; the phase-preserving multiply chain does the work, and pow(x,n) ≡ x·…·x, x^1 ≡ x.
            //  - non-integer |p| > 1, positive base: class is determinate (tiny^p ≤ tiny, huge^p ≥ huge; p < 0 inverts thru the reciprocal), but the fractional part of pE bleeds into the significand with E unknown → canonical positive escaped (phase lost honestly).
            //  - non-integer 0 < |p| < 1: tiny^p can land back in normal range (2^-1000^0.01 = 2^-10) — class indeterminate → keep ℘⬇^ / ℘⬆^.
            //  - negative base, non-integer p: no real value, same as normals → ℘-^.
            //  - escaped exponent: magnitude dominance resolves a positive base (tiny^huge = tinier, etc.), but a transfinite exponent's parity is unknowable so a negative base can't commit a sign → ℘^⬆.
            //  - vanished exponent: p·lb(base) is a 0·∞ form → ℘^⬇. Infinite exponent: unsigned ∞ has no direction → ℘^⬆.
            if self.exploded() || self.vanished() {
                let base_exploded = self.exploded();
                if exp.is_normal() {
                    if exp.is_integer() {
                        return self.integer_power(exp);
                    }
                    if self.is_negative() {
                        return Self {
                            fraction: NEGATIVE_POWER.prefix.sa(),
                            exponent: Self::ambiguous_exponent(),
                        };
                    }
                    if exp.magnitude() > Self::ONE {
                        let result_exploded = if exp.is_positive() {
                            base_exploded
                        } else {
                            !base_exploded
                        };
                        return Self {
                            fraction: if result_exploded {
                                Self::pos_one_exploded()
                            } else {
                                Self::pos_one_vanished()
                            },
                            exponent: Self::ambiguous_exponent(),
                        };
                    }
                    return Self {
                        fraction: if base_exploded {
                            TRANSFINITE_POWER.prefix.sa()
                        } else {
                            VANISHED_POWER.prefix.sa()
                        },
                        exponent: Self::ambiguous_exponent(),
                    };
                }
                if exp.vanished() {
                    return Self {
                        fraction: POWER_VANISHED.prefix.sa(),
                        exponent: Self::ambiguous_exponent(),
                    };
                }
                if exp.is_infinite() || self.is_negative() {
                    return Self {
                        fraction: POWER_TRANSFINITE.prefix.sa(),
                        exponent: Self::ambiguous_exponent(),
                    };
                }
                // Positive escaped base, exploded exponent: pure magnitude dominance.
                let result_exploded = if exp.is_positive() {
                    base_exploded
                } else {
                    !base_exploded
                };
                return Self {
                    fraction: if result_exploded {
                        Self::pos_one_exploded()
                    } else {
                        Self::pos_one_vanished()
                    },
                    exponent: Self::ambiguous_exponent(),
                };
            }
            // Normal base, exploded exponent. A negative base needs the exponent's parity, which is past the range boundary with the rest of its magnitude → ℘^⬆. A positive base resolves by dominance, as an escaped base does above: b^p = 2^(p·lb b), and p·lb b is an exploded value whose sign is lb b's sign times p's, so the result explodes when the base is above one and the exponent positive (or below one and negative) and vanishes otherwise. The significand is lost with p's magnitude, so the result is the canonical positive escaped value. (A base of exactly one returned above.)
            if exp.exploded() {
                if self.is_negative() {
                    return Self {
                        fraction: POWER_TRANSFINITE.prefix.sa(),
                        exponent: Self::ambiguous_exponent(),
                    };
                }
                // Dominance is held to the range boundary, never assumed: |p| is past the largest normal, and b^p is monotone in p, so b^p is at least as far out as b^edge, with edge the largest normal of p's sign. If b^edge has already left the range, the result has, on the same side. If it has not (a base within a few last places of one on a type whose exponent cannot count its fraction, F7E3), the class is unknown and the result is undefined.
                let edge = if exp.is_positive() {
                    <Self as ScalarConstants>::MAX
                } else {
                    <Self as ScalarConstants>::MIN
                };
                let at_edge = (self.lb() * edge).powb();
                return Self {
                    fraction: if at_edge.exploded() {
                        Self::pos_one_exploded()
                    } else if at_edge.vanished() || at_edge.is_zero() {
                        Self::pos_one_vanished()
                    } else {
                        POWER_TRANSFINITE.prefix.sa()
                    },
                    exponent: Self::ambiguous_exponent(),
                };
            }
            if self.is_negative() {
                return Self {
                    fraction: NEGATIVE_POWER.prefix.sa(),
                    exponent: Self::ambiguous_exponent(),
                };
            }
            if exp.is_negligible() {
                return Self {
                    fraction: POWER_VANISHED.prefix.sa(),
                    exponent: Self::ambiguous_exponent(),
                };
            }
        }
        // Integer exponent is defined for ANY base sign — exponentiation by squaring keeps the sign correct ((-3)^2 = 9, (-3)^3 = -27).
        // This MUST come before rejecting negative bases, otherwise x^2 goes undefined for every x < 0.
        if exp.is_integer() {
            return self.integer_power(exp);
        }

        // Only a NON-integer (fractional / irrational) exponent of a negative base has no real value — e.g. (-2)^0.5.
        if self.is_negative() {
            return Self {
                fraction: NEGATIVE_POWER.prefix.sa(),
                exponent: Self::ambiguous_exponent(),
            };
        }

        // Positive base, non-integer exponent: logarithmic method.
        (exp * self.ln()).exp()
    }
    pub(crate) fn scalar_logarithm_scalar(&self, base: &Self) -> Self {
        // Undefined operands propagate their cause.
        if self.is_undefined() {
            return *self;
        }
        if base.is_undefined() {
            return *base;
        }
        // Base One is singular (ln 1 = 0), so log base 1 is undefined for any value.
        if base == 1 {
            return Self {
                fraction: LOG_ONE.prefix.sa(),
                exponent: Self::ambiguous_exponent(),
            };
        }
        // Domain violations, most-primary first: a non-positive VALUE is undefined regardless of base; then a negative BASE.
        // Escaped operands keep the magnitude-lost undefined the README specifies, but tagged with which operand (value vs base) escaped.
        if self.is_negative() {
            return Self {
                fraction: NEGATIVE_LOG.prefix.sa(), // ℘-@  log of negative value
                exponent: Self::ambiguous_exponent(),
            };
        }
        if base.is_negative() {
            return Self {
                fraction: LOG_NEGATIVE.prefix.sa(), // ℘@-  logarithm with negative base
                exponent: Self::ambiguous_exponent(),
            };
        }
        if self.exploded() {
            return Self {
                fraction: TRANSFINITE_LOG.prefix.sa(), // ℘⬆@  log of transfinite value
                exponent: Self::ambiguous_exponent(),
            };
        }
        if self.vanished() {
            return Self {
                fraction: NEGLIGIBLE_LOG.prefix.sa(), // ℘⬇@  log of negligible value
                exponent: Self::ambiguous_exponent(),
            };
        }
        if base.exploded() {
            return Self {
                fraction: LOG_TRANSFINITE.prefix.sa(), // ℘@⬆  logarithm with transfinite base
                exponent: Self::ambiguous_exponent(),
            };
        }
        if base.vanished() {
            return Self {
                fraction: LOG_NEGLIGIBLE.prefix.sa(), // ℘@⬇  logarithm with negligible base
                exponent: Self::ambiguous_exponent(),
            };
        }
        // Remaining operands are Zero, positive Normal, or Infinity. Change of base log_b(a) = lb(a) / lb(b) now resolves the definite limits exactly, because lb(0) = lb(∞) = ∞:
        //   log(0)     = ∞/lb(b) = ∞      log(∞)     = ∞/lb(b) = ∞
        //   log base 0 = lb(a)/∞ = 0      log base ∞ = lb(a)/∞ = 0
        self.lb() / base.lb()
    }

    pub(crate) fn integer_power(&self, n: &Self) -> Self {
        if n.is_zero() {
            return Self::ONE;
        }

        let mut result = Self::ONE;
        let mut base = if n.is_negative() {
            self.reciprocal()
        } else {
            *self
        };
        let mut exp = n.magnitude();
        // Two's-complement boundary: n = -2^MAX_EXP negates PAST the ceiling, so magnitude() escapes to exploded — and an exploded loop counter never reaches zero (exploded & 1 is ℘, exploded >> 1 is itself), hanging the squaring loop. The math is still definite: |n| is a power of two (even), so the sign is positive, and the magnitude resolves by |base| vs 1 dominance thru the (negative) exponent.
        // The same dominance decides every |n| at or past 2^(FRAC + EXP), and the squaring loop below runs once per bit of |n|: its logical exponent k reaches 2^(EXP-1) - 1, so a file-supplied exponent could pin the caller for 2^31 (F5E5) or effectively forever (F6E6, F7E7) iterations (SPX-01, 2026-11-03).
        // WHY: the cutoff k ≥ FRAC + EXP is where the loop can no longer change the answer, and below it the loop runs at most FRAC + EXP + 1 times.
        // PROOF: k ≥ FRAC makes |n| a multiple of 2^(k - FRAC + 1), hence even, so the sign is positive; |base| = 2^t with t ≠ 0 has |t| ≥ 2^-FRAC (the normals nearest 1 lie at least 2^-FRAC from it, and |lb(1 ± x)| > x), so |t·n| ≥ 2^-FRAC · 2^(FRAC + EXP) = 2^EXP, past every logical exponent the format holds (|k| < 2^(EXP-1)): |base|^n escapes exactly as the -2^MAX_EXP case does, and |base| = 1 stays 1.
        let huge = !exp.is_normal() || {
            let k: isize = (exp.exponent ^ Self::binade_origin()).saturate();
            k >= Self::fraction_bits() + Self::exponent_bits()
        };
        if huge {
            if base.is_undefined() {
                return base;
            }
            if base.is_zero() {
                return Self::ZERO; // 0^(2^MAX) = 0
            }
            if base.is_infinite() {
                return Self::INFINITY;
            }
            let mag = base.magnitude(); // base already carries the reciprocal for negative n
            if mag == 1 {
                return Self::ONE; // (±1)^(even) = 1
            }
            return if mag > Self::ONE {
                Self {
                    fraction: Self::pos_one_exploded(),
                    exponent: Self::ambiguous_exponent(),
                }
            } else {
                Self {
                    fraction: Self::pos_one_vanished(),
                    exponent: Self::ambiguous_exponent(),
                }
            };
        }

        while !exp.is_zero() {
            if (exp & Self::ONE) == 1 {
                result *= base;
            }
            base = base.square();
            exp = (exp >> 1u8).floor();
        }

        result
    }
}
