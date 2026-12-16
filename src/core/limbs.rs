//! Two's complement limb kernel.
//!
//! Plain functions over limb slices, little-endian: limb 0 is the least significant. A slice of L limbs is ONE two's complement integer of `L << LIMB_LOG` bits. There is no sign word and no magnitude; the sign is the top bit of the top limb, exactly as in `i8`..`i128`. Nothing here allocates and nothing owns its operands, so the same functions serve a fixed `[Limb; L]` and any later heap-backed width.
//!
//! Carries: every sum and product is formed in a double limb (`Twin`), where it is exact, and split into a low limb and a carry. No wrapping, checked, overflowing or saturating op appears anywhere in this file, because no value is ever computed in a type too small to hold it.
//!
//! Subtraction is addition of the complement: `a - b` is `a + !b + 1`, so the carry OUT of a subtraction is 1 when nothing was borrowed and 0 when the true result was negative.
//!
//! Lengths are the caller's contract. Every function states what it needs; a wrong length indexes out of the slice and panics, which is the intended report of a bug in the caller.

use core::cmp::Ordering;

/// One limb: a machine word of the integer.
pub type Limb = u64;
/// Two limbs: holds any `limb * limb + limb + limb` exactly.
type Twin = u128;

/// log2 of the limb width.
pub const LIMB_LOG: usize = 6;
/// Bits in a limb.
pub const LIMB_BITS: usize = 1 << LIMB_LOG;
/// Mask selecting a bit position inside a limb.
pub const LIMB_MASK: usize = LIMB_BITS - 1;

/// Splits a double limb into (low limb, carry limb).
#[inline(always)]
fn split(t: Twin) -> (Limb, Limb) {
    (t as Limb, (t >> LIMB_BITS) as Limb)
}

/// `a += b + carry`, returns the carry out. `b.len() >= a.len()`; only the low `a.len()` limbs of `b` are read.
#[inline]
pub fn add_assign(a: &mut [Limb], b: &[Limb], mut carry: Limb) -> Limb {
    for i in 0..a.len() {
        let (lo, hi) = split(a[i] as Twin + b[i] as Twin + carry as Twin);
        a[i] = lo;
        carry = hi;
    }
    carry
}

/// `a += !b + carry`. With `carry = 1` this is `a -= b`, and the carry out is 1 when no borrow left the top limb. `b.len() >= a.len()`.
#[inline]
pub fn add_not_assign(a: &mut [Limb], b: &[Limb], mut carry: Limb) -> Limb {
    for i in 0..a.len() {
        let (lo, hi) = split(a[i] as Twin + (!b[i]) as Twin + carry as Twin);
        a[i] = lo;
        carry = hi;
    }
    carry
}

/// `a -= b`. Returns the carry out: 1 when `a >= b` read unsigned, 0 when the subtraction borrowed.
#[inline]
pub fn sub_assign(a: &mut [Limb], b: &[Limb]) -> Limb {
    add_not_assign(a, b, 1)
}

/// `a += limb`, returns the carry out.
#[inline]
pub fn add_limb(a: &mut [Limb], mut carry: Limb) -> Limb {
    for x in a.iter_mut() {
        let (lo, hi) = split(*x as Twin + carry as Twin);
        *x = lo;
        carry = hi;
    }
    carry
}

/// `a = !a`.
#[inline]
pub fn not_assign(a: &mut [Limb]) {
    for x in a.iter_mut() {
        *x = !*x;
    }
}

/// `a = -a`, two's complement: `!a + 1`. The most negative value maps to itself, as it does for every primitive integer.
#[inline]
pub fn neg_assign(a: &mut [Limb]) {
    let mut carry = 1;
    for x in a.iter_mut() {
        let (lo, hi) = split((!*x) as Twin + carry as Twin);
        *x = lo;
        carry = hi;
    }
}

/// True when every bit is clear.
#[inline]
pub fn is_zero(a: &[Limb]) -> bool {
    a.iter().all(|&x| x == 0)
}

/// The limb that extends this integer's sign: all ones when the top bit is set, zero otherwise.
#[inline]
pub fn sign_fill(a: &[Limb]) -> Limb {
    ((a[a.len() - 1] as i64) >> LIMB_MASK) as Limb
}

