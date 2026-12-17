//! Constant-time Circle arithmetic, and the switch between it and the variable-time kernels. Built the way constant_time.rs builds the Scalar kernels: the normal path's arithmetic on whatever bits arrive, every special outcome beside it, and a chain of mask selects in the reverse of the variable-time order of tests.

use crate::core::ct::{divide_magnitudes, exponent_gap, isel, mask, sel, wsel, Mask};
use crate::core::integer::*;
use crate::core::undefined::*;
use crate::{Circle, CircleConstants, Integer, Scalar, ScalarConstants};

/// The class of a Circle as masks.
struct Class {
    normal: Mask,
    undefined: Mask,
    zero: Mask,
    infinite: Mask,
    exploded: Mask,
    vanished: Mask,
}

/// The run of equal leading bits of a fraction.
#[inline(always)]
fn leading_same<F: Integer>(x: F) -> isize {
    let ones = x.leading_ones() as isize;
    let zeros = x.leading_zeros() as isize;
    isel(mask(ones > zeros), ones, zeros)
}

#[inline(always)]
fn smaller(a: isize, b: isize) -> isize {
    isel(mask(a < b), a, b)
}

#[allow(private_bounds)]
impl<F: Integer, E: Integer> Circle<F, E>
where
    Circle<F, E>: CircleConstants,
    Scalar<F, E>: ScalarConstants,
{
    // ───────────────────────────── The switch ─────────────────────────────

    /// True where the constant-time kernels cover this rung: see `Scalar::CT_KERNEL`.
    #[doc(hidden)]
    pub const CT_KERNEL: bool = F::BITS <= 64 && E::BITS <= 64;

    #[inline]
    pub(crate) fn circle_add_circle(&self, other: &Self) -> Self {
        #[cfg(feature = "ct")]
        {
            if Self::CT_KERNEL { self.circle_add_circle_ct(other) } else { self.circle_add_circle_vt(other) }
        }
        #[cfg(not(feature = "ct"))]
        {
            self.circle_add_circle_vt(other)
        }
    }

    #[inline]
    pub(crate) fn circle_subtract_circle(&self, other: &Self) -> Self {
        #[cfg(feature = "ct")]
        {
            if Self::CT_KERNEL { self.circle_subtract_circle_ct(other) } else { self.circle_subtract_circle_vt(other) }
        }
        #[cfg(not(feature = "ct"))]
        {
            self.circle_subtract_circle_vt(other)
        }
    }

    #[inline]
    pub(crate) fn circle_multiply_circle(&self, other: &Self) -> Self {
        #[cfg(feature = "ct")]
        {
            if Self::CT_KERNEL { self.circle_multiply_circle_ct(other) } else { self.circle_multiply_circle_vt(other) }
        }
        #[cfg(not(feature = "ct"))]
        {
            self.circle_multiply_circle_vt(other)
        }
    }

    #[inline]
    pub(crate) fn circle_negate(&mut self) {
        #[cfg(feature = "ct")]
        {
            if Self::CT_KERNEL { self.circle_negate_ct() } else { self.circle_negate_vt() }
        }
        #[cfg(not(feature = "ct"))]
        {
            self.circle_negate_vt()
        }
    }

    // ───────────────────────────── Helpers ─────────────────────────────

    #[inline(always)]
    fn ct_class(&self) -> Class {
        let normal = mask(self.exponent != Self::ambiguous_exponent());
        let prefix_r: i8 = self.real.sa();
        let prefix_i: i8 = self.imaginary.sa();
        let (r, i) = (prefix_r as u8, prefix_i as u8);
        let class_xor = (r ^ (r << 1)) | (i ^ (i << 1));
        let n1 = mask(class_xor & 0x80 != 0);
        let n2 = mask((class_xor & 0xC0) == 0x40);
        let zero = !normal & mask((prefix_r == 0) & (prefix_i == 0));
        let infinite = !normal & mask((prefix_r == -1) & (prefix_i == -1));
        Class {
            normal,
            undefined: !normal & !zero & !infinite & !n1 & !n2,
            zero,
            infinite,
            exploded: !normal & n1,
            vanished: !normal & n2,
        }
    }

    /// `a` where the mask is set, `b` where it is clear.
    #[inline(always)]
    fn ct_pick(m: Mask, a: Self, b: Self) -> Self {
        Self {
            real: sel(m, a.real, b.real),
            imaginary: sel(m, a.imaginary, b.imaginary),
            exponent: sel(m, a.exponent, b.exponent),
        }
    }

    #[inline(always)]
    fn ct_escaped(real: F, imaginary: F) -> Self {
        Self {
            real,
            imaginary,
            exponent: Self::ambiguous_exponent(),
        }
    }

    #[inline(always)]
    fn ct_undefined(state: &Undefined) -> Self {
        Self::ct_escaped(state.prefix.sa(), state.prefix.sa())
    }

    /// A canonical fraction pair at a cycle position: the Circle there, or its escape past either end of the range.
    #[inline(always)]
    fn ct_settle(real: F, imaginary: F, position: <E as Inflate>::Wide) -> Self {
        let over = mask(position > Self::max_exponent().cycle_widen());
        let under = mask(position < Self::min_exponent().cycle_widen());
        let mut out = Self {
            real,
            imaginary,
            exponent: position.deflate(),
        };
        out = Self::ct_pick(under, Self::ct_escaped(real >> 1isize, imaginary >> 1isize), out);
        Self::ct_pick(over, Self::ct_escaped(real, imaginary), out)
    }

    // ───────────────────────────── Negation ─────────────────────────────

    #[doc(hidden)]
    #[inline]
    pub fn circle_negate_ct(&mut self) {
        let class = self.ct_class();
        let fb = Self::fraction_bits();
        let (real, imaginary, exponent) = (self.real, self.imaginary, self.exponent);
        let reduce = fb.wrapping_sub(1);

        // A component at the fraction's most negative value has no negative of its own width: it becomes the positive unit one binade up, and the other component halves to follow.
        let real_edge = mask(real == Self::neg_one_normal());
        let imaginary_edge = !real_edge & mask(imaginary == Self::neg_one_normal());
        let edge = real_edge | imaginary_edge;
        let edge_real = sel(real_edge, Self::pos_one_normal(), (real >> 1isize).wrapping_neg());
        let edge_imaginary = sel(real_edge, (imaginary >> 1isize).wrapping_neg(), Self::pos_one_normal());

        // Otherwise the two's complement of both, renormalized: negating can free leading bits (a power of two's negative needs one bit fewer).
        let flipped_real = real.wrapping_neg();
        let flipped_imaginary = imaginary.wrapping_neg();
        let run = smaller(leading_same(flipped_real), leading_same(flipped_imaginary));
        let by_one = run.wrapping_sub(1) & reduce;
        let by_two = run.wrapping_sub(2) & reduce;
        let loose = mask(run > 1);

        // Normal.
        let drop: E = run.wrapping_sub(1).as_();
        let position = exponent.cycle_widen().w_sub(drop.cycle_widen());
        let under = mask(position < Self::min_exponent().cycle_widen());
        let both_zero = mask(run == fb) & !mask(flipped_real.is_negative()) & !mask(flipped_imaginary.is_negative());
        let mut normal = Self {
            real: flipped_real << by_one,
            imaginary: flipped_imaginary << by_one,
            exponent: position.deflate(),
        };
        normal = Self::ct_pick(under, Self::ct_escaped(flipped_real << by_two, flipped_imaginary << by_two), normal);
        normal = Self::ct_pick(both_zero, Self::ct_escaped(flipped_real, flipped_imaginary), normal);
        normal = Self::ct_pick(
            loose,
            normal,
            Self {
                real: flipped_real,
                imaginary: flipped_imaginary,
                exponent,
            },
        );
        normal = Self::ct_pick(
            edge,
            Self {
                real: edge_real,
                imaginary: edge_imaginary,
                exponent: exponent.wrapping_add(&E::one()),
            },
            normal,
        );

        // Escaped: the same, held to the class's shape with no exponent to move.
        let exploded = Self::ct_pick(
            edge,
            Self::ct_escaped(edge_real, edge_imaginary),
            Self::ct_pick(
                loose,
                Self::ct_escaped(flipped_real << by_one, flipped_imaginary << by_one),
                Self::ct_escaped(flipped_real, flipped_imaginary),
            ),
        );
        let mut vanished = Self::ct_escaped(flipped_real, flipped_imaginary);
        vanished = Self::ct_pick(mask(run < 2), Self::ct_escaped(flipped_real >> 1isize, flipped_imaginary >> 1isize), vanished);
        vanished = Self::ct_pick(mask(run > 2), Self::ct_escaped(flipped_real << by_two, flipped_imaginary << by_two), vanished);
        // Zero, Infinity and undefined carry no sign: both prefixes equal, with their top three bits uniform.
        let prefix_r: i8 = real.sa();
        let prefix_i: i8 = imaginary.sa();
        let top_three = prefix_r >> 5;
        let signless = mask(prefix_r == prefix_i) & mask((top_three == 0) | (top_three == -1));
        let mut escaped = Self::ct_pick(class.vanished, vanished, exploded);
        escaped = Self::ct_pick(signless, *self, escaped);

        *self = Self::ct_pick(class.normal, normal, escaped);
    }

    // ───────────────────────────── Addition and subtraction ─────────────────────────────

    #[inline(always)]
    fn ct_sum_core(&self, other: &Self, subtract: bool) -> Self {
        let big_is_self = mask(self.exponent.into_unsigned() > other.exponent.into_unsigned());
        let big = Self::ct_pick(big_is_self, *self, *other);
        let small = Self::ct_pick(big_is_self, *other, *self);

        let gap = exponent_gap(big.exponent, small.exponent);
        let fb = Self::fraction_bits();
        let headroom = fb.wrapping_sub(1);
        let raise = isel(mask(gap < headroom), gap, headroom);
        let lower = gap.wrapping_sub(raise);
        let component = |big: F, small: F| -> F::Wide {
            let big = big.sign_extend().w_shl_ct(raise);
            let small = small.sign_extend();
            if subtract {
                wsel(
                    big_is_self,
                    big.w_add(small.w_neg().w_shr_ct(lower)),
                    small.w_shr_ct(lower).w_sub(big),
                )
            } else {
                big.w_add(small.w_shr_ct(lower))
            }
        };
        let real = component(big.real, small.real);
        let imaginary = component(big.imaginary, small.imaginary);
        let both_zero = mask(real.w_is_zero()) & mask(imaginary.w_is_zero());

        let leading = smaller(real.leading_same_ct(), imaginary.leading_same_ct());
        let delta: <E as Inflate>::Wide = fb.wrapping_sub(leading).wrapping_add(1).as_();
        let shift = leading.wrapping_sub(fb).wrapping_sub(1);
        let settled = Self::ct_settle(
            real.w_shl_ct(shift).deflate(),
            imaginary.w_shl_ct(shift).deflate(),
            big.exponent.cycle_widen().w_sub(raise.as_()).w_add(delta),
        );
        Self::ct_pick(both_zero, Self::ZERO, settled)
    }

    #[doc(hidden)]
    #[inline]
    pub fn circle_add_circle_ct(&self, other: &Self) -> Self {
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
    pub fn circle_subtract_circle_ct(&self, other: &Self) -> Self {
        let a = self.ct_class();
        let b = other.ct_class();
        let core = self.ct_sum_core(other, true);
        let mut negated = *other;
        negated.circle_negate_ct();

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

    #[doc(hidden)]
    #[inline]
    pub fn circle_multiply_circle_ct(&self, other: &Self) -> Self {
        let a = self.ct_class();
        let b = other.ct_class();
        let fb = Self::fraction_bits();

        // (a + bi)(c + di) = (ac - bd) + (ad + bc)i, each product halved to keep the sums inside the workspace. One set of products serves every path.
        let (ar, ai) = (self.real.sign_extend(), self.imaginary.sign_extend());
        let (br, bi) = (other.real.sign_extend(), other.imaginary.sign_extend());
        let real = ar.w_mul(br).w_shr(1).w_sub(ai.w_mul(bi).w_shr(1));
        let imaginary = ar.w_mul(bi).w_shr(1).w_add(ai.w_mul(br).w_shr(1));
        let both_zero = mask(real.w_is_zero()) & mask(imaginary.w_is_zero());
        let leading = smaller(real.leading_same_ct(), imaginary.leading_same_ct());
        let placed = |shift: isize| -> (F, F) {
            (
                real.w_shl_ct(shift).w_shr(fb).deflate(),
                imaginary.w_shl_ct(shift).w_shr(fb).deflate(),
            )
        };

        // Both normal.
        let (normal_real, normal_imaginary) = placed(leading.wrapping_sub(1));
        let adjust: E = leading.wrapping_sub(3).as_();
        let position = self
            .exponent
            .cycle_widen()
            .w_add(other.exponent.cycle_widen())
            .w_sub(adjust.sign_extend())
            .w_sub(Self::binade_origin().cycle_widen())
            .w_add(E::one().cycle_widen());
        let normal = Self::ct_pick(both_zero, Self::ZERO, Self::ct_settle(normal_real, normal_imaginary, position));

        // An escaped operand: the product at the result class's shape.
        let (escaped_real, escaped_imaginary) = placed(leading.wrapping_add(isel(a.exploded | b.exploded, -1, -2)));
        let mut out = Self::ct_escaped(escaped_real, escaped_imaginary);
        out = Self::ct_pick(a.vanished & b.exploded, Self::ct_undefined(&NEGLIGIBLE_MULTIPLY_TRANSFINITE), out);
        out = Self::ct_pick(a.exploded & b.vanished, Self::ct_undefined(&TRANSFINITE_MULTIPLY_NEGLIGIBLE), out);
        out = Self::ct_pick(a.zero | b.zero, Self::ZERO, out);
        out = Self::ct_pick(a.infinite | b.infinite, Self::INFINITY, out);
        out = Self::ct_pick(a.zero & b.infinite, Self::ct_undefined(&NEGLIGIBLE_MULTIPLY_TRANSFINITE), out);
        out = Self::ct_pick(a.infinite & b.zero, Self::ct_undefined(&TRANSFINITE_MULTIPLY_NEGLIGIBLE), out);
        out = Self::ct_pick(b.undefined, *other, out);
        out = Self::ct_pick(a.undefined, *self, out);
        Self::ct_pick(a.normal & b.normal, normal, out)
    }
}

#[allow(private_bounds)]
impl<F: Integer, E: Integer> Circle<F, E>
where
    Circle<F, E>: CircleConstants,
    Scalar<F, E>: ScalarConstants,
{
    #[inline]
    pub(crate) fn circle_divide_circle(&self, other: &Self) -> Self {
        #[cfg(feature = "ct")]
        {
            if Self::CT_KERNEL { self.circle_divide_circle_ct(other) } else { self.circle_divide_circle_vt(other) }
        }
        #[cfg(not(feature = "ct"))]
        {
            self.circle_divide_circle_vt(other)
        }
    }

    /// A fraction pair raised until its larger component is canonical, with the count of places it was raised, and the mask of a pair that is zero in both components.
    #[inline(always)]
    fn ct_canonical_pair(real: F, imaginary: F) -> (F, F, isize, Mask) {
        let both_zero = mask(real == F::zero()) & mask(imaginary == F::zero());
        let raise = smaller(leading_same(real), leading_same(imaginary)).wrapping_sub(1);
        let raise = isel(mask(raise <= 0), 0, raise) & Self::fraction_bits().wrapping_sub(1);
        (real << raise, imaginary << raise, raise, both_zero)
    }

    // ───────────────────────────── Division ─────────────────────────────

    #[doc(hidden)]
    #[inline]
    pub fn circle_divide_circle_ct(&self, other: &Self) -> Self {
        let a = self.ct_class();
        let b = other.ct_class();
        let both_normal = a.normal & b.normal;
        let fb = Self::fraction_bits();
        let wide_one = E::one().cycle_widen();

        let (nr, ni, numerator_raise, numerator_zero) = Self::ct_canonical_pair(self.real, self.imaginary);
        let (dr, di, divisor_raise, divisor_zero) = Self::ct_canonical_pair(other.real, other.imaginary);
        // Between normals, an operand with a component at the fraction's most negative value is halved first: the reciprocal multiply is one bit short for it. (An escaped operand is not; its exponent is gone, and the variable-time kernel leaves it.)
        let numerator_halved = both_normal & (mask(nr == F::min_value()) | mask(ni == F::min_value()));
        let divisor_halved = both_normal & (mask(dr == F::min_value()) | mask(di == F::min_value()));
        let ar = sel(numerator_halved, nr >> 1isize, nr).sign_extend();
        let ai = sel(numerator_halved, ni >> 1isize, ni).sign_extend();
        let br = sel(divisor_halved, dr >> 1isize, dr).sign_extend();
        let bi = sel(divisor_halved, di >> 1isize, di).sign_extend();

        // (a + bi)/(c + di) = ((ac + bd) + (bc - ad)i) / (c² + d²), by a fixed-point reciprocal of the divisor's squared magnitude. A canonical divisor's squared magnitude, taken down FRAC places, lies in [2^(FRAC-4), 2^(FRAC-1)), so the reciprocal of 2^(2·FRAC-2) by it has at most FRAC+3 bits.
        let squared = br.w_mul(br).w_add(bi.w_mul(bi));
        let scale = F::one().sign_extend().w_shl(fb.wrapping_shl(1).wrapping_sub(2));
        let (reciprocal, _) = divide_magnitudes(scale, squared.w_shr_logical(fb), fb.wrapping_add(3));
        let real_numerator = ar.w_mul(br).w_add(ai.w_mul(bi));
        let imaginary_numerator = ai.w_mul(br).w_sub(ar.w_mul(bi));
        let real_scaled = real_numerator.w_shr(fb);
        let imaginary_scaled = imaginary_numerator.w_shr(fb);
        let real_first = real_scaled.w_mul(reciprocal);
        let imaginary_first = imaginary_scaled.w_mul(reciprocal);
        // A quotient component of magnitude 2 or more wraps the workspace, which shows as a sign flipped against the positive reciprocal: both are then taken with one more numerator bit dropped.
        let wrapped = (mask(real_first.w_is_negative()) ^ mask(real_scaled.w_is_negative()))
            | (mask(imaginary_first.w_is_negative()) ^ mask(imaginary_scaled.w_is_negative()));
        let real = wsel(wrapped, real_numerator.w_shr(fb.wrapping_add(1)).w_mul(reciprocal), real_first);
        let imaginary = wsel(wrapped, imaginary_numerator.w_shr(fb.wrapping_add(1)).w_mul(reciprocal), imaginary_first);
        let leading = smaller(real.leading_same_ct(), imaginary.leading_same_ct());
        let placed = |shift: isize| -> (F, F) {
            (
                real.w_shl_ct(shift).w_shr(fb).deflate(),
                imaginary.w_shl_ct(shift).w_shr(fb).deflate(),
            )
        };

        // Both normal: the exponents, with every value-preserving shift above accounted for.
        let (normal_real, normal_imaginary) = placed(leading.wrapping_sub(1));
        let numerator_raise_e: E = numerator_raise.as_();
        let divisor_raise_e: E = divisor_raise.as_();
        let bump = |m: Mask| -> <E as Inflate>::Wide {
            let wide: <E as Inflate>::Wide = m.as_();
            wide_one.w_and(wide)
        };
        let numerator_position = self
            .exponent
            .cycle_widen()
            .w_sub(numerator_raise_e.cycle_widen())
            .w_add(bump(numerator_halved))
            .w_add(bump(wrapped));
        let divisor_position = other
            .exponent
            .cycle_widen()
            .w_sub(divisor_raise_e.cycle_widen())
            .w_add(bump(divisor_halved));
        let shift_e: E = leading.wrapping_sub(1).as_();
        let position = numerator_position
            .w_sub(divisor_position)
            .w_add(Self::binade_origin().cycle_widen())
            .w_sub(shift_e.sign_extend());
        let mut normal = Self::ct_settle(normal_real, normal_imaginary, position);
        normal = Self::ct_pick(divisor_zero, Self::INFINITY, normal);
        normal = Self::ct_pick(numerator_zero, Self::ZERO, normal);

        // An escaped operand: the quotient at the result class's shape.
        let (escaped_real, escaped_imaginary) = placed(leading.wrapping_add(isel(a.vanished | b.exploded, -2, -1)));
        let mut out = Self::ct_escaped(escaped_real, escaped_imaginary);
        out = Self::ct_pick(divisor_zero, Self::INFINITY, out);
        out = Self::ct_pick(numerator_zero, Self::ZERO, out);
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
        Self::ct_pick(both_normal, normal, out)
    }
}
