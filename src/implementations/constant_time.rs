//! Constant-time Scalar arithmetic, and the switch between it and the variable-time kernels.
//!
//! Each `*_ct` function returns exactly the bits its `*_vt` twin returns, for every class of operand, and runs the same instructions at every input. The feature `ct` makes the operators use them.
//!
//! The shape is the same in every one: the arithmetic of the normal path runs on whatever bits arrive (a non-normal operand gives it garbage, harmlessly: every step is a wrapping operation or a total shift), the outcome of every special case is formed beside it, and the result is picked by a chain of mask selects written in the reverse of the variable-time function's order of tests, so that the earliest test wins exactly as its early return does.
//!
//! One kind of bit pattern is outside the guarantee of identical bits: an ambiguous exponent over a fraction whose top eight bits are uniform but which is neither Zero nor Infinity. No operation produces it.

use crate::core::ct::{divide_magnitudes, exponent_gap, isel, mask, sel, wsel, Mask};
use crate::core::integer::*;
use crate::core::undefined::*;
use crate::{Integer, Scalar, ScalarConstants};
use core::cmp::Ordering;

/// The class of a Scalar as masks.
struct Class {
    normal: Mask,
    undefined: Mask,
    uniform: Mask,
    zero: Mask,
    infinite: Mask,
    exploded: Mask,
    vanished: Mask,
    /// Zero, Infinity and undefined carry no sign.
    signless: Mask,
    negative: Mask,
    positive: Mask,
}

