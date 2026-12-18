use crate::core::integer::Cast;
use crate::core::integer::*;
use crate::core::undefined::*;
use crate::{Circle, CircleConstants, Integer, Scalar, ScalarConstants};
#[allow(private_bounds)]
impl<F: Integer, E: Integer> Circle<F, E>
where
    Circle<F, E>: CircleConstants,
    Scalar<F, E>: ScalarConstants,
{
    /// Subtracts a Scalar from this Circle
    ///
    /// # Description
    ///
    /// Performs subtraction between a Circle and a Scalar, subtracting the Scalar value from the real component of the Circle while leaving the imaginary component unchanged (except for normalization). Returns a finite Circle unless the result exceeds representable range, in which case it may return an exploded or vanished Circle.
    ///
    /// Subtraction process:
    /// 0. Checks for any escaped (vanished, exploded or undefined) Circles and handles these first
    /// 1. Checks for Zeros and returns the appropriate result
    /// 2. Aligns fractions by shifting the smaller value right based on exponent difference
    /// 3. Subtracts the Scalar from the real component of the Circle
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
    /// - `[↓]` - `[#]` ➔ `[-#, 0i]` Negative of the Scalar as real part, zero imaginary
    /// - `[#]` - `[↓]` ➔ `[#]` The Circle unchanged
    /// - `[0]` - `[#]` ➔ `[-#, 0i]` Negative of the Scalar as real part, zero imaginary
    /// - `[#]` - `[0]` ➔ `[#]` The Circle unchanged
    /// - `[#]` - `[#]` ➔ `[#]` or `[↑]` or `[↓]` A finite, exploded or vanished Circle
    ///
    /// # Examples
    ///
    /// ```rust
    /// use spirix::{Circle, CircleF5E3, Scalar, ScalarF5E3};
    ///
    /// // Subtracting a Scalar from a Circle
    /// let a = CircleF5E3::from((7_i32, 4_i32));
    /// let b = ScalarF5E3::from(3_i32);
    /// let diff = a - b;
    /// assert!(diff.r() == 4_i32);
    /// assert!(diff.i() == 4_i32);
    ///
    /// // Subtracting with Zero
    /// assert!(a - ScalarF5E3::ZERO == a);
    ///
    /// // Subtraction with vanished values
    /// let tiny: ScalarF5E3 = ScalarF5E3::MIN_POS / 4_i32;
    /// assert!(tiny.vanished());
    /// assert!((a - tiny) == a);
    ///
    /// // Subtraction with exploded values
    /// let huge: ScalarF5E3 = ScalarF5E3::MAX * 4_i32;
    /// assert!(huge.exploded());
    /// assert!((a - huge).is_undefined());
    /// ```
    pub(crate) fn circle_subtract_scalar(&self, scalar: &Scalar<F, E>) -> Self {
        if self.is_normal() && scalar.is_normal() {
            // AMBIG=0 unified pipeline. Circle - Scalar: track self_is_big for subtraction order. The Scalar enters with its full fraction, in half the Circle's unit; scalar.imag = 0.
            let self_is_big = self.exponent.into_unsigned() > scalar.exponent.into_unsigned();
            let (big_exp, small_exp) = if self_is_big {
                (self.exponent, scalar.exponent)
            } else {
                (scalar.exponent, self.exponent)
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
            // self - scalar: big_aligned components - small_native components.
            let (big_r, big_i, small_r, small_i) = if self_is_big {
                (
                    self.real.sign_extend().w_shl(1).w_shl(raise),
                    self.imaginary.sign_extend().w_shl(1).w_shl(raise),
                    scalar.fraction.inflate(true),
                    F::zero().sign_extend(),
                )
            } else {
                (
                    scalar.fraction.inflate(true).w_shl(raise),
                    F::zero().sign_extend(),
                    self.real.sign_extend().w_shl(1),
                    self.imaginary.sign_extend().w_shl(1),
                )
            };
            // The operand that comes down is floored as it enters the sum: taken from big it enters negated, so it is negated before the shift (big - small = big + floor(-small)).
            let (result_r, result_i) = if self_is_big {
                (big_r.w_add(small_r.w_neg().w_shr(lower)), big_i.w_add(small_i.w_neg().w_shr(lower)))
            } else {
                (small_r.w_shr(lower).w_sub(big_r), small_i.w_shr(lower).w_sub(big_i))
            };

            if result_r.w_is_zero() && result_i.w_is_zero() {
                return Self::ZERO;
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

        // Escape-class handling (at least one operand is non-normal). Mirrors scalar_subtract_scalar's order: undefined → INFINITY-absorbs → zero identity → escape combinations. The earlier version used the combined `is_transfinite()` (inf OR exploded) which caused `inf - X` to return TRANSFINITE_MINUS_FINITE (= undefined) instead of inf.
        {
            if self.is_undefined() {
                return *self;
            }
            if scalar.is_undefined() {
                return Circle {
                    real: scalar.fraction,
                    imaginary: scalar.fraction,
                    exponent: scalar.exponent,
                };
            }
            // [∞] is signless so [∞]-X and X-[∞] both yield [∞].
            if self.is_infinite() || scalar.is_infinite() {
                return Circle::<F, E>::INFINITY;
            }
            // Zero identity: self - 0 = self; 0 - scalar = -scalar (as Circle).
            if scalar.is_zero() {
                return *self;
            }
            if self.is_zero() {
                return Circle::<F, E>::from_ri(-*scalar, Scalar::<F, E>::ZERO);
            }
            if self.exploded() && scalar.exploded() {
                let prefix: F = TRANSFINITE_MINUS_TRANSFINITE.prefix.sa();
                return Circle {
                    real: prefix,
                    imaginary: prefix,
                    exponent: Self::ambiguous_exponent(),
                };
            }
            if self.vanished() && scalar.vanished() {
                let prefix: F = VANISHED_MINUS_VANISHED.prefix.sa();
                return Circle {
                    real: prefix,
                    imaginary: prefix,
                    exponent: Self::ambiguous_exponent(),
                };
            }
            // Exploded - vanished = exploded (vanished negligible); exploded - normal = [℘].
            if self.exploded() {
                if scalar.vanished() {
                    return *self;
                }
                let prefix: F = TRANSFINITE_MINUS_FINITE.prefix.sa();
                return Circle {
                    real: prefix,
                    imaginary: prefix,
                    exponent: Self::ambiguous_exponent(),
                };
            }
            // Vanished - exploded = -exploded; normal - exploded = [℘].
            if scalar.exploded() {
                if self.vanished() {
                    return Circle::<F, E>::from_ri(-*scalar, Scalar::<F, E>::ZERO);
                }
                let prefix: F = FINITE_MINUS_TRANSFINITE.prefix.sa();
                return Circle {
                    real: prefix,
                    imaginary: prefix,
                    exponent: Self::ambiguous_exponent(),
                };
            }
            // Single vanished (other is normal here — zero/exploded/inf/undef already handled).
            if self.vanished() {
                return Circle::<F, E>::from_ri(-*scalar, Scalar::<F, E>::ZERO);
            }
            if scalar.vanished() {
                return *self;
            }
            *self
        }
    }
}
