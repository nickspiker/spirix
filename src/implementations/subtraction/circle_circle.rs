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
    /// Subtracts another Circle from this Circle
    ///
    /// # Description
    ///
    /// Performs subtraction between two Circles, handling special cases according to mathematical principles. The operation subtracts both the real and imaginary components separately while maintaining fractional alignment and adjusting exponent accordingly. Returns a finite Circle unless the result exceeds representable range, in which case it may return an exploded or vanished Circle.
    ///
    /// Subtraction process:
    /// 0. Checks for any escaped (vanished, exploded or undefined) Circles and handles these first
    /// 1. Checks for Zeros and returns the appropriate result
    /// 2. Aligns fractions by shifting the smaller value right based on exponent difference
    /// 3. Subtracts the aligned values for real and imaginary components
    /// 4. Normalizes result and adjusts exponent
    /// 5. Escapes for underflow if necessary, overflow is naturally handled by escaped exponent alignment
    ///
    /// # Returns
    ///
    /// - `[℘ ]` ➔ `[℘ ]` First undefined state encountered
    /// - `[↑]` - `[↑]` ➔ `[℘ ↑-↑]` Undefined exploded minus exploded state
    /// - `[↑]` - `[#]` ➔ `[℘ ↑-]` Undefined exploded minus finite state
    /// - `[#]` - `[↑]` ➔ `[℘ -↑]` Undefined finite minus exploded state
    /// - `[↓]` - `[↓]` ➔ `[℘ ↓-↓]` Undefined vanished minus vanished state
    /// - `[↓]` - `[#]` ➔ `[-#]` Negative of the finite Circle
    /// - `[#]` - `[↓]` ➔ `[#]` The finite Circle
    /// - `[0]` - `[#]` ➔ `[-#]` Negative of the Circle
    /// - `[#]` - `[0]` ➔ `[#]` The Circle
    /// - `[0]` - `[0]` ➔ `[0]` Zero
    /// - `[#]` - `[#]` ➔ `[#]` or `[↑]` or `[↓]` A finite, exploded or vanished Circle
    ///
    /// # Examples
    ///
    /// ```rust
    /// use spirix::{Circle, CircleF5E3};
    ///
    /// // Subtracting finite Circles
    /// let a = Circle::<i32, i8>::from((3_i32, 4_i32));
    /// let b = CircleF5E3::from((1_i32, 2_i32));
    /// let diff = a - b;
    /// assert!(diff.r() == 2_i32);
    /// assert!(diff.i() == 2_i32);
    ///
    /// // Subtracting with Zero
    /// assert!(a - Circle::<i32, i8>::ZERO == a);
    /// let neg_a = -a;
    /// assert!(Circle::<i32, i8>::ZERO - a == neg_a);
    ///
    /// // Subtraction that produces Zero
    /// assert!((a - a).is_zero());
    ///
    /// // Subtraction with vanished Circles
    /// let tiny: CircleF5E3 = CircleF5E3::MIN_POS / 4_i32;
    /// assert!(tiny.vanished());
    ///
    /// // Subtraction with exploded Circles
    /// let huge: CircleF5E3 = CircleF5E3::MAX * 4_i32;
    /// assert!(huge.exploded());
    /// assert!((a - huge).is_undefined());
    ///
    /// // Subtracting two exploded Circles
    /// assert!((huge - huge).is_undefined());
    /// ```
    pub(crate) fn circle_subtract_circle(&self, circle: &Circle<F, E>) -> Circle<F, E> {
        if self.is_normal() && circle.is_normal() {
            // AMBIG=0 native: dominance via unsigned-cyclic compare. self_is_big tracks the subtraction order so the wide sub produces the right sign.
            let self_is_big = self.exponent.into_unsigned() > circle.exponent.into_unsigned();
            let (big, small) = if self_is_big {
                (self, circle)
            } else {
                (circle, self)
            };

            let exp_diff = big.exponent.wrapping_sub(&small.exponent);
            // The gap as a count, not as an E: a fraction's width need not fit the exponent type (256 bits against an i8), and the wrapped difference read signed turns negative past E::MAX.
            let shift: isize = exp_diff.into_unsigned().saturate();
            // Alignment in the double-width workspace. A component has FRAC - 1 bits of headroom above it, so the big operand is raised by the gap up to that, and past that the small one comes down the rest of the way. Coming down is an arithmetic shift, a floor, and a floor added to an integer is the floor of the sum: each component is the floored exact sum at every gap, as in Scalar add. A small operand far below the last place leaves a component as it is when it adds to it and takes it to the value just below when it takes from it.
            let headroom = Self::fraction_bits().wrapping_sub(1);
            let raise = if shift < headroom { shift } else { headroom };
            let lower = shift.wrapping_sub(raise);
            let big_r = big.real.sign_extend().w_shl(raise);
            let big_i = big.imaginary.sign_extend().w_shl(raise);
            let small_r = small.real.sign_extend();
            let small_i = small.imaginary.sign_extend();
            // self - circle: when self is big, big_aligned - small_native; when circle is big, small_native - big_aligned.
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

            // Result exp = small.exp + delta. Carry can only step one past big.exp, but cancellation can drop the result below the cycle's bottom, so circle_sum_settle bounds-checks both ends.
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
                canonical_r.deflate(),
                canonical_i.deflate(),
                big.exponent.cycle_widen().w_sub(raise.as_()),
                delta,
            );
        }

        // Escape-class handling (mirrors Scalar sub ordering).
        if self.is_undefined() {
            return *self;
        }
        if circle.is_undefined() {
            return *circle;
        }
        // Infinity absorbs everything; signless [∞] makes [∞]−X = X−[∞] = [∞]−[∞] = [∞].
        if self.is_infinite() || circle.is_infinite() {
            return Self::INFINITY;
        }
        if circle.is_zero() {
            return *self;
        }
        if self.is_zero() {
            return -circle;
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
        if self.exploded() {
            if circle.vanished() {
                return *self;
            }
            let prefix: F = TRANSFINITE_MINUS_FINITE.prefix.sa();
            return Circle {
                real: prefix,
                imaginary: prefix,
                exponent: Self::ambiguous_exponent(),
            };
        }
        if circle.exploded() {
            if self.vanished() {
                return -circle;
            }
            let prefix: F = FINITE_MINUS_TRANSFINITE.prefix.sa();
            return Circle {
                real: prefix,
                imaginary: prefix,
                exponent: Self::ambiguous_exponent(),
            };
        }
        if self.vanished() {
            return -circle;
        }
        if circle.vanished() {
            return *self;
        }
        *self
    }
}