#[allow(private_bounds)]
impl<F: Integer, E: Integer> Scalar<F, E>
where
    Scalar<F, E>: ScalarConstants,
{
    // ───────────────────────────── The switch ─────────────────────────────

    /// True where the constant-time kernels cover this rung: fraction and exponent of 64 bits or fewer, whose double-width workspaces are primitive integers. The limb rungs (a 128-bit field or wider) do not have a constant-time limb kernel yet and keep the variable-time one under `ct`.
    #[doc(hidden)]
    pub const CT_KERNEL: bool = F::BITS <= 64 && E::BITS <= 64;

    #[inline]
    pub(crate) fn scalar_add_scalar(&self, other: &Self) -> Self {
        #[cfg(feature = "ct")]
        {
            if Self::CT_KERNEL { self.scalar_add_scalar_ct(other) } else { self.scalar_add_scalar_vt(other) }
        }
        #[cfg(not(feature = "ct"))]
        {
            self.scalar_add_scalar_vt(other)
        }
    }

    #[inline]
    pub(crate) fn scalar_subtract_scalar(&self, other: &Self) -> Self {
        #[cfg(feature = "ct")]
        {
            if Self::CT_KERNEL { self.scalar_subtract_scalar_ct(other) } else { self.scalar_subtract_scalar_vt(other) }
        }
        #[cfg(not(feature = "ct"))]
        {
            self.scalar_subtract_scalar_vt(other)
        }
    }

    #[inline]
    pub(crate) fn scalar_multiply_scalar(&self, other: &Self) -> Self {
        #[cfg(feature = "ct")]
        {
            if Self::CT_KERNEL { self.scalar_multiply_scalar_ct(other) } else { self.scalar_multiply_scalar_vt(other) }
        }
        #[cfg(not(feature = "ct"))]
        {
            self.scalar_multiply_scalar_vt(other)
        }
    }

    #[inline]
    pub(crate) fn scalar_divide_scalar(&self, other: &Self) -> Self {
        #[cfg(feature = "ct")]
        {
            if Self::CT_KERNEL { self.scalar_divide_scalar_ct(other) } else { self.scalar_divide_scalar_vt(other) }
        }
        #[cfg(not(feature = "ct"))]
        {
            self.scalar_divide_scalar_vt(other)
        }
    }

    #[inline]
    pub(crate) fn scalar_negate(&mut self) {
        #[cfg(feature = "ct")]
        {
            if Self::CT_KERNEL { self.scalar_negate_ct() } else { self.scalar_negate_vt() }
        }
        #[cfg(not(feature = "ct"))]
        {
            self.scalar_negate_vt()
        }
    }

    /// Squares this Scalar. Same result as `self * self` except where the square vanishes, which gives the canonical positive vanished value.
    #[inline]
    pub fn square(&self) -> Self {
        #[cfg(feature = "ct")]
        {
            if Self::CT_KERNEL { self.square_ct() } else { self.square_vt() }
        }
        #[cfg(not(feature = "ct"))]
        {
            self.square_vt()
        }
    }

    /// Square root: the floor of the exact root, to the last bit of the fraction.
    #[inline]
    pub fn sqrt(&self) -> Self {
        #[cfg(feature = "ct")]
        {
            if Self::CT_KERNEL { self.sqrt_ct() } else { self.sqrt_vt() }
        }
        #[cfg(not(feature = "ct"))]
        {
            self.sqrt_vt()
        }
    }

    // ───────────────────────────── Helpers ─────────────────────────────

    #[inline(always)]
    fn ct_class(&self) -> Class {
        let normal = mask(self.exponent != Self::ambiguous_exponent());
        let prefix = self.prefix();
        let class_xor = (prefix as u8) ^ ((prefix as u8) << 1);
        let top_three = prefix >> 5;
        let signless = mask((top_three == 0) | (top_three == -1));
        let fraction_negative = mask(self.fraction.is_negative());
        Class {
            normal,
            undefined: !normal & mask(((class_xor & 0xC0) == 0) & (class_xor >= 2)),
            uniform: !normal & mask(class_xor < 2),
            zero: !normal & mask(self.fraction == F::zero()),
            infinite: !normal & mask(self.fraction == -F::one()),
            exploded: !normal & mask(class_xor & 0x80 != 0),
            vanished: !normal & mask((class_xor & 0xC0) == 0x40),
            signless,
            // A normal's sign is the complement of its stored top bit; an escaped value stores its sign there directly.
            negative: (normal & !fraction_negative) | (!normal & !signless & fraction_negative),
            positive: (normal & fraction_negative) | (!normal & !signless & !fraction_negative),
        }
    }

    /// `a` where the mask is set, `b` where it is clear.
    #[inline(always)]
    fn ct_pick(m: Mask, a: Self, b: Self) -> Self {
        Self {
            fraction: sel(m, a.fraction, b.fraction),
            exponent: sel(m, a.exponent, b.exponent),
        }
    }

    #[inline(always)]
    fn ct_escaped(fraction: F) -> Self {
        Self {
            fraction,
            exponent: Self::ambiguous_exponent(),
        }
    }

    #[inline(always)]
    fn ct_undefined(state: &Undefined) -> Self {
        Self::ct_escaped(state.prefix.sa())
    }

    // ───────────────────────────── Negation ─────────────────────────────

    #[doc(hidden)]
    #[inline]
    pub fn scalar_negate_ct(&mut self) {
        let class = self.ct_class();
        let fraction = self.fraction;
        let exponent = self.exponent;
        let wrapped = fraction.wrapping_neg();

        // Escaped: the two values of magnitude one in each class swap; every other pattern is its two's complement. Signless patterns stay.
        let mut escaped = wrapped;
        escaped = sel(mask(fraction == Self::neg_one_vanished()), Self::pos_one_vanished(), escaped);
        escaped = sel(mask(fraction == Self::pos_one_vanished()), Self::neg_one_vanished(), escaped);
        escaped = sel(mask(fraction == Self::neg_one_exploded()), Self::pos_one_exploded(), escaped);
        escaped = sel(mask(fraction == Self::pos_one_exploded()), Self::neg_one_exploded(), escaped);
        escaped = sel(class.signless, fraction, escaped);

        // Normal: ±2^k sit one binade apart (N0 holds -2^k as the bottom of the binade below), so they move the exponent, and can leave the range by doing so.
        let down = exponent.wrapping_sub(&E::one());
        let up = exponent.wrapping_add(&E::one());
        let down_out = mask(down == Self::ambiguous_exponent());
        let up_out = mask(up == Self::ambiguous_exponent());
        let is_pos_one = mask(fraction == Self::pos_one_normal());
        let is_neg_one = mask(fraction == Self::neg_one_normal());
        let mut normal_fraction = wrapped;
        let mut normal_exponent = exponent;
        normal_fraction = sel(
            is_neg_one,
            sel(up_out, Self::pos_one_exploded(), Self::pos_one_normal()),
            normal_fraction,
        );
        normal_exponent = sel(is_neg_one, up, normal_exponent);
        normal_fraction = sel(
            is_pos_one,
            sel(down_out, Self::neg_one_vanished(), Self::neg_one_normal()),
            normal_fraction,
        );
        normal_exponent = sel(is_pos_one, down, normal_exponent);

        self.fraction = sel(class.normal, normal_fraction, escaped);
        self.exponent = sel(class.normal, normal_exponent, exponent);
    }

    // ───────────────────────────── Addition and subtraction ─────────────────────────────

    /// The both-normal sum or difference: the aligned, added and renormalized result with its escapes.
    #[inline(always)]
    fn ct_sum_core(&self, other: &Self, subtract: bool) -> Self {
        let big_is_self = mask(self.exponent.into_unsigned() > other.exponent.into_unsigned());
        let big_exponent = sel(big_is_self, self.exponent, other.exponent);
        let small_exponent = sel(big_is_self, other.exponent, self.exponent);
        let big_fraction = sel(big_is_self, self.fraction, other.fraction);
        let small_fraction = sel(big_is_self, other.fraction, self.fraction);

        let gap = exponent_gap(big_exponent, small_exponent);
        let fb = Self::fraction_bits();
        let headroom = fb.wrapping_sub(2);
        let raise = isel(mask(gap < headroom), gap, headroom);
        let lower = gap.wrapping_sub(raise);
        let big_wide = big_fraction.inflate(true).w_shl_ct(raise);
        let small_wide = small_fraction.inflate(true);
        let result = if subtract {
            // The operand that comes down is floored as it enters the sum, so where it enters negated it is negated first.
            let self_is_big = big_wide.w_add(small_wide.w_neg().w_shr_ct(lower));
            let other_is_big = small_wide.w_shr_ct(lower).w_sub(big_wide);
            wsel(big_is_self, self_is_big, other_is_big)
        } else {
            big_wide.w_add(small_wide.w_shr_ct(lower))
        };

        let is_zero = mask(result.w_is_zero());
        let leading = result.leading_same_ct();
        let delta = fb.wrapping_sub(leading);
        let base_position = big_exponent.cycle_widen().w_sub(raise.as_());
        let wide_delta: <E as Inflate>::Wide = delta.as_();
        let position = base_position.w_add(wide_delta);
        let over = mask(position > Self::max_exponent().cycle_widen());
        let under = mask(position < Self::min_exponent().cycle_widen());

        let main = Self {
            fraction: result.w_shl_ct(leading.wrapping_sub(fb)).deflate(),
            exponent: position.deflate(),
        };
        let exploded = Self::ct_escaped(result.w_shl_ct(leading.wrapping_sub(1)).w_shr_ct(fb).deflate());
        let vanished = Self::ct_escaped(result.w_shl_ct(leading.wrapping_sub(2)).w_shr_ct(fb).deflate());

        let mut out = main;
        out = Self::ct_pick(under, vanished, out);
        out = Self::ct_pick(over, exploded, out);
        out = Self::ct_pick(is_zero, Self::ZERO, out);
        out
    }

    #[doc(hidden)]
    #[inline]
    pub fn scalar_add_scalar_ct(&self, other: &Self) -> Self {
        let a = self.ct_class();
        let b = other.ct_class();
        let core = self.ct_sum_core(other, false);

        let mut out = *self;
        out = Self::ct_pick(a.vanished, *other, out);
        out = Self::ct_pick(
            b.exploded,
            Self::ct_pick(a.vanished, *other, Self::ct_undefined(&FINITE_PLUS_TRANSFINITE)),
            out,
        );
        out = Self::ct_pick(
            a.exploded,
            Self::ct_pick(b.vanished, *self, Self::ct_undefined(&TRANSFINITE_PLUS_FINITE)),
            out,
        );
        out = Self::ct_pick(a.vanished & b.vanished, Self::ct_undefined(&VANISHED_PLUS_VANISHED), out);
        out = Self::ct_pick(a.exploded & b.exploded, Self::ct_undefined(&TRANSFINITE_PLUS_TRANSFINITE), out);
        out = Self::ct_pick(b.zero, *self, out);
        out = Self::ct_pick(a.zero, *other, out);
        out = Self::ct_pick(a.infinite | b.infinite, Self::INFINITY, out);
        out = Self::ct_pick(b.undefined, *other, out);
        out = Self::ct_pick(a.undefined, *self, out);
        Self::ct_pick(a.normal & b.normal, core, out)
    }

    #[doc(hidden)]
    #[inline]
    pub fn scalar_subtract_scalar_ct(&self, other: &Self) -> Self {
        let a = self.ct_class();
        let b = other.ct_class();
        let core = self.ct_sum_core(other, true);
        let mut negated = *other;
        negated.scalar_negate_ct();

        let mut out = *self;
        out = Self::ct_pick(a.vanished, negated, out);
        out = Self::ct_pick(
            b.exploded,
            Self::ct_pick(a.vanished, negated, Self::ct_undefined(&FINITE_MINUS_TRANSFINITE)),
            out,
        );
        out = Self::ct_pick(
            a.exploded,
            Self::ct_pick(b.vanished, *self, Self::ct_undefined(&TRANSFINITE_MINUS_FINITE)),
            out,
        );
        out = Self::ct_pick(a.vanished & b.vanished, Self::ct_undefined(&VANISHED_MINUS_VANISHED), out);
        out = Self::ct_pick(a.exploded & b.exploded, Self::ct_undefined(&TRANSFINITE_MINUS_TRANSFINITE), out);
        out = Self::ct_pick(a.zero, negated, out);
        out = Self::ct_pick(b.zero, *self, out);
        out = Self::ct_pick(a.infinite | b.infinite, Self::INFINITY, out);
        out = Self::ct_pick(b.undefined, *other, out);
        out = Self::ct_pick(a.undefined, *self, out);
        Self::ct_pick(a.normal & b.normal, core, out)
    }

    // ───────────────────────────── Multiplication ─────────────────────────────

    /// The product for every class pair, and the mask of "both normal and the product vanished" (which `square` answers differently).
    #[inline(always)]
    fn ct_product(&self, other: &Self) -> (Self, Mask) {
        let a = self.ct_class();
        let b = other.ct_class();
        let both_normal = a.normal & b.normal;
        let fb = Self::fraction_bits();

        // One multiply serves every path. An escaped operand enters sign-extended and a normal one inflated, so the magnitude of the product is the product of the significands at some power-of-two scale, and every extraction below places its leading bit by count, which makes the scale irrelevant.
        let signed = self
            .fraction
            .inflate(self.exponent != Self::ambiguous_exponent())
            .w_mul(other.fraction.inflate(other.exponent != Self::ambiguous_exponent()));
        let negative = a.negative ^ b.negative;
        let magnitude = wsel(negative, signed.w_neg(), signed);
        let leading = magnitude.w_leading_zeros_ct();

        // An escaped result: the magnitude's leading bit placed at the class position, then the sign by the library's own negation.
        let escaped = |k: isize| -> Self {
            let positive = Self::ct_escaped(magnitude.w_shr_logical_ct(k).deflate());
            let mut flipped = positive;
            flipped.scalar_negate_ct();
            Self::ct_pick(negative, flipped, positive)
        };
        let mut exploded = escaped(fb.wrapping_sub(leading).wrapping_add(1));
        let mut vanished = escaped(fb.wrapping_sub(leading).wrapping_add(2));

        // Both normal: cycle position = pa + pb - origin + 1 - leading.
        let pa = self.exponent.cycle_widen();
        let pb = other.exponent.cycle_widen();
        let origin = Self::binade_origin().cycle_widen();
        let wide_one = E::one().cycle_widen();
        let leading_e: E = leading.as_();
        let mut position = pa.w_add(pb).w_sub(origin).w_add(wide_one).w_sub(leading_e.cycle_widen());
        let mut main_fraction: F = signed.w_shr_ct(fb.wrapping_sub(leading)).deflate();

        // -2^j × -2^k: both inflate to -2^FRAC and the product wraps the workspace to 0, so it is answered from the exponents alone.
        let neg_ones = both_normal
            & mask(self.fraction == Self::neg_one_normal())
            & mask(other.fraction == Self::neg_one_normal());
        position = wsel(neg_ones, wide_one.w_add(wide_one).w_add(pa).w_add(pb).w_sub(origin), position);
        main_fraction = sel(neg_ones, Self::pos_one_normal(), main_fraction);
        exploded = Self::ct_pick(neg_ones, Self::ct_escaped(Self::pos_one_exploded()), exploded);
        vanished = Self::ct_pick(neg_ones, Self::ct_escaped(Self::pos_one_vanished()), vanished);

        let over = mask(position > Self::max_exponent().cycle_widen());
        let under = mask(position < Self::min_exponent().cycle_widen());
        let mut main = Self {
            fraction: main_fraction,
            exponent: position.deflate(),
        };
        // A negative product whose magnitude is exactly a power of two extracts as the positive unit pattern: it belongs at the bottom of the binade below, which may be out of range.
        let edge = negative & !neg_ones & mask(main_fraction == Self::pos_one_normal());
        let below = main.exponent.wrapping_sub(&E::one());
        let rerouted = Self::ct_pick(
            mask(below == Self::ambiguous_exponent()),
            Self::ct_escaped(Self::neg_one_vanished()),
            Self {
                fraction: Self::neg_one_normal(),
                exponent: below,
            },
        );
        main = Self::ct_pick(edge, rerouted, main);
        main = Self::ct_pick(under, vanished, main);
        main = Self::ct_pick(over, exploded, main);

        // Not both normal.
        let mut out = Self::ct_pick(a.exploded | b.exploded, exploded, vanished);
        out = Self::ct_pick(a.vanished & b.exploded, Self::ct_undefined(&NEGLIGIBLE_MULTIPLY_TRANSFINITE), out);
        out = Self::ct_pick(a.exploded & b.vanished, Self::ct_undefined(&TRANSFINITE_MULTIPLY_NEGLIGIBLE), out);
        out = Self::ct_pick(a.zero | b.zero, Self::ZERO, out);
        out = Self::ct_pick(a.infinite | b.infinite, Self::INFINITY, out);
        out = Self::ct_pick(a.zero & b.infinite, Self::ct_undefined(&NEGLIGIBLE_MULTIPLY_TRANSFINITE), out);
        out = Self::ct_pick(a.infinite & b.zero, Self::ct_undefined(&TRANSFINITE_MULTIPLY_NEGLIGIBLE), out);
        out = Self::ct_pick(b.undefined, *other, out);
        out = Self::ct_pick(a.undefined, *self, out);
        (Self::ct_pick(both_normal, main, out), both_normal & under & !over)
    }

    #[doc(hidden)]
    #[inline]
    pub fn scalar_multiply_scalar_ct(&self, other: &Self) -> Self {
        self.ct_product(other).0
    }

    #[doc(hidden)]
    #[inline]
    pub fn square_ct(&self) -> Self {
        let (product, vanished) = self.ct_product(self);
        Self::ct_pick(vanished, Self::ct_escaped(Self::pos_one_vanished()), product)
    }

    // ───────────────────────────── Division ─────────────────────────────

    #[doc(hidden)]
    #[inline]
    pub fn scalar_divide_scalar_ct(&self, other: &Self) -> Self {
        let a = self.ct_class();
        let b = other.ct_class();
        let fb = Self::fraction_bits();
        let wide_one = F::one().sign_extend();

        // Restoring division of the magnitudes, one quotient bit per round. Every defined operand has a magnitude of at least 2^(FRAC-3) (the smallest is a vanished one), and the numerator is at most 2^(2·FRAC-1), so the quotient has at most FRAC+3 bits: the rounds above that would all give 0 and are skipped by starting the remainder at the numerator's top bits. A divisor below that bound belongs to a result the selects below replace.
        let numerator = self
            .fraction
            .inflate(self.exponent != Self::ambiguous_exponent())
            .w_shl(fb.wrapping_sub(1));
        let divisor = other.fraction.inflate(other.exponent != Self::ambiguous_exponent());
        let numerator_negative = mask(numerator.w_is_negative());
        let divisor_negative = mask(divisor.w_is_negative());
        let numerator_magnitude = wsel(numerator_negative, numerator.w_neg(), numerator);
        let divisor_magnitude = wsel(divisor_negative, divisor.w_neg(), divisor);
        let (quotient_magnitude, remainder) = divide_magnitudes(numerator_magnitude, divisor_magnitude, fb.wrapping_add(3));
        let quotient_negative = numerator_negative ^ divisor_negative;
        let truncated = wsel(quotient_negative, quotient_magnitude.w_neg(), quotient_magnitude);
        // The floor is one below the truncation for an inexact negative quotient.
        let inexact_negative: F::Wide = (quotient_negative & !mask(remainder.w_is_zero())).as_();
        let floored = truncated.w_sub(wide_one.w_and(inexact_negative));

        // Both normal.
        let leading = floored.leading_same_ct();
        let shift = leading.wrapping_sub(fb);
        let shift_e: E = shift.as_();
        let position = self
            .exponent
            .cycle_widen()
            .w_sub(other.exponent.cycle_widen())
            .w_add(Self::binade_origin().cycle_widen())
            .w_sub(shift_e.cycle_widen());
        let result_negative = mask(floored.w_is_negative());
        let over = mask(position > Self::max_exponent().cycle_widen());
        let under = mask(position < Self::min_exponent().cycle_widen());
        let mut main = Self {
            fraction: floored.w_shl_ct(shift).deflate(),
            exponent: position.deflate(),
        };
        main = Self::ct_pick(
            under,
            Self::ct_escaped(sel(result_negative, Self::neg_one_vanished(), Self::pos_one_vanished())),
            main,
        );
        main = Self::ct_pick(
            over,
            Self::ct_escaped(sel(result_negative, Self::neg_one_exploded(), Self::pos_one_exploded())),
            main,
        );

        // An escaped operand: the truncated quotient with its leading bit at the result class's position.
        let target = isel(a.vanished | b.exploded, 2, 1);
        let escape_shift = truncated.leading_same_ct().wrapping_sub(target);
        let escape = Self::ct_escaped(truncated.w_shr_ct(fb.wrapping_sub(escape_shift)).deflate());

        let mut out = escape;
        out = Self::ct_pick(a.vanished & b.vanished, Self::ct_undefined(&NEGLIGIBLE_DIVIDE_NEGLIGIBLE), out);
        out = Self::ct_pick(a.exploded & b.exploded, Self::ct_undefined(&TRANSFINITE_DIVIDE_TRANSFINITE), out);
        out = Self::ct_pick(a.zero | b.infinite, Self::ZERO, out);
        out = Self::ct_pick(
            a.infinite,
            Self::ct_pick(b.infinite, Self::ct_undefined(&TRANSFINITE_DIVIDE_TRANSFINITE), Self::INFINITY),
            out,
        );
        out = Self::ct_pick(
            b.zero,
            Self::ct_pick(a.zero, Self::ct_undefined(&NEGLIGIBLE_DIVIDE_NEGLIGIBLE), Self::INFINITY),
            out,
        );
        out = Self::ct_pick(b.undefined, *other, out);
        out = Self::ct_pick(a.undefined, *self, out);
        Self::ct_pick(a.normal & b.normal, main, out)
    }

    // ───────────────────────────── Square root ─────────────────────────────

    #[doc(hidden)]
    #[inline]
    pub fn sqrt_ct(&self) -> Self {
        let class = self.ct_class();
        let fb = Self::fraction_bits();
        let wide_zero = F::zero().sign_extend();
        let wide_one = F::one().sign_extend();
        let wide_three = wide_one.w_or(wide_one.w_shl(1));

        // Halve the logical exponent (an arithmetic shift, so it floors for both parities); an odd exponent moves its spare factor of two into the radicand.
        let odd = mask((self.exponent & E::one()) != E::zero());
        let logical = self.exponent ^ Self::binade_origin();
        let exponent = (logical >> 1isize) ^ Self::binade_origin();
        let aligned = self.fraction.inflate(true).w_shl(fb.wrapping_sub(1));
        let radicand = wsel(odd, aligned.w_shl(1), aligned);

        // Restoring root, one bit per round from the top bit pair down. The remainder stays under 2^(FRAC+2) and the root under 2^(FRAC+1), far below the workspace's sign bit, so the sign of the trial subtraction is its borrow.
        let mut remainder = wide_zero;
        let mut root = wide_zero;
        let mut round = fb;
        while round > 0 {
            round = round.wrapping_sub(1);
            let pair = radicand.w_shr_logical(round << 1).w_and(wide_three);
            remainder = remainder.w_shl(2).w_or(pair);
            let trial = remainder.w_sub(root.w_shl(2).w_or(wide_one));
            let fits = !mask(trial.w_is_negative());
            remainder = wsel(fits, trial, remainder);
            let fits_wide: F::Wide = fits.as_();
            root = root.w_shl(1).w_or(wide_one.w_and(fits_wide));
        }
        let rooted = Self {
            fraction: root.deflate(),
            exponent,
        };

        let mut out = Self::ct_undefined(&SQRT_EXPLODED);
        out = Self::ct_pick(class.vanished, Self::ct_undefined(&SQRT_VANISHED), out);
        out = Self::ct_pick(class.undefined | class.uniform, *self, out);
        // A normal with its stored top bit clear is negative.
        let normal = Self::ct_pick(mask(self.fraction.is_negative()), rooted, Self::ct_undefined(&SQRT_NEGATIVE));
        Self::ct_pick(class.normal, normal, out)
    }
}

