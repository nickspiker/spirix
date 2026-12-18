use crate::core::integer::*;
use crate::core::undefined::*;
use crate::{Integer, Scalar, ScalarConstants};
use crate::core::integer::Cast;
#[allow(private_bounds)]
impl<F: Integer, E: Integer> Scalar<F, E>
where
    Scalar<F, E>: ScalarConstants,
{
    /// Adds this Scalar to another Scalar
    ///
    /// # Description
    ///
    /// Performs addition between two Scalars according to mathematical principles. Returns a finite Scalar unless the result exceeds representable range, in which case it will return an exploded or vanished Scalar.
    ///
    /// Addition process:
    /// - Checks for any abnormal Scalars (Zero, vanished, exploded, Infinity, or undefined) and handles these cases
    /// - Aligns fractions by shifting the larger value left based on exponent difference
    /// - Adds the aligned values
    /// - Normalizes the result and adjusts exponent accordingly
    /// - If result is closer to Zero than the smallest representable value, a vanished Scalar is returned
    /// - If result is further away from Zero than the largest representable value, an exploded Scalar is returned
    ///
    /// # Return Truth Table
    ///
    /// | + | `[0]` Zero | `[↓]` Vanished | `[#]` Normal | `[↑]` Exploded | `[∞]` Infinity | `[℘?]` Undefined |
    /// |-|-|-|-|-|-|-|
    /// | `[0]` Zero | `[0]` | `[↓]` | `[#]` | `[℘⬆+]` | `[℘⬆+]` | `[℘?]` |
    /// | `[↓]` Vanished | `[↓]` | `[⬇+⬇]` | `[#]` | `[℘⬆+]` | `[℘⬆+]` | `[℘?]` |
    /// | `[#]` Normal | `[#]` | `[#]` | `[0]`,`[↓]`,`[#]`,`[↑]` | `[℘⬆+]` | `[℘⬆+]` | `[℘?]` |
    /// | `[↑]` Exploded | `[℘+⬆]` | `[℘+⬆]` | `[℘+⬆]` | `[℘⬆+⬆]` | `[℘⬆+⬆]` | `[℘?]` |
    /// | `[∞]` Infinity | `[℘+⬆]` | `[℘+⬆]` | `[℘+⬆]` | `[℘⬆+⬆]` | `[℘⬆+⬆]` | `[℘?]` |
    /// | `[℘?]` Undefined | `[℘?]` | `[℘?]` | `[℘?]` | `[℘?]` | `[℘?]` | `[℘?]` |
    ///
    /// # Examples
    ///
    /// ```rust
    /// use spirix::{Scalar, ScalarF5E3};
    ///
    /// // Adding finite Scalars
    /// let a = Scalar::<i32, i8>::from(42_i32);
    /// let b = ScalarF5E3::from(6.75_f32);
    /// let sum = a + b;
    /// assert!(sum == 48.75_f32);
    ///
    /// // Adding with Zero
    /// assert!(a + 0_i32 == a);
    /// assert!(0_i32 + a == a);
    ///
    /// // Infinity plus finite stays infinite
    /// let infinity: ScalarF5E3 = ScalarF5E3::ONE / 0_i32;
    /// assert!((infinity + a).is_infinite());
    /// assert!((a + infinity).is_infinite());
    /// assert!((infinity + infinity).is_infinite());
    ///
    /// // Adding Scalars with different exponents
    /// let small = ScalarF5E3::from(0.25_f32);
    /// let large = ScalarF5E3::from(256_i32);
    /// assert!(small + large == 256.25_f32);
    ///
    /// // Adding Scalars that produce Zero
    /// let pos = ScalarF5E3::from(1.125_f32);
    /// let neg = ScalarF5E3::from(-1.125_f32);
    /// assert!((pos + neg).is_zero());
    ///
    /// // Addition with vanished Scalars
    /// let tiny: ScalarF5E3 = ScalarF5E3::MIN_POS / 3_i32;
    /// assert!(tiny.vanished());
    /// assert!(a + tiny == a); // Vanished value treated as Zero
    ///
    /// // Addition with exploded Scalars
    /// let huge: ScalarF5E3 = ScalarF5E3::MAX * 3_i32;
    /// assert!(huge.exploded());
    /// assert!((a + huge).is_undefined());
    ///
    /// // Adding two exploded Scalars
    /// assert!((huge + huge).is_undefined());
    /// ```
    pub(crate) fn scalar_add_scalar(&self, scalar: &Self) -> Self {
        if self.is_normal() && scalar.is_normal() {
            // Magnitude comparison on the AMBIG=0 cyclic exponent: unsigned compare of the stored fields gives the correct cyclic-magnitude ordering directly (smallest unsigned = furthest "down" from +1.0 binade, largest = furthest "up"). The subsequent `wrapping_sub` is convention-independent — works on either signed or unsigned interpretation.
            let (big, small) = if self.exponent.into_unsigned() > scalar.exponent.into_unsigned() {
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
            let small_f = small.fraction.inflate(true).w_shr(gap.wrapping_sub(raise));
            let result = big_f.w_add(small_f);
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
            // Main path: `result << L >> FRAC` composed as a net shift of L-FRAC. Written directly to sidestep Rust's shift-overflow semantics when L == wide_bits (result is all sign bits).
            let shl_amount = leading.wrapping_sub(fb);
            let canonical = if shl_amount >= 0 {
                result.w_shl(shl_amount)
            } else {
                result.w_shr(shl_amount.wrapping_neg())
            };
            return Self {
                fraction: canonical.deflate(),
                exponent: offset,
            };
        }
        if self.is_undefined() {
            return *self;
        }
        if scalar.is_undefined() {
            return *scalar;
        }
        // Infinity absorbs everything. [∞] is the signless Riemann-sphere point reached only by n/0; −∞ is a no-op so [∞]−[∞] = [∞] too. Checked before zero-identity and before any exploded/vanished branches so the [∞] row/column of the truth table absorbs uniformly.
        if self.is_infinite() || scalar.is_infinite() {
            return Self::INFINITY;
        }
        // Zero is the additive identity for every remaining class.
        if self.is_zero() {
            return *scalar;
        }
        if scalar.is_zero() {
            return *self;
        }
        // [↑]+[↑] indeterminate: opposing phases could partially cancel back into normal range.
        if self.exploded() && scalar.exploded() {
            return Self {
                fraction: TRANSFINITE_PLUS_TRANSFINITE.prefix.sa(),
                exponent: Self::ambiguous_exponent(),
            };
        }
        // [↓]+[↓] indeterminate: same-magnitude vanished collisions are non-recoverable.
        if self.vanished() && scalar.vanished() {
            return Self {
                fraction: VANISHED_PLUS_VANISHED.prefix.sa(),
                exponent: Self::ambiguous_exponent(),
            };
        }
        // [↑] vs normal/vanished: vanished is negligible so [↑]+[↓] = [↑]; normal could cancel so [↑]+[#] = ℘.
        if self.exploded() {
            if scalar.vanished() {
                return *self;
            }
            return Self {
                fraction: TRANSFINITE_PLUS_FINITE.prefix.sa(),
                exponent: Self::ambiguous_exponent(),
            };
        }
        if scalar.exploded() {
            if self.vanished() {
                return *scalar;
            }
            return Self {
                fraction: FINITE_PLUS_TRANSFINITE.prefix.sa(),
                exponent: Self::ambiguous_exponent(),
            };
        }
        // Remaining: vanished + normal → normal (vanished negligible).
        if self.vanished() {
            return *scalar;
        }
        if scalar.vanished() {
            return *self;
        }
        return *self;
    }
}
