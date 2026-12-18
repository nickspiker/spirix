use crate::core::integer::*;
use crate::core::undefined::*;
use crate::{Integer, Scalar, ScalarConstants};
use crate::core::integer::Cast;
#[allow(private_bounds)]
impl<F: Integer, E: Integer> Scalar<F, E>
where
    Scalar<F, E>: ScalarConstants,
{
    /// Subtracts another Scalar from this Scalar
    ///
    /// # Description
    ///
    /// Performs subtraction between two Scalars, handling special cases according to mathematical principles. Returns a finite Scalar unless the result exceeds representable range, in which case it may return an exploded or vanished Scalar.
    ///
    /// Subtraction process:
    /// 0. Checks for any escaped Scalars (vanished, exploded or undefined) and handles these cases
    /// 1. Checks for Zeros and returns the appropriate result
    /// 2. Aligns fractions by shifting the smaller value right based on exponent difference
    /// 3. Subtracts the aligned values
    /// 4. Normalizes the result and adjusts exponent accordingly
    /// 5. Escapes for underflow if necessary, overflow is naturally handled by escaped exponent alignment
    ///
    /// # Returns
    ///
    /// - `[℘ ]` ➔ `[℘ ]` First undefined state encountered
    /// - `[↑]` - `[↑]` ➔ `[℘ ↑-↑]` Undefined exploded minus exploded state
    /// - `[↑]` - `[#]` ➔ `[℘ ↑-]` Undefined exploded minus finite state
    /// - `[#]` - `[↑]` ➔ `[℘ -↑]` Undefined finite minus exploded state
    /// - `[↓]` - `[↓]` ➔ `[℘ ↓-↓]` Undefined vanished minus vanished state
    /// - `[↓]` - `[#]` ➔ `[-#]` Negative of the finite Scalar
    /// - `[#]` - `[↓]` ➔ `[#]` The finite Scalar
    /// - `[0]` - `[#]` ➔ `[-#]` Negative of the Scalar
    /// - `[#]` - `[0]` ➔ `[#]` The Scalar
    /// - `[0]` - `[0]` ➔ `[0]` Zero
    /// - `[#]` - `[#]` ➔ `[#]` or `[↑]` or `[↓]` A finite, exploded or vanished Scalar
    ///
    /// # Examples
    ///
    /// ```rust
    /// use spirix::{Scalar, ScalarF5E3};
    ///
    /// // Subtracting finite Scalars
    /// let a = Scalar::<i32, i8>::from(42_i32);
    /// let b = ScalarF5E3::from(12_i32);
    /// let diff = a - b;
    /// assert!(diff == 30_i32);
    ///
    /// // Subtracting with Zero
    /// assert!(a - 0_i32 == a);
    /// assert!(0_i32 - a == -a);
    ///
    /// // Subtraction that produces Zero
    /// let pos = ScalarF5E3::from(7_i32);
    /// assert!((pos - pos).is_zero());
    ///
    /// // Subtraction with vanished Scalars
    /// let tiny: ScalarF5E3 = ScalarF5E3::MIN_POS / 4_i32;
    /// assert!(tiny.vanished());
    /// assert!(a - tiny == a); // Vanished value treated as Zero
    ///
    /// // Subtraction with exploded Scalars
    /// let huge: ScalarF5E3 = ScalarF5E3::MAX * 4_i32;
    /// assert!(huge.exploded());
    /// assert!((a - huge).is_undefined());
    ///
    /// // Subtracting two exploded Scalars
    /// assert!((huge - huge).is_undefined());
    /// ```
    pub(crate) fn scalar_subtract_scalar(&self, scalar: &Self) -> Self {
        if !self.is_normal() || !scalar.is_normal() {
            if self.is_undefined() {
                return *self;
            }
            if scalar.is_undefined() {
                return *scalar;
            }
            // Infinity absorbs everything. [∞] is signless so −[∞] is a no-op; [∞]−X and X−[∞] both yield [∞].
            if self.is_infinite() || scalar.is_infinite() {
                return Self::INFINITY;
            }
            // Zero identity: X−[0] = X and [0]−X = −X.
            if scalar.is_zero() {
                return *self;
            }
            if self.is_zero() {
                return -scalar;
            }
            if self.exploded() && scalar.exploded() {
                return Self {
                    fraction: TRANSFINITE_MINUS_TRANSFINITE.prefix.sa(),
                    exponent: Self::ambiguous_exponent(),
                };
            }
            if self.vanished() && scalar.vanished() {
                return Self {
                    fraction: VANISHED_MINUS_VANISHED.prefix.sa(),
                    exponent: Self::ambiguous_exponent(),
                };
            }
            if self.exploded() {
                if scalar.vanished() {
                    return *self;
                }
                return Self {
                    fraction: TRANSFINITE_MINUS_FINITE.prefix.sa(),
                    exponent: Self::ambiguous_exponent(),
                };
            }
            if scalar.exploded() {
                if self.vanished() {
                    return -scalar;
                }
                return Self {
                    fraction: FINITE_MINUS_TRANSFINITE.prefix.sa(),
                    exponent: Self::ambiguous_exponent(),
                };
            }
            if self.vanished() {
                return -scalar;
            }
            if scalar.vanished() {
                return *self;
            }
            return *self;
        }

        let big_is_self = self.exponent.into_unsigned() > scalar.exponent.into_unsigned();
        let (big, small) = if big_is_self {
            (self, scalar)
        } else {
            (scalar, self)
        };
        // The exponent gap is the unsigned distance between cycle positions. `big` is the larger position, so the wrapped difference read unsigned is that distance exactly, whatever E's width is against F's. (Read signed it turns negative once the gap passes E::MAX, which a fraction wider than 2^(E bits − 1) still spans.) A gap past isize saturates: everything that far down floors the same way.
        let gap: isize = big.exponent.wrapping_sub(&small.exponent).into_unsigned().saturate();
        // Alignment in the double-width workspace. The inflated big operand reaches 2^FRAC in magnitude and the workspace is 2·FRAC bits signed, so big can be raised FRAC − 2 places with room left for the sum; it is raised by the gap up to that, and past that the small operand comes down the rest of the way. Coming down is an arithmetic shift, a floor, and a floor added to an integer is the floor of the sum: the result is the floored exact sum at every gap. A small positive operand far below the last place leaves big as it is; a small negative one takes big to the value just below it, as the exact difference is below big. (ONE + POS_NORMAL_EPSILON is ONE; ONE − POS_NORMAL_EPSILON is the value below ONE.)
        let headroom = Self::fraction_bits().wrapping_sub(2);
        let raise = if gap < headroom { gap } else { headroom };
        let big_f = big.fraction.inflate(true).w_shl(raise);
        let small_f = small.fraction.inflate(true);
        let lower = gap.wrapping_sub(raise);
        // Pure two's complement subtract. With shift<=FRAC-2 both operands fit with room to spare, so signed wrap cannot occur regardless of sign.
        // The operand that comes down is floored by the shift, and the floor has to be of the term as it enters the sum. Subtracted from big it enters negated, so it is negated first: big − small = big + floor(−small) once floored. (Flooring small and then subtracting would round the difference up: ONE minus anything far below its last place would stay ONE.)
        let result = if big_is_self {
            big_f.w_add(small_f.w_neg().w_shr(lower))
        } else {
            small_f.w_shr(lower).w_sub(big_f)
        };
        if result.w_is_zero() {
            return Self {
                fraction: F::zero(),
                exponent: Self::ambiguous_exponent(),
            };
        }
        let leading = result.leading_same();
        let fb = Self::fraction_bits();
        let delta: isize = fb.wrapping_sub(leading);
        // The workspace's unit is `raise` binades below big, so that is the position the normalization delta counts from (it is small's own position while the gap fits the headroom). Both terms go into the exponent's double width directly: with a fraction wider than the exponent's range, neither `raise` nor the delta need fit E itself.
        let base_pos = big.exponent.cycle_widen().w_sub(raise.as_());
        let w_delta: <E as Inflate>::Wide = delta.as_();
        let offset_pos = base_pos.w_add(w_delta);
        let max_pos = Self::max_exponent().cycle_widen();
        let min_pos = Self::min_exponent().cycle_widen();
        if offset_pos > max_pos {
            return Self {
                fraction: result.w_shl(leading.wrapping_sub(1)).w_shr(fb).deflate(),
                exponent: Self::ambiguous_exponent(),
            };
        }
        if offset_pos < min_pos {
            return Self {
                fraction: result.w_shl(leading.wrapping_sub(2)).w_shr(fb).deflate(),
                exponent: Self::ambiguous_exponent(),
            };
        }
        let offset: E = offset_pos.deflate();
        // Main path extraction: `result << L >> FRAC` composed as a net shift of (L - FRAC). Writing it directly avoids the Rust shift-overflow semantics that bite when L == wide_bits (result = -1, full sign extension).
        let shl_amount = leading.wrapping_sub(fb);
        let canonical = if shl_amount >= 0 {
            result.w_shl(shl_amount)
        } else {
            result.w_shr(shl_amount.wrapping_neg())
        };
        Self {
            fraction: canonical.deflate(),
            exponent: offset,
        }
    }
}