/// An ordering as a code: -1 less, 0 equal, 1 greater, 2 unordered.
#[inline(always)]
fn ordering(code: isize) -> Option<Ordering> {
    match code {
        -1 => Some(Ordering::Less),
        0 => Some(Ordering::Equal),
        1 => Some(Ordering::Greater),
        _ => None,
    }
}

/// -1, 0 or 1 as `a` is below, equal to or above `b`, both read unsigned.
#[inline(always)]
fn unsigned_order<T: FullInt>(a: T, b: T) -> isize {
    let (a, b) = (a.into_unsigned(), b.into_unsigned());
    ((a > b) as isize).wrapping_sub((a < b) as isize)
}

#[allow(private_bounds)]
impl<F: Integer, E: Integer> Scalar<F, E>
where
    Scalar<F, E>: ScalarConstants,
{
    // ───────────────────────────── The switch, continued ─────────────────────────────

    #[inline]
    pub(crate) fn compare(&self, other: &Self) -> Option<Ordering> {
        #[cfg(feature = "ct")]
        {
            if Self::CT_KERNEL { self.compare_ct(other) } else { self.compare_vt(other) }
        }
        #[cfg(not(feature = "ct"))]
        {
            self.compare_vt(other)
        }
    }

    /// The largest integer Scalar not above this value. A vanished value floors to Zero or to -1 by its sign; the other non-normal classes are returned as they are.
    #[inline]
    pub fn floor(&self) -> Self {
        #[cfg(feature = "ct")]
        {
            if Self::CT_KERNEL { self.floor_ct() } else { self.floor_vt() }
        }
        #[cfg(not(feature = "ct"))]
        {
            self.floor_vt()
        }
    }

    /// The smallest integer Scalar not below this value.
    #[inline]
    pub fn ceil(&self) -> Self {
        #[cfg(feature = "ct")]
        {
            if Self::CT_KERNEL { self.ceil_ct() } else { self.ceil_vt() }
        }
        #[cfg(not(feature = "ct"))]
        {
            self.ceil_vt()
        }
    }

    /// The nearest integer Scalar, a tie going to the even one.
    #[inline]
    pub fn round(&self) -> Self {
        #[cfg(feature = "ct")]
        {
            if Self::CT_KERNEL { self.round_ct() } else { self.round_vt() }
        }
        #[cfg(not(feature = "ct"))]
        {
            self.round_vt()
        }
    }

    // ───────────────────────────── Comparison ─────────────────────────────

    #[doc(hidden)]
    #[inline]
    pub fn compare_ct(&self, other: &Self) -> Option<Ordering> {
        let a = self.ct_class();
        let b = other.ct_class();

        // Both normal: sign first, then the exponent (reversed for negatives), then the stored fraction, whose unsigned order is the value's order within a binade.
        let exponent_order = unsigned_order(self.exponent, other.exponent);
        // The two orders are weighed in one sum, the exponent's at twice the fraction's, so no select is keyed on the exponents being equal: written as a select, the compiler branched on it to skip the fraction comparison.
        let weighed = isel(a.negative, exponent_order.wrapping_neg(), exponent_order)
            .wrapping_shl(1)
            .wrapping_add(unsigned_order(self.fraction, other.fraction));
        let same_sign = ((weighed > 0) as isize).wrapping_sub((weighed < 0) as isize);
        let normal = isel(a.negative ^ b.negative, isel(a.negative, -1, 1), same_sign);

        let self_side = isel(a.positive, 1, -1);
        let mut code = self_side.wrapping_neg();
        code = isel(a.exploded | b.vanished, self_side, code);
        code = isel(a.positive ^ b.positive, self_side, code);
        code = isel(
            ((a.exploded & b.exploded) | (a.vanished & b.vanished)) & !(a.negative ^ b.negative),
            2,
            code,
        );
        code = isel(b.zero, self_side, code);
        code = isel(a.zero, isel(b.positive, -1, 1), code);
        code = isel(a.zero & b.zero, 0, code);
        code = isel(a.undefined | a.infinite | b.undefined | b.infinite, 2, code);
        ordering(isel(a.normal & b.normal, normal, code))
    }

    // ───────────────────────────── Rounding to an integer ─────────────────────────────

    /// The logical exponent (the power of two of the binade) as an isize, pinned at the isize range.
    #[inline(always)]
    fn ct_logical_exponent(&self) -> isize {
        let logical = self.exponent ^ Self::binade_origin();
        let cast: isize = logical.as_();
        let back: E = cast.as_();
        isel(
            mask(back == logical),
            cast,
            isel(mask(logical.is_negative()), isize::MIN, isize::MAX),
        )
    }

    #[doc(hidden)]
    #[inline]
    pub fn floor_ct(&self) -> Self {
        let class = self.ct_class();
        let fb = Self::fraction_bits();
        let k = self.ct_logical_exponent();
        let below_one = Self::ct_pick(class.negative, Self::NEG_ONE, Self::ZERO);
        // The count of fraction bits below the units place, reduced into the width: outside 1..FRAC it belongs to a result the selects replace.
        let low_bits = fb.wrapping_sub(k).wrapping_sub(1) & fb.wrapping_sub(1);
        let keep: F = !((F::one() << low_bits).wrapping_sub(&F::one()));
        let cleared = Self {
            fraction: self.fraction & keep,
            exponent: self.exponent,
        };
        let mut normal = cleared;
        normal = Self::ct_pick(mask(k >= fb.wrapping_sub(1)), *self, normal);
        normal = Self::ct_pick(mask(k < 0), below_one, normal);
        let escaped = Self::ct_pick(class.vanished, below_one, *self);
        Self::ct_pick(class.normal, normal, escaped)
    }

    #[doc(hidden)]
    #[inline]
    pub fn ceil_ct(&self) -> Self {
        let floor = self.floor_ct();
        let whole = mask(floor.fraction == self.fraction) & mask(floor.exponent == self.exponent);
        Self::ct_pick(whole, floor, floor.scalar_add_scalar_ct(&Self::ONE))
    }

    #[doc(hidden)]
    #[inline]
    pub fn round_ct(&self) -> Self {
        let class = self.ct_class();
        let fb = Self::fraction_bits();
        let e = self.ct_logical_exponent();
        let floor = self.floor_ct();
        let up = floor.scalar_add_scalar_ct(&Self::ONE);
        let whole = mask(floor.fraction == self.fraction) & mask(floor.exponent == self.exponent);

        // The half bit, everything below it, and the units bit, each at a position reduced into the width (out of it, the result is one the selects replace).
        let guard_position = fb.wrapping_sub(e).wrapping_sub(2);
        let guard_shift = guard_position & fb.wrapping_sub(1);
        let guard = (self.fraction >> guard_shift) & F::one();
        let sticky = self.fraction & (F::one() << guard_shift).wrapping_sub(&F::one());
        let units_position = guard_position.wrapping_add(1);
        let units = (self.fraction >> (units_position & fb.wrapping_sub(1))) & F::one();

        // A tie goes to the even integer.
        let mut normal = Self::ct_pick(mask(units != F::zero()), up, floor);
        // ±0.5: the units bit is past the fraction. Both round to Zero, which is the floor of +0.5 and one above the floor of -0.5.
        normal = Self::ct_pick(mask(units_position >= fb), Self::ct_pick(class.negative, up, floor), normal);
        normal = Self::ct_pick(mask(sticky != F::zero()), up, normal);
        normal = Self::ct_pick(mask(guard == F::zero()), floor, normal);
        normal = Self::ct_pick(mask(e >= fb.wrapping_sub(1)), floor, normal);
        normal = Self::ct_pick(whole, floor, normal);
        normal = Self::ct_pick(mask(e < -1), Self::ZERO, normal);
        let escaped = Self::ct_pick(class.vanished, Self::ZERO, *self);
        Self::ct_pick(class.normal, normal, escaped)
    }

    // ───────────────────────────── Integers in and out ─────────────────────────────

    /// The Scalar of an integer given as magnitude and sign: the magnitude's top bits, truncated to the fraction. `is_min` marks the most negative value of a signed source of `bits` bits, which the variable-time conversion answers on its own terms.
    #[doc(hidden)]
    #[inline]
    pub fn ct_from_integer(magnitude: u128, negative: bool, is_min: bool, bits: isize) -> Self {
        let fb = Self::fraction_bits();
        let negative = mask(negative);
        let largest: isize = E::max_value().saturate();
        let exponent_of = |logical: isize| -> E {
            let cast: E = logical.as_();
            cast ^ Self::binade_origin()
        };
        let significant = 128isize.wrapping_sub(crate::core::ct::leading_zeros_128(magnitude));
        let logical = significant.wrapping_sub(1);
        // The leading bit goes to the fraction's top bit, from either side.
        let shift = fb.wrapping_sub(significant);
        let down: F = (magnitude >> (shift.wrapping_neg() & 127)).as_();
        let narrow: F = magnitude.as_();
        let up = narrow << (shift & fb.wrapping_sub(1));
        let fraction = sel(mask(shift < 0), down, up);

        let mut out = Self {
            fraction,
            exponent: exponent_of(logical),
        };
        // A negative power of two sits at the bottom of the binade below; anything else is its two's complement.
        let negated = Self::ct_pick(
            mask(fraction == Self::pos_one_normal()),
            Self {
                fraction: Self::neg_one_normal(),
                exponent: exponent_of(logical.wrapping_sub(1)),
            },
            Self {
                fraction: fraction.wrapping_neg(),
                exponent: exponent_of(logical),
            },
        );
        out = Self::ct_pick(negative, negated, out);
        out = Self::ct_pick(
            mask(logical > largest),
            Self::ct_escaped(sel(negative, Self::neg_one_exploded(), Self::pos_one_exploded())),
            out,
        );
        // `bits` and the exponent's range are properties of the types, so this choice is made when the function is compiled.
        let most_negative = if bits.wrapping_sub(2) > largest {
            Self::ct_escaped(Self::neg_one_exploded())
        } else {
            Self {
                fraction: Self::neg_one_normal(),
                exponent: exponent_of(bits.wrapping_sub(2)),
            }
        };
        out = Self::ct_pick(mask(is_min), most_negative, out);
        Self::ct_pick(mask(magnitude == 0), Self::ZERO, out)
    }

    /// This Scalar as an integer: the floor of a value in range, the nearest end of the range past it.
    #[doc(hidden)]
    #[inline]
    pub fn ct_to_integer<T: FullInt>(&self) -> T {
        let class = self.ct_class();
        let fb = Self::fraction_bits();
        let target_bits = T::BITS as isize;
        // A binade this far down floors to the sign fill whatever its exact depth, and pinning it there keeps the shift count inside isize.
        let e = self.ct_logical_exponent();
        let e = isel(mask(e < -512), -512, e);
        let effective: i128 = self.fraction.inflate(true).as_();
        // In range, the shifted value fits the target, so its low bits are the answer and the top of a 128-bit workspace is never needed.
        let value = effective.w_shl_ct(e.wrapping_sub(fb).wrapping_add(1));
        let maximum: i128 = T::max_value().as_();
        let minimum: i128 = T::min_value().as_();
        let out = if T::SIGNED {
            let end = wsel(class.negative, minimum, maximum);
            let normal = wsel(mask(e >= target_bits.wrapping_sub(1)), end, value);
            let mut escaped = 0i128;
            escaped = wsel(class.exploded, end, escaped);
            escaped = wsel(class.infinite, maximum, escaped);
            escaped = wsel(class.zero | class.undefined, 0, escaped);
            wsel(class.normal, normal, escaped)
        } else {
            let normal = wsel(mask(e >= target_bits), maximum, value);
            let mut escaped = 0i128;
            escaped = wsel(class.exploded | class.infinite, maximum, escaped);
            escaped = wsel(class.zero | class.undefined, 0, escaped);
            wsel(class.negative, 0, wsel(class.normal, normal, escaped))
        };
        out.as_()
    }
}