/// True when the top bit is set.
#[inline]
pub fn is_negative(a: &[Limb]) -> bool {
    a[a.len() - 1] >> LIMB_MASK != 0
}

/// Count of clear bits above the highest set bit. All clear gives the full width.
#[inline]
pub fn leading_zeros(a: &[Limb]) -> usize {
    let mut count = 0;
    for &x in a.iter().rev() {
        if x != 0 {
            return count + x.leading_zeros() as usize;
        }
        count += LIMB_BITS;
    }
    count
}

/// Count of set bits above the highest clear bit. All set gives the full width.
#[inline]
pub fn leading_ones(a: &[Limb]) -> usize {
    let mut count = 0;
    for &x in a.iter().rev() {
        if x != Limb::MAX {
            return count + x.leading_ones() as usize;
        }
        count += LIMB_BITS;
    }
    count
}

/// Count of clear bits below the lowest set bit. All clear gives the full width.
#[inline]
pub fn trailing_zeros(a: &[Limb]) -> usize {
    let mut count = 0;
    for &x in a.iter() {
        if x != 0 {
            return count + x.trailing_zeros() as usize;
        }
        count += LIMB_BITS;
    }
    count
}

/// Count of set bits.
#[inline]
pub fn count_ones(a: &[Limb]) -> usize {
    let mut count = 0;
    for &x in a.iter() {
        count += x.count_ones() as usize;
    }
    count
}

/// Lengths up to this take the barrel form of the limb move in the shifts below.
const BARREL_LIMBS: usize = 1 << 3;

/// `a <<= n`, zeros shifted in. Requires `n < a.len() << LIMB_LOG`, asserted in a debug build.
///
/// Two passes: whole limbs move first, then the remaining bits ripple up with a carry.
///
/// The limb move has two forms, chosen by length (a constant wherever the caller's width is one). A short integer moves as a barrel: one stage per bit of the limb count, each stage a move by a fixed distance, so every loop has fixed bounds and the whole shift compiles to straight-line code. A long integer moves once, by the whole distance, which is one pass over memory where the barrel would make one per stage.
#[inline]
pub fn shl_assign(a: &mut [Limb], n: usize) {
    debug_assert!(n < a.len() << LIMB_LOG, "shift count out of range");
    let limbs = n >> LIMB_LOG;
    let bits = n & LIMB_MASK;
    let len = a.len();
    if limbs == 0 {
        // Under one limb: nothing to move.
    } else if len <= BARREL_LIMBS {
        let mut distance = 1;
        while distance < len {
            if limbs & distance != 0 {
                for i in (distance..len).rev() {
                    a[i] = a[i - distance];
                }
                for x in a[..distance].iter_mut() {
                    *x = 0;
                }
            }
            distance <<= 1;
        }
    } else {
        for i in (limbs..len).rev() {
            a[i] = a[i - limbs];
        }
        for x in a[..limbs].iter_mut() {
            *x = 0;
        }
    }
    // A bit count of zero is a whole-limb shift, already done. It is also the one count whose complement is the full limb width, which is not a legal shift; so this branch is the algorithm's own case split, not a guard.
    if bits != 0 {
        let inv = LIMB_BITS - bits;
        let mut carry = 0;
        for x in a.iter_mut() {
            let out = *x >> inv;
            *x = (*x << bits) | carry;
            carry = out;
        }
    }
}

/// `a >>= n`, with `fill` supplying the limbs shifted in from above: 0 for a logical shift, `sign_fill(a)` for an arithmetic one (which floors). Requires `n < a.len() << LIMB_LOG`, asserted in a debug build.
///
/// The mirror of `shl_assign`, in the same two forms.
#[inline]
pub fn shr_assign(a: &mut [Limb], n: usize, fill: Limb) {
    debug_assert!(n < a.len() << LIMB_LOG, "shift count out of range");
    let limbs = n >> LIMB_LOG;
    let bits = n & LIMB_MASK;
    let len = a.len();
    if limbs == 0 {
        // Under one limb: nothing to move.
    } else if len <= BARREL_LIMBS {
        let mut distance = 1;
        while distance < len {
            if limbs & distance != 0 {
                for i in 0..len - distance {
                    a[i] = a[i + distance];
                }
                for x in a[len - distance..].iter_mut() {
                    *x = fill;
                }
            }
            distance <<= 1;
        }
    } else {
        for i in 0..len - limbs {
            a[i] = a[i + limbs];
        }
        for x in a[len - limbs..].iter_mut() {
            *x = fill;
        }
    }
    // As in `shl_assign`: zero bits is the whole-limb case, already done. The limbs the move filled already hold `fill`, and rippling `fill`'s own bits thru them leaves them unchanged, so the pass can run the full length.
    if bits != 0 {
        let inv = LIMB_BITS - bits;
        let mut carry = fill << inv;
        for x in a.iter_mut().rev() {
            let out = *x << inv;
            *x = (*x >> bits) | carry;
            carry = out;
        }
    }
}

