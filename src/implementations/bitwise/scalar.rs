use crate::core::integer::{Deflate, FullInt, Inflate, WideOps};
use crate::core::undefined::*;
use crate::implementations::bitwise::BitwiseOp;
use crate::{Integer, Scalar, ScalarConstants};
use crate::core::integer::Cast;
#[allow(private_bounds)]
impl<F: Integer, E: Integer> Scalar<F, E>
where
    Scalar<F, E>: ScalarConstants,
{
    /// Bitwise AND of two Scalars, aligned at the binary point.
    ///
    /// Two's complement AND extended to numbers with exponents: line the operands up at their binary points, AND the bit patterns, renormalize. Class-level behaviour follows from the boolean identities of zero and infinity, which are alignment-independent:
    ///
    /// - `[0] & X = [0]` — zero is the absorber (all-zeros erases every bit).
    /// - `[∞] & X = X` — infinity is the identity (all-ones leaves bits alone).
    /// - `[℘?] & X = [℘?]` — undefined propagates first to preserve the error cause.
    ///
    /// Escape operands (`[↓]`, `[↑]`) paired with a normal can't align their ambiguous exponent with a real one, so those pairings resolve to `[℘&]`.
    pub(crate) fn aligned_and(&self, other: &Scalar<F, E>) -> Scalar<F, E> {
        if !self.is_normal() || !other.is_normal() {
            if self.is_undefined() {
                return *self;
            }
            if other.is_undefined() {
                return *other;
            }
            // All-ones (infinity) is the identity for AND: [∞] & X = X.
            if self.is_infinite() {
                return *other;
            }
            if other.is_infinite() {
                return *self;
            }
            // All-zeros (zero) is the absorber for AND: [0] & X = [0].
            if self.is_zero() || other.is_zero() {
                return Self::ZERO;
            }
            if (self.exploded() && other.exploded())
                || (self.vanished() && other.vanished())
                || self.is_normal()
                || other.is_normal()
            {
                return Self {
                    fraction: AND.prefix.sa(),
                    exponent: Self::ambiguous_exponent(),
                };
            }
            if self.vanished() {
                if self.fraction.is_negative() {
                    return *other;
                }
                return Self::ZERO;
            }
            if other.fraction.is_negative() {
                return *self;
            }
            return Self::ZERO;
        }
        self.bitwise_normal(other, BitwiseOp::And)
    }

    /// Performs bitwise OR on two Scalars after aligning their fractions by exponent.
    pub(crate) fn aligned_or(&self, other: &Scalar<F, E>) -> Scalar<F, E> {
        if !self.is_normal() || !other.is_normal() {
            if self.is_undefined() {
                return *self;
            }
            if other.is_undefined() {
                return *other;
            }
            // Infinity's fraction is all-ones; OR with anything stays all-ones.
            if self.is_infinite() || other.is_infinite() {
                return Self::INFINITY;
            }
            if self.is_zero() {
                return *other;
            }
            if other.is_zero() {
                return *self;
            }
            if (self.exploded() && other.exploded())
                || (self.vanished() && other.vanished())
                || self.is_normal()
                || other.is_normal()
            {
                return Self {
                    fraction: OR.prefix.sa(),
                    exponent: Self::ambiguous_exponent(),
                };
            }
            if self.exploded() {
                if other.is_negative() {
                    return *other;
                }
                return *self;
            }
            if self.is_negative() {
                return *self;
            }
            return *other;
        }
        self.bitwise_normal(other, BitwiseOp::Or)
    }

    /// Bitwise XOR of two Scalars, aligned at the binary point.
    ///
    /// `[0]` is the identity; `[∞]` inverts (NOT). Both are alignment-independent. Escape operands (`[↓]`, `[↑]`) paired with a normal produce `[℘⊻]` because ambiguous exponents can't align with real ones. At the shared ambiguous frame, `[↓] ⊻ [↑]` collapses to `[↑]` (opposite-rank bit patterns always XOR to N-1); same-class escape pairings are `[℘⊻]`.
    pub(crate) fn aligned_xor(&self, other: &Scalar<F, E>) -> Scalar<F, E> {
        if !self.is_normal() || !other.is_normal() {
            // Undefined propagates first.
            if self.is_undefined() {
                return *self;
            }
            if other.is_undefined() {
                return *other;
            }
            // Zero is the identity.
            if self.is_zero() {
                return *other;
            }
            if other.is_zero() {
                return *self;
            }
            // Infinity (all-ones) inverts the other operand.
            if self.is_infinite() {
                return other.not_scalar();
            }
            if other.is_infinite() {
                return self.not_scalar();
            }
            // Escape-with-normal or same-class escapes: ambiguous → [℘⊻].
            if (self.exploded() && other.exploded())
                || (self.vanished() && other.vanished())
                || self.is_normal()
                || other.is_normal()
            {
                return Self {
                    fraction: XOR.prefix.sa(),
                    exponent: Self::ambiguous_exponent(),
                };
            }
            // Remaining case: one is vanished, the other is exploded. XOR always yields exploded with sign = sign(exploded) XOR sign(vanished).
            if self.exploded() {
                if other.is_negative() {
                    return self.not_scalar();
                }
                return *self;
            }
            if self.is_negative() {
                return other.not_scalar();
            }
            return *other;
        }
        self.bitwise_normal(other, BitwiseOp::Xor)
    }

    /// Generic normal-path bitwise operation. Inflates both operands, aligns by exponent, applies the op in wide effective space, then normalizes and deflates.
    fn bitwise_normal(&self, other: &Scalar<F, E>, op: BitwiseOp) -> Scalar<F, E> {
        // Magnitude-dominant operand. Unsigned compare on AMBIG=0 stored exp matches cyclic-magnitude order.
        let (big, small) = if self.exponent.into_unsigned() > other.exponent.into_unsigned() {
            (self, other)
        } else {
            (other, self)
        };
        // The gap as a count: the wrapped difference read unsigned is the distance between the two cycle positions, exact at any width of E against F. (Read signed it turns negative past E::MAX, which a fraction wider than E's range still spans.)
        let shift: isize = big.exponent.wrapping_sub(&small.exponent).into_unsigned().saturate();
        if shift >= Self::fraction_bits() {
            return Self::bitwise_no_overlap(big, small, op);
        }
        let mut big_w = big.fraction.inflate(true);
        big_w.w_shl_assign(shift);
        let small_w = small.fraction.inflate(true);
        let result = match op {
            BitwiseOp::And => big_w.w_and(small_w),
            BitwiseOp::Or => big_w.w_or(small_w),
            BitwiseOp::Xor => big_w.w_xor(small_w),
        };
        if result.w_is_zero() {
            return Self {
                fraction: F::zero(),
                exponent: Self::ambiguous_exponent(),
            };
        }
        let leading = result.leading_same();
        let delta: isize = Self::fraction_bits().wrapping_sub(leading);
        // The result's cycle position, in the exponent's double width: the delta is counted in fraction bits and need not fit E itself. Below the lowest normal position (onto the ambiguous slot or past it) the result has vanished.
        let w_delta: <E as Inflate>::Wide = delta.as_();
        let offset_pos = small.exponent.cycle_widen().w_add(w_delta);
        let underflowed = offset_pos < Self::min_exponent().cycle_widen();
        let offset: E = offset_pos.deflate();
        if underflowed {
            // Result magnitude smaller than MIN_EXP permits. Produce vanished (N-2) with the result's sign, not exploded (N-1).
            return Self {
                fraction: result
                    .w_shl(leading.wrapping_sub(2))
                    .w_shr(Self::fraction_bits())
                    .deflate(),
                exponent: Self::ambiguous_exponent(),
            };
        }
        Self {
            fraction: result.w_shl(leading).w_shr(Self::fraction_bits()).deflate(),
            exponent: offset,
        }
    }

    /// Bitwise result when operands don't overlap after alignment. Sign of `small` determines whether the high bits are all-ones (negative) or all-zeros (positive).
    fn bitwise_no_overlap(big: &Scalar<F, E>, small: &Scalar<F, E>, op: BitwiseOp) -> Scalar<F, E> {
        match op {
            BitwiseOp::And => {
                if small.is_negative() {
                    *big
                } else {
                    Self::ZERO
                }
            }
            BitwiseOp::Or => {
                if small.is_negative() {
                    *small
                } else {
                    *big
                }
            }
            BitwiseOp::Xor => {
                if small.is_negative() {
                    big.not_scalar()
                } else {
                    *big
                }
            }
        }
    }

    pub(crate) fn not_scalar(&self) -> Scalar<F, E> {
        if self.is_undefined() {
            return *self;
        }
        Self {
            fraction: !self.fraction,
            exponent: self.exponent,
        }
    }

    #[doc(hidden)] // Implementation behind the << / >> operators, exposed for the FPGA test-vector tooling — use the operators.
    pub fn scalar_shl_integer(&self, shift: &E) -> Scalar<F, E> {
        if !self.is_normal() {
            return *self;
        }
        // AMBIG=0 native: stored_pos = pa + shift (cycle-widened). shift is a signed E-typed amount → sign_extend. pa is a cycle position → cycle_widen.
        let pa = self.exponent.cycle_widen();
        let w_shift = shift.sign_extend();
        let stored_pos = pa.w_add(w_shift);
        let max_pos = Self::max_exponent().cycle_widen();
        let min_pos = Self::min_exponent().cycle_widen();
        // N0 sign: MSB=1 stored → positive value, MSB=0 → negative. `is_negative` on stored is true when MSB=1, so invert for the "is the value negative?" bit.
        let neg = !self.fraction.is_negative();
        if stored_pos > max_pos {
            return Self {
                fraction: if neg {
                    Self::neg_one_exploded()
                } else {
                    Self::pos_one_exploded()
                },
                exponent: Self::ambiguous_exponent(),
            };
        }
        if stored_pos < min_pos {
            return Self {
                fraction: if neg {
                    Self::neg_one_vanished()
                } else {
                    Self::pos_one_vanished()
                },
                exponent: Self::ambiguous_exponent(),
            };
        }
        Self {
            fraction: self.fraction,
            exponent: stored_pos.deflate(),
        }
    }

    #[doc(hidden)] // Implementation behind the << / >> operators, exposed for the FPGA test-vector tooling — use the operators.
    pub fn scalar_shr_integer(&self, shift: &E) -> Scalar<F, E> {
        if !self.is_normal() {
            return *self;
        }
        // AMBIG=0 native: stored_pos = pa - shift (cycle-widened). Same shape as shl with sign flipped on the shift.
        let pa = self.exponent.cycle_widen();
        let w_shift = shift.sign_extend();
        let stored_pos = pa.w_sub(w_shift);
        let max_pos = Self::max_exponent().cycle_widen();
        let min_pos = Self::min_exponent().cycle_widen();
        let neg = !self.fraction.is_negative();
        if stored_pos > max_pos {
            return Self {
                fraction: if neg {
                    Self::neg_one_exploded()
                } else {
                    Self::pos_one_exploded()
                },
                exponent: Self::ambiguous_exponent(),
            };
        }
        if stored_pos < min_pos {
            return Self {
                fraction: if neg {
                    Self::neg_one_vanished()
                } else {
                    Self::pos_one_vanished()
                },
                exponent: Self::ambiguous_exponent(),
            };
        }
        Self {
            fraction: self.fraction,
            exponent: stored_pos.deflate(),
        }
    }
}
