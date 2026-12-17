//! Constant-time building blocks.
//!
//! A constant-time operation executes the same instructions, in the same order, at every input: no branch, no table index and no loop count depends on a value. Every decision is replaced by computing both outcomes and keeping one thru a mask, a word that is all ones (keep) or all zeros (drop).
//!
//! The source cannot guarantee this by itself: a compiler may turn a mask select back into a branch. The guarantee is the generated code, checked per target by `tools/ct_check`.

use crate::core::integer::{Cast, FullInt, Integer, WideOps};

/// All ones (-1) or all zeros.
pub(crate) type Mask = isize;

/// The mask of a condition. The condition itself has to be computed without a branch: comparisons and the non-short-circuit `&`, `|`, `^` on `bool` are; `&&` and `||` are not.
#[inline(always)]
pub(crate) fn mask(condition: bool) -> Mask {
    (condition as isize).wrapping_neg()
}

/// `a` where the mask is set, `b` where it is clear.
#[inline(always)]
pub(crate) fn isel(m: Mask, a: isize, b: isize) -> isize {
    b ^ ((a ^ b) & m)
}

/// `a` where the mask is set, `b` where it is clear, for a fraction or an exponent.
#[inline(always)]
pub(crate) fn sel<T: Integer>(m: Mask, a: T, b: T) -> T {
    let wide_mask: T = m.as_();
    b ^ ((a ^ b) & wide_mask)
}

/// `a` where the mask is set, `b` where it is clear, for a double-width workspace value.
#[inline(always)]
pub(crate) fn wsel<W: WideOps + FullInt>(m: Mask, a: W, b: W) -> W {
    let wide_mask: W = m.as_();
    b.w_xor(a.w_xor(b).w_and(wide_mask))
}

/// Leading zeros of a 128-bit value, from the two halves' counts and a mask. (The compiler's own 128-bit count is free to branch on the high half.) 128 for zero.
#[inline(always)]
pub(crate) fn leading_zeros_128(x: u128) -> isize {
    let high = (x >> 64) as u64;
    let low = x as u64;
    let high_empty = mask(high == 0);
    (high.leading_zeros() as isize).wrapping_add((low.leading_zeros() as isize) & high_empty)
}

/// The unsigned distance `big - small` on the exponent cycle as an isize, pinned at isize::MAX when it does not fit (an exponent as wide as isize or wider). Matches `into_unsigned().saturate()`.
#[inline(always)]
pub(crate) fn exponent_gap<E: Integer>(big: E, small: E) -> isize {
    let distance = big.wrapping_sub(&small).into_unsigned();
    let cast: isize = distance.as_();
    let back: E::Unsigned = cast.as_();
    let fits = mask((back == distance) & (cast >= 0));
    isel(fits, cast, isize::MAX)
}

/// Restoring division of two magnitudes held in a workspace, one quotient bit per round: the quotient's low `rounds` bits and the remainder. The caller chooses `rounds` to cover every bit the quotient can have, which is a property of the operand widths and not of their values; the numerator's bits above that enter as the starting remainder. Exact when that starting remainder is below the divisor and twice the divisor is below the workspace's sign bit; otherwise the result is meaningless, and harmless.
#[inline(always)]
pub(crate) fn divide_magnitudes<W: WideOps + FullInt>(numerator: W, divisor: W, rounds: isize) -> (W, W) {
    let one = W::one();
    let mut remainder = numerator.w_shr_logical(rounds);
    let mut quotient = W::zero();
    let mut round = rounds;
    while round > 0 {
        round = round.wrapping_sub(1);
        let incoming = numerator.w_shr_logical(round).w_and(one);
        remainder = remainder.w_shl(1).w_or(incoming);
        let trial = remainder.w_sub(divisor);
        let fits = !mask(trial.w_is_negative());
        remainder = wsel(fits, trial, remainder);
        let fits_wide: W = fits.as_();
        quotient = quotient.w_shl(1).w_or(one.w_and(fits_wide));
    }
    (quotient, remainder)
}