/// Orders two equal-length integers read as unsigned.
#[inline]
pub fn cmp_unsigned(a: &[Limb], b: &[Limb]) -> Ordering {
    for i in (0..a.len()).rev() {
        if a[i] != b[i] {
            return a[i].cmp(&b[i]);
        }
    }
    Ordering::Equal
}

/// Orders two equal-length integers read as two's complement. Only the top limb is signed; every limb below it orders unsigned.
#[inline]
pub fn cmp_signed(a: &[Limb], b: &[Limb]) -> Ordering {
    let top = a.len() - 1;
    if a[top] != b[top] {
        return (a[top] as i64).cmp(&(b[top] as i64));
    }
    cmp_unsigned(&a[..top], &b[..top])
}

/// `out = a * b`, the full unsigned product. `out.len() == a.len() + b.len()`, and `out` must not alias the operands.
///
/// Schoolbook: `a.len() * b.len()` limb products. Each inner step is `limb * limb + limb + limb`, whose largest value is exactly `Twin::MAX`, so the double limb holds it.
#[inline]
pub fn mul_full(out: &mut [Limb], a: &[Limb], b: &[Limb]) {
    for x in out.iter_mut() {
        *x = 0;
    }
    for i in 0..a.len() {
        let mut carry = 0;
        for j in 0..b.len() {
            let (lo, hi) = split(a[i] as Twin * b[j] as Twin + out[i + j] as Twin + carry as Twin);
            out[i + j] = lo;
            carry = hi;
        }
        out[i + b.len()] = carry;
    }
}

/// `out = a * b` modulo the width of `out`: the low `out.len()` limbs of the product. All three slices have the same length. The low half of a product is the same bits whether the operands are read signed or unsigned, so this is the two's complement multiply.
#[inline]
pub fn mul_low(out: &mut [Limb], a: &[Limb], b: &[Limb]) {
    let n = out.len();
    for x in out.iter_mut() {
        *x = 0;
    }
    for i in 0..n {
        let mut carry = 0;
        for j in 0..n - i {
            let (lo, hi) = split(a[i] as Twin * b[j] as Twin + out[i + j] as Twin + carry as Twin);
            out[i + j] = lo;
            carry = hi;
        }
    }
}

/// `a /= d` for a single-limb divisor, returns the remainder. Panics when `d` is zero, as the double-limb divide it is built on does.
#[inline]
pub fn div_limb_assign(a: &mut [Limb], d: Limb) -> Limb {
    let d = d as Twin;
    let mut rem: Twin = 0;
    for x in a.iter_mut().rev() {
        let cur = (rem << LIMB_BITS) | *x as Twin;
        *x = (cur / d) as Limb;
        rem = cur % d;
    }
    rem as Limb
}

/// (quotient, remainder) of the double limb `high:low` by `d`, for `high < d`, which is what makes the quotient fit one limb.
///
/// On x86-64 this is the one `div` instruction, which divides a double limb by a limb directly. Written as `Twin / Twin` the compiler cannot know the quotient fits and calls the general 128-by-128 routine, several times the cost, once per quotient limb of every division.
#[inline(always)]
fn div_double(high: Limb, low: Limb, d: Limb) -> (Limb, Limb) {
    debug_assert!(high < d, "double-limb divide whose quotient does not fit a limb");
    #[cfg(target_arch = "x86_64")]
    {
        let (quotient, remainder): (Limb, Limb);
        // SAFETY: `div` reads and writes only the named registers. It faults when the quotient does not fit rax, which is exactly `high >= d`; both callers hold `high < d` (a running remainder below its divisor, and Knuth's window with the `top == v0` case taken out before the call).
        unsafe {
            core::arch::asm!("div {d}", d = in(reg) d, inout("rax") low => quotient, inout("rdx") high => remainder, options(pure, nomem, nostack));
        }
        (quotient, remainder)
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        let num = ((high as Twin) << LIMB_BITS) | low as Twin;
        let quotient = num / d as Twin;
        (quotient as Limb, (num - quotient * d as Twin) as Limb)
    }
}

