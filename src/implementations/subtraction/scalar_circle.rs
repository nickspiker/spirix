use crate::core::integer::Cast;
use crate::core::integer::*;
use crate::core::undefined::*;
use crate::{Circle, CircleConstants, Integer, Scalar, ScalarConstants};
#[allow(private_bounds)]
impl<F: Integer, E: Integer> Scalar<F, E>
where
    Circle<F, E>: CircleConstants,
    Scalar<F, E>: ScalarConstants,
{
    /// Subtracts a Circle from this Scalar
    ///
    /// # Description
    ///
    /// Performs subtraction between a Scalar and a Circle, with the Scalar value becoming the real component and the negative of the Circle's imaginary component becoming the imaginary component of the result. Returns a finite Circle unless the result exceeds representable range, in which case it may return an exploded or vanished Circle.
    ///
    /// Subtraction process:
    /// 0. Checks for any escaped (vanished, exploded or undefined) values and handles these first
    /// 1. Checks for Zeros and returns the appropriate result
    /// 2. Aligns fractions by shifting the smaller value right based on exponent difference
    /// 3. Subtracts the Circle's real component from the Scalar and negates the Circle's imaginary component
    /// 4. Normalizes result and adjusts exponent, considering both components
    /// 5. Escapes for underflow if necessary, overflow is naturally handled by escaped exponent alignment
    ///
    /// # Returns
    ///
    /// - `[℘ ]` ➔ `[℘ ]` First undefined state encountered
    /// - `[↑]` - `[↑]` ➔ `[℘ ↑-↑]` Undefined exploded minus exploded state
    /// - `[↑]` - `[#]` ➔ `[℘ ↑-]` Undefined exploded minus finite state
    /// - `[#]` - `[↑]` ➔ `[℘ -↑]` Undefined finite minus exploded state
    /// - `[↓]` - `[↓]` ➔ `[℘ ↓-↓]` Undefined vanished minus vanished state
    /// - `[↓]` - `[#]` ➔ `[-#, -#i]` Negative of the Circle with negated imaginary component
    /// - `[#]` - `[↓]` ➔ `[#, 0i]` The Scalar as real part, zero imaginary
    /// - `[0]` - `[#]` ➔ `[-#r, -#i]` Negative of the Circle
    /// - `[#]` - `[0]` ➔ `[#, 0i]` The Scalar as real part, zero imaginary
    /// - `[#]` - `[#]` ➔ `[#]` or `[↑]` or `[↓]` A finite, exploded or vanished Circle
    ///
    /// # Examples
    ///
    /// ```rust
    /// use spirix::{Circle, CircleF6E4, Scalar, ScalarF6E4};
    ///
    /// // Subtracting a Circle from a Scalar: 15 - (-5 + 4i) = 20 - 4i
    /// let a = Scalar::<i64, i16>::from(15_i64);
    /// let b = Circle::<i64, i16>::from((-5_i64, 4_i64));
    /// let diff = a - b;
    /// assert!(diff.r() == 20_i64);
    /// assert!(diff.i() == -4_i64);
    ///
    /// // Subtracting with Zero
    /// assert!(ScalarF6E4::ZERO - b == -b);
    ///
    /// // Subtraction with exploded values
    /// let huge: CircleF6E4 = CircleF6E4::MAX * 4_i64;
    /// assert!(huge.exploded());
    /// assert!((a - huge).is_undefined());
    /// ```
    pub(crate) fn scalar_subtract_circle(&self, circle: &Circle<F, E>) -> Circle<F, E> {
        if self.is_normal() && circle.is_normal() {
            // AMBIG=0 unified pipeline. Scalar - Circle: self is Scalar (N0→N1), other is Circle (N1).
            let self_is_big = self.exponent.into_unsigned() > circle.exponent.into_unsigned();
            let (big_exp, small_exp) = if self_is_big {
                (self.exponent, circle.exponent)
            } else {
                (circle.exponent, self.exponent)
            };
            let exp_diff = big_exp.wrapping_sub(&small_exp);
            // The gap as a count, not as an E: a fraction's width need not fit the exponent type (256 bits against an i8), and the wrapped difference read signed turns negative past E::MAX.
            let shift: isize = exp_diff.into_unsigned().saturate();
            // The sum is formed in half the Circle's unit. A Scalar keeps one more bit than a Circle component does (its sign is implicit, a component's is stored), so the Scalar enters with every bit it has and the Circle's components are doubled to meet it; nothing is rounded before the sum exists.
            //
            // Alignment in the double-width workspace: in half-units either operand reaches 2^FRAC, which leaves FRAC - 2 bits of headroom, so the big operand is raised by the gap up to that, and past that the small one comes down the rest of the way. Coming down is an arithmetic shift, a floor, and a floor added to an integer is the floor of the sum: each component is the floored exact sum at every gap.
            let headroom = Self::fraction_bits().wrapping_sub(2);
            let raise = if shift < headroom { shift } else { headroom };
            let lower = shift.wrapping_sub(raise);
            // self - circle: when self is big, big_aligned_scalar - small_circle; when circle is big, small_scalar_native - big_aligned_circle.
            let (big_r, big_i, small_r, small_i) = if self_is_big {
                (
                    self.fraction.inflate(true).w_shl(raise),
                    F::zero().sign_extend(),
                    circle.real.sign_extend().w_shl(1),
                    circle.imaginary.sign_extend().w_shl(1),
                )
            } else {
                (
                    circle.real.sign_extend().w_shl(1).w_shl(raise),
                    circle.imaginary.sign_extend().w_shl(1).w_shl(raise),
                    self.fraction.inflate(true),
                    F::zero().sign_extend(),
                )
            };
            // The operand that comes down is floored as it enters the sum: taken from big it enters negated, so it is negated before the shift (big - small = big + floor(-small)).
            let (result_r, result_i) = if self_is_big {
                (big_r.w_add(small_r.w_neg().w_shr(lower)), big_i.w_add(small_i.w_neg().w_shr(lower)))
            } else {
                (small_r.w_shr(lower).w_sub(big_r), small_i.w_shr(lower).w_sub(big_i))
            };

            if result_r.w_is_zero() && result_i.w_is_zero() {
                return Circle::<F, E>::ZERO;
            }

            let leading_r = result_r.leading_same();
            let leading_i = result_i.leading_same();
            let leading = leading_r.min(leading_i);

            let fb = Self::fraction_bits();
            let delta: isize = fb.wrapping_sub(leading).wrapping_add(1);

            let shl_amount = leading.wrapping_sub(fb).wrapping_sub(1);
            let canonical_r = if shl_amount >= 0 {
                result_r.w_shl(shl_amount)
            } else {
                result_r.w_shr(shl_amount.wrapping_neg())
            };
            let canonical_i = if shl_amount >= 0 {
                result_i.w_shl(shl_amount)
            } else {
                result_i.w_shr(shl_amount.wrapping_neg())
            };
            return Circle::circle_sum_settle(
                // The workspace's unit is half a Circle unit, one position below the raised big operand's.
                canonical_r.deflate(),
                canonical_i.deflate(),
                big_exp.cycle_widen().w_sub(raise.wrapping_add(1).as_()),
                delta,
            );
        }

        // Escape-class handling (at least one operand is non-normal). Mirrors scalar_subtract_scalar's order: undefined → INFINITY-absorbs → zero identity → escape combinations. The earlier `is_transfinite()` (inf OR exploded) lumped infinity in with exploded, causing inf cases to return TRANSFINITE_MINUS_FINITE (= undefined) instead of INFINITY.
        {
            if self.is_undefined() {
                return Circle {
                    real: self.fraction,
                    imaginary: self.fraction,
                    exponent: self.exponent,
                };
            }
            if circle.is_undefined() {
                return *circle;
            }
            // [∞] is signless so [∞]-X and X-[∞] both yield [∞].
            if self.is_infinite() || circle.is_infinite() {
                return Circle::<F, E>::INFINITY;
            }
            // Zero identity: 0 - circle = -circle; self - 0 = self (as Circle).
            if self.is_zero() {
                return -*circle;
            }
            if circle.is_zero() {
                return Circle::<F, E>::from_ri(*self, Scalar::<F, E>::ZERO);
            }
            if self.exploded() && circle.exploded() {
                let prefix: F = TRANSFINITE_MINUS_TRANSFINITE.prefix.sa();
                return Circle {
                    real: prefix,
                    imaginary: prefix,
                    exponent: Self::ambiguous_exponent(),
                };
            }
            if self.vanished() && circle.vanished() {
                let prefix: F = VANISHED_MINUS_VANISHED.prefix.sa();
                return Circle {
                    real: prefix,
                    imaginary: prefix,
                    exponent: Self::ambiguous_exponent(),
                };
            }
            // Self exploded: exp - van = exp; exp - normal = [℘].
            if self.exploded() {
                if circle.vanished() {
                    return Circle::<F, E>::from_ri(*self, Scalar::<F, E>::ZERO);
                }
                let prefix: F = TRANSFINITE_MINUS_FINITE.prefix.sa();
                return Circle {
                    real: prefix,
                    imaginary: prefix,
                    exponent: Self::ambiguous_exponent(),
                };
            }
            // Circle exploded: van - exp = -exp; normal - exp = [℘].
            if circle.exploded() {
                if self.vanished() {
                    return -*circle;
                }
                let prefix: F = FINITE_MINUS_TRANSFINITE.prefix.sa();
                return Circle {
                    real: prefix,
                    imaginary: prefix,
                    exponent: Self::ambiguous_exponent(),
                };
            }
            // Single vanished (other is normal — zero/exp/inf/undef already handled above).
            if self.vanished() {
                return -*circle;
            }
            if circle.vanished() {
                return Circle::<F, E>::from_ri(*self, Scalar::<F, E>::ZERO);
            }
            // Fallthrough: shouldn't reach here since at least one operand is non-normal and we've enumerated all classes.
            Circle::<F, E>::from_ri(*self, Scalar::<F, E>::ZERO)
        }
    }
}
