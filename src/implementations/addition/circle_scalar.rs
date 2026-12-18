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
    /// Adds a Scalar to this Circle
    ///
    /// # Description
    ///
    /// Performs addition between a Circle and a Scalar, adding the Scalar value to the real component of the Circle while leaving the imaginary component unchanged (except for normalization). Returns a finite Circle unless the result exceeds representable range, in which case it may return an exploded or vanished Circle.
    ///
    /// Addition process:
    /// 0. Checks for any escaped (vanished, exploded, infinity, or undefined) values and handles these first
    /// 1. Checks for Zeros and returns the appropriate result
    /// 2. Aligns fractions by shifting the smaller value right based on exponent difference
    /// 3. Adds the Scalar to the real component of the Circle
    /// 4. Normalizes result and adjusts exponent, considering both components
    /// 5. Escapes for underflow if necessary, overflow is naturally handled by escaped exponent alignment
    ///
    /// # Returns
    ///
    /// - `[℘ ]` ➔ `[℘ ]` First undefined state encountered
    /// - `[∞]` + `[#, #i]` ➔ `[℘ ↑+]` Undefined exploded plus finite state
    /// - `[#, #i]` + `[∞]` ➔ `[℘ +↑]` Undefined finite plus exploded state
    /// - `[∞]` + `[∞, #i]` ➔ `[℘ ↑+↑]` Undefined exploded plus exploded state
    /// - `[↑]` + `[↑]` ➔ `[℘ ↑+↑]` Undefined exploded plus exploded state
    /// - `[↑]` + `[#]` ➔ `[℘ ↑+]` Undefined exploded plus finite state
    /// - `[#]` + `[↑]` ➔ `[℘ +↑]` Undefined finite plus exploded state
    /// - `[↓]` + `[↓]` ➔ `[℘ ↓+↓]` Undefined vanished plus vanished state
    /// - `[↓]` + `[#]` ➔ `[#]` The finite Scalar as real part, zero imaginary
    /// - `[#]` + `[↓]` ➔ `[#]` The Circle unchanged
    /// - `[0]` + `[#]` ➔ `[#, 0i]` The Scalar as real part, zero imaginary
    /// - `[#]` + `[0]` ➔ `[#]` The Circle unchanged
    /// - `[#]` + `[#]` ➔ `[#]` or `[↑]` or `[↓]` A finite, exploded or vanished Circle
    ///
    /// # Examples
    ///
    /// ```rust
    /// use spirix::{Circle, CircleF5E3, Scalar, ScalarF5E3};
    ///
    /// // Adding a Scalar to a Circle
    /// let a = Circle::<i32, i8>::from((3_i32, 4_i32));
    /// let b = ScalarF5E3::from(5_i32);
    /// let sum = a + b;
    /// assert!(sum.r() == 8_i32);
    /// assert!(sum.i() == 4_i32);
    ///
    /// // Adding with Zero
    /// assert!(a + ScalarF5E3::ZERO == a);
    ///
    /// // Adding with infinity stays infinite
    /// let infinity: ScalarF5E3 = ScalarF5E3::ONE / 0_i32;
    /// assert!((a + infinity).is_infinite());
    ///
    /// // Addition with vanished values
    /// let tiny: ScalarF5E3 = ScalarF5E3::MIN_POS / 5_i32;
    /// assert!(tiny.vanished());
    /// assert!((a + tiny) == a);
    ///
    /// // Addition with exploded values
    /// let huge: ScalarF5E3 = ScalarF5E3::MAX * 5_i32;
    /// assert!(huge.exploded());
    /// assert!((a + huge).is_undefined());
    ///
    /// // Adding two exploded values
    /// let huge_circle: CircleF5E3 = CircleF5E3::MAX * 3_i32;
    /// assert!((huge_circle + huge).is_undefined());
    /// ```
    pub(crate) fn circle_add_scalar(&self, scalar: &Scalar<F, E>) -> Self {
        if self.is_normal() && scalar.is_normal() {
            // AMBIG=0 native unified pipeline. The Scalar contributes 0 to the imaginary side.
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
            let result_r = big_r.w_add(small_r.w_shr(lower));
            let result_i = big_i.w_add(small_i.w_shr(lower));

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

        // Escape-class handling (at least one operand is non-normal). Mirrors scalar_add_scalar's order: undefined → INFINITY-absorbs → zero identity → escape combinations. The earlier `is_transfinite()` (inf OR exploded) caused inf cases to return TRANSFINITE_PLUS_FINITE (= undefined) instead of INFINITY.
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
            // [∞] absorbs (signless — −∞ no-op so ∞+X and X+∞ both yield ∞).
            if self.is_infinite() || scalar.is_infinite() {
                return Circle::<F, E>::INFINITY;
            }
            // Zero identity.
            if scalar.is_zero() {
                return *self;
            }
            if self.is_zero() {
                return Circle::<F, E>::from_ri(*scalar, Scalar::<F, E>::ZERO);
            }
            if self.exploded() && scalar.exploded() {
                return Self {
                    real: TRANSFINITE_PLUS_TRANSFINITE.prefix.sa(),
                    imaginary: TRANSFINITE_PLUS_TRANSFINITE.prefix.sa(),
                    exponent: Self::ambiguous_exponent(),
                };
            }
            if self.vanished() && scalar.vanished() {
                return Self {
                    real: VANISHED_PLUS_VANISHED.prefix.sa(),
                    imaginary: VANISHED_PLUS_VANISHED.prefix.sa(),
                    exponent: Self::ambiguous_exponent(),
                };
            }
            // Single exploded: exp + van = exp; exp + normal = [℘].
            if self.exploded() {
                if scalar.vanished() {
                    return *self;
                }
                return Self {
                    real: TRANSFINITE_PLUS_FINITE.prefix.sa(),
                    imaginary: TRANSFINITE_PLUS_FINITE.prefix.sa(),
                    exponent: Self::ambiguous_exponent(),
                };
            }
            if scalar.exploded() {
                if self.vanished() {
                    return Circle::<F, E>::from_ri(*scalar, Scalar::<F, E>::ZERO);
                }
                return Self {
                    real: FINITE_PLUS_TRANSFINITE.prefix.sa(),
                    imaginary: FINITE_PLUS_TRANSFINITE.prefix.sa(),
                    exponent: Self::ambiguous_exponent(),
                };
            }
            // Single vanished (other is normal here — zero/exp/inf/undef already handled).
            if self.vanished() {
                return Circle::<F, E>::from_ri(*scalar, Scalar::<F, E>::ZERO);
            }
            if scalar.vanished() {
                return *self;
            }
            *self
        }
    }
}