/// Unsigned division: `q = u / v`, and `u` is left holding `u % v`.
///
/// `q.len() == u.len()`, `u.len()` is at least the count of significant limbs in `v`, and `scratch.len() >= v.len()` (it holds the normalized divisor).
///
/// Panics when `v` is zero. That is what `/` does on every primitive integer, and the callers were written against it: a zero divisor reaching here is a missed class check upstream, not a value to invent a quotient for.
///
/// Knuth's Algorithm D (TAOCP vol. 2, 4.3.1). The divisor is shifted left until its top bit is set, which bounds each estimated quotient limb to at most 2 over the true one; the estimate is corrected against the second divisor limb, then multiplied back and subtracted, with one add-back in the rare case it was still 1 over.
pub fn div_rem(q: &mut [Limb], u: &mut [Limb], v: &[Limb], scratch: &mut [Limb]) {
    let n = v.len() - (leading_zeros(v) >> LIMB_LOG);
    assert!(n != 0, "attempt to divide by zero");
    let len = u.len();

    if n == 1 {
        // One significant divisor limb: plain long division, one double-limb divide per dividend limb.
        let d = v[0];
        let mut rem: Limb = 0;
        for i in (0..len).rev() {
            // rem is a remainder by d, so it is below d.
            (q[i], rem) = div_double(rem, u[i], d);
            u[i] = 0;
        }
        u[0] = rem;
        return;
    }

    // Normalize: shift both left by the divisor's leading zero count. The dividend's bits pushed off its top limb are carried in `top`, the one limb the dividend needs above its own length.
    let shift = v[n - 1].leading_zeros() as usize;
    let inv = LIMB_MASK - shift;
    let vn = &mut scratch[..n];
    vn.copy_from_slice(&v[..n]);
    shl_assign(vn, shift);
    let mut top = (u[len - 1] >> 1) >> inv;
    shl_assign(u, shift);

    let m = len - n;
    for x in q[m + 1..].iter_mut() {
        *x = 0;
    }
    let v0 = vn[n - 1];
    let v1 = vn[n - 2] as Twin;

    let mut j = m;
    loop {
        // The window is `top : u[j .. j + n]`, n + 1 limbs, and by the loop invariant it is less than `vn << LIMB_BITS`, so `top <= v0`.
        //
        // `top == v0` is the one case where top:next / v0 does not fit a limb. Knuth caps the estimate at the largest limb there, which leaves the remainder next + v0. (This branch is required, not defensive: the hardware divide faults on a quotient that does not fit.)
        let next = u[j + n - 1];
        let (mut qhat, mut rhat): (Twin, Twin) = if top == v0 {
            (Limb::MAX as Twin, next as Twin + v0 as Twin)
        } else {
            let (quotient, remainder) = div_double(top, next, v0);
            (quotient as Twin, remainder as Twin)
        };
        // qhat fits a limb, so the product fits the double limb. Once rhat passes one limb the estimate cannot be too large any more, and it is tested before it is shifted because the shift would not fit.
        while rhat >> LIMB_BITS == 0 && qhat * v1 > ((rhat << LIMB_BITS) | u[j + n - 2] as Twin) {
            qhat -= 1;
            rhat += v0 as Twin;
        }

        // window -= qhat * vn, as window + !(qhat * vn) + 1, limb by limb.
        let mut carry: Twin = 0;
        let mut keep: Limb = 1;
        for i in 0..n {
            let p = qhat * vn[i] as Twin + carry;
            carry = p >> LIMB_BITS;
            let (lo, hi) = split(u[j + i] as Twin + (!(p as Limb)) as Twin + keep as Twin);
            u[j + i] = lo;
            keep = hi;
        }
        let (_, hi) = split(top as Twin + (!(carry as Limb)) as Twin + keep as Twin);
        if hi == 0 {
            // The subtraction borrowed: qhat was one too large. Add the divisor back; the carry out of that add cancels the borrow.
            qhat -= 1;
            add_assign(&mut u[j..j + n], vn, 0);
        }
        q[j] = qhat as Limb;

        if j == 0 {
            break;
        }
        // The window is now less than vn, so its top limb is spent. The limb below becomes the next window's top, and its slot is cleared so that only the remainder is left in `u` at the end.
        top = u[j + n - 1];
        u[j + n - 1] = 0;
        j -= 1;
    }

    // Undo the normalization on the remainder.
    shr_assign(&mut u[..n], shift, 0);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// xorshift64*: a fixed, seedable stream so a failing case is the same case on every run.
    struct Stream(u64);
    impl Stream {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 >> 12;
            self.0 ^= self.0 << 25;
            self.0 ^= self.0 >> 27;
            self.0.wrapping_mul(0x2545F4914F6CDD1D)
        }
        /// A limb biased toward the patterns carries and normalization care about: all clear, all set, a lone top or bottom bit.
        fn limb(&mut self) -> u64 {
            match self.next() & 7 {
                0 => 0,
                1 => u64::MAX,
                2 => 1 << 63,
                3 => 1,
                _ => self.next(),
            }
        }
        fn fill(&mut self, a: &mut [u64]) {
            for x in a.iter_mut() {
                *x = self.limb();
            }
        }
    }

    fn unpair(a: &[u64]) -> u128 {
        a[0] as u128 | (a[1] as u128) << 64
    }

    #[test]
    fn two_limbs_match_u128() {
        let mut s = Stream(0x9E3779B97F4A7C15);
        for _ in 0..1 << 14 {
            let (mut a, mut b) = ([0u64; 2], [0u64; 2]);
            s.fill(&mut a);
            s.fill(&mut b);
            let (x, y) = (unpair(&a), unpair(&b));

            let mut t = a;
            let carry = add_assign(&mut t, &b, 0);
            let (sum, over) = x.overflowing_add(y);
            assert_eq!((unpair(&t), carry), (sum, over as u64));

            let mut t = a;
            let carry = sub_assign(&mut t, &b);
            let (diff, under) = x.overflowing_sub(y);
            assert_eq!((unpair(&t), carry), (diff, !under as u64));

            let mut t = a;
            neg_assign(&mut t);
            assert_eq!(unpair(&t), x.wrapping_neg());

            let mut t = [0u64; 2];
            mul_low(&mut t, &a, &b);
            assert_eq!(unpair(&t), x.wrapping_mul(y));

            assert_eq!(leading_zeros(&a), x.leading_zeros() as usize);
            assert_eq!(leading_ones(&a), x.leading_ones() as usize);
            assert_eq!(trailing_zeros(&a), x.trailing_zeros() as usize);
            assert_eq!(count_ones(&a), x.count_ones() as usize);
            assert_eq!(cmp_unsigned(&a, &b), x.cmp(&y));
            assert_eq!(cmp_signed(&a, &b), (x as i128).cmp(&(y as i128)));
            assert_eq!(is_negative(&a), (x as i128) < 0);

            for n in 0..1 << 7 {
                let mut t = a;
                shl_assign(&mut t, n);
                assert_eq!(unpair(&t), x << n, "shl {n}");
                let mut t = a;
                shr_assign(&mut t, n, 0);
                assert_eq!(unpair(&t), x >> n, "shr {n}");
                let mut t = a;
                let fill = sign_fill(&t);
                shr_assign(&mut t, n, fill);
                assert_eq!(unpair(&t), ((x as i128) >> n) as u128, "sar {n}");
            }

            if y != 0 {
                let (mut q, mut r, mut scratch) = ([0u64; 2], a, [0u64; 2]);
                div_rem(&mut q, &mut r, &b, &mut scratch);
                assert_eq!((unpair(&q), unpair(&r)), (x / y, x % y), "{x} / {y}");
            }
        }
    }

    #[test]
    fn full_product_of_one_limb_each() {
        let mut s = Stream(0xD1B54A32D192ED03);
        for _ in 0..1 << 14 {
            let (a, b) = (s.limb(), s.limb());
            let mut out = [0u64; 2];
            mul_full(&mut out, &[a], &[b]);
            assert_eq!(unpair(&out), a as u128 * b as u128);
        }
    }

    /// For widths no primitive covers: `q * v + r == u` and `r < v`, which pins the quotient and remainder uniquely, across divisors of every significant length.
    #[test]
    fn division_reconstructs_the_dividend() {
        let mut s = Stream(0xA0761D6478BD642F);
        for len in [3usize, 4, 5, 8, 16, 33] {
            for _ in 0..1 << 10 {
                let mut u = [0u64; 33];
                let mut v = [0u64; 33];
                let u = &mut u[..len];
                let v = &mut v[..len];
                s.fill(u);
                // Divisors of every significant length from one limb to the full width.
                let significant = 1 + (s.next() as usize) % len;
                s.fill(&mut v[..significant]);
                if is_zero(v) {
                    v[0] = 1;
                }

                let mut q = [0u64; 33];
                let mut r = [0u64; 33];
                let mut scratch = [0u64; 33];
                let q = &mut q[..len];
                let r = &mut r[..len];
                r.copy_from_slice(u);
                div_rem(q, r, v, &mut scratch[..len]);

                assert_eq!(cmp_unsigned(r, v), Ordering::Less, "remainder not below divisor");
                let mut product = [0u64; 66];
                let product = &mut product[..len << 1];
                mul_full(product, q, v);
                assert!(is_zero(&product[len..]), "q * v left the width");
                let carry = add_assign(&mut product[..len], r, 0);
                assert_eq!(carry, 0, "q * v + r left the width");
                assert_eq!(&product[..len], &u[..], "q * v + r != u");
            }
        }
    }

    /// The add-back branch of Algorithm D fires for about two divisors in 2^64 at random, so it is driven here by the standard vector for it (Hacker's Delight, divmnu, widened to this limb): the first quotient estimate comes out one over and survives the second-limb correction.
    #[test]
    fn division_add_back_case() {
        let u = [0u64, 0, 1 << 63, (1 << 63) - 1];
        let v = [1u64, 0, 1 << 63, 0];
        let mut q = [0u64; 4];
        let mut r = u;
        let mut scratch = [0u64; 4];
        div_rem(&mut q, &mut r, &v, &mut scratch);
        assert_eq!(cmp_unsigned(&r, &v), Ordering::Less);
        let mut product = [0u64; 8];
        mul_full(&mut product, &q, &v);
        add_assign(&mut product[..4], &r, 0);
        assert_eq!(&product[..4], &u[..]);
    }

    /// The window whose top limb equals the divisor's: the quotient digit estimate does not fit a limb, and the hardware divide must not be asked for it.
    #[test]
    fn division_window_top_equals_divisor_top() {
        let u = [0u64, 3, 1 << 63];
        let v = [5u64, 1 << 63, 0];
        let mut q = [0u64; 3];
        let mut r = u;
        let mut scratch = [0u64; 3];
        div_rem(&mut q, &mut r, &v, &mut scratch);
        assert_eq!(cmp_unsigned(&r, &v), Ordering::Less);
        let mut product = [0u64; 6];
        mul_full(&mut product, &q, &v);
        add_assign(&mut product[..3], &r, 0);
        assert_eq!(&product[..3], &u[..]);
        assert_eq!(q, [u64::MAX, 0, 0]);
    }

    #[test]
    fn low_product_is_the_low_half_of_the_full_product() {
        let mut s = Stream(0xE7037ED1A0B428DB);
        for len in [1usize, 2, 3, 4, 8, 16] {
            for _ in 0..1 << 10 {
                let (mut a, mut b) = ([0u64; 16], [0u64; 16]);
                let (a, b) = (&mut a[..len], &mut b[..len]);
                s.fill(a);
                s.fill(b);
                let mut full = [0u64; 32];
                let full = &mut full[..len << 1];
                mul_full(full, a, b);
                let mut low = [0u64; 16];
                let low = &mut low[..len];
                mul_low(low, a, b);
                assert_eq!(&low[..], &full[..len]);
            }
        }
    }

    #[test]
    #[should_panic(expected = "divide by zero")]
    fn zero_divisor_panics() {
        let mut q = [0u64; 2];
        let mut u = [5u64, 0];
        div_rem(&mut q, &mut u, &[0, 0], &mut [0u64; 2]);
    }
}
