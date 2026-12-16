//! Fixed-width limb integers: the fraction types of the rungs above `i128`, and the double-width workspace of every rung from `i128` up.
//!
//! `Int<L>` is one two's complement integer of `L << LIMB_LOG` bits, held as `[Limb; L]` with limb 0 least significant. It is `Copy`, owns no heap, and has the same bit layout rule as `i8`..`i128`: the sign is the top bit, negation is `!x + 1`, an arithmetic right shift floors. Nothing about a Spirix class pattern changes with the width, because every pattern is read from the top bits down.
//!
//! All the arithmetic is the slice kernel in [`limbs`](crate::core::limbs); this file only gives it a type.
//!
//! Overflow follows the primitives: `+`, `-` and unary `-` assert in a debug build and wrap in a release build, and the `wrapping_*` methods wrap in both. `*` wraps in both, because checking it needs the double-width product and a generic `Int<L>` cannot name its own double.

use crate::core::integer::{Cast, Deflate, FullInt, Inflate, Integer, WideOps};
use crate::core::limbs::{self, Limb, LIMB_BITS, LIMB_LOG, LIMB_MASK};
use core::cmp::Ordering;
use core::fmt;
use core::ops::{Add, BitAnd, BitOr, BitXor, Div, Mul, Neg, Not, Rem, Shl, Shr, Sub};

/// A signed two's complement integer of `L` limbs.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct Int<const L: usize>(pub [Limb; L]);

/// The same `L` limbs read unsigned. It exists to be `Int<L>`'s unsigned view (cycle positions of a stored exponent, unsigned comparison), so it carries conversion, ordering and shifts and no arithmetic.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct UInt<const L: usize>(pub [Limb; L]);

/// The fraction types of the limb rungs, named by VSF marker: marker N is a fraction of `1 << N` bits.
pub type F8 = Int<LIMBS_8>;
pub type F9 = Int<LIMBS_9>;
pub type FA = Int<LIMBS_A>;
pub type FB = Int<LIMBS_B>;
pub type FC = Int<LIMBS_C>;

// Limb counts of the rungs: `1 << (marker - LIMB_LOG)`, with the subtraction done by hand. Written as `marker - LIMB_LOG` here, the compiler has to resolve that `-`, which makes it look thru every `Sub` impl on `usize`, the Scalar and Circle ones included; those ask for the constants of every type, and the constants of the limb rungs are waiting on this very width. It reports the cycle. A shift by a literal has no such impl to visit.
const LIMBS_8: usize = 1 << 2;
const LIMBS_9: usize = 1 << 3;
const LIMBS_A: usize = 1 << 4;
const LIMBS_B: usize = 1 << 5;
const LIMBS_C: usize = 1 << 6;

/// Constructors usable in a `const`: the per-type constants are built from these, since a trait method cannot run at compile time.
impl<const L: usize> Int<L> {
    /// All bits clear.
    pub const ZERO: Self = Int([0; L]);
    /// All bits set: -1.
    pub const ONES: Self = Int([Limb::MAX; L]);
    /// The most negative value: the top bit alone.
    pub const MIN: Self = Self::top(1 << LIMB_MASK);
    /// The most positive value: every bit but the top.
    pub const MAX: Self = Self::MIN.not_const();

    /// `limb` as the top limb, zeros below: a left-aligned bit pattern.
    pub const fn top(limb: Limb) -> Self {
        let mut a = [0; L];
        a[L - 1] = limb;
        Int(a)
    }
    /// `limb` as the bottom limb, zeros above: a small non-negative value.
    pub const fn low(limb: Limb) -> Self {
        let mut a = [0; L];
        a[0] = limb;
        Int(a)
    }
    /// The top `L` limbs of a wider little-endian table: its value floored to this width. A table narrower than `L` fails the build.
    pub const fn from_table<const N: usize>(table: &[Limb; N]) -> Self {
        let mut a = [0; L];
        let mut i = 0;
        while i < L {
            a[i] = table[N - L + i];
            i += 1;
        }
        Int(a)
    }
    /// The top `L` limbs of the NEGATION of a wider table: the negated value, floored to this width.
    pub const fn from_table_negated<const N: usize>(table: &[Limb; N]) -> Self {
        let mut negated = [0; N];
        let mut carry: u128 = 1;
        let mut i = 0;
        while i < N {
            let sum = (!table[i]) as u128 + carry;
            negated[i] = sum as Limb;
            carry = sum >> LIMB_BITS;
            i += 1;
        }
        Self::from_table(&negated)
    }
    pub const fn not_const(self) -> Self {
        let mut a = self.0;
        let mut i = 0;
        while i < L {
            a[i] = !a[i];
            i += 1;
        }
        Int(a)
    }
    /// Two's complement negation, wrapping at the most negative value.
    pub const fn neg_const(self) -> Self {
        let mut a = self.0;
        let mut carry: u128 = 1;
        let mut i = 0;
        while i < L {
            let sum = (!a[i]) as u128 + carry;
            a[i] = sum as Limb;
            carry = sum >> LIMB_BITS;
            i += 1;
        }
        Int(a)
    }
    /// `self + limb`, wrapping at the width.
    pub const fn add_limb_const(self, limb: Limb) -> Self {
        let mut a = self.0;
        let mut carry = limb as u128;
        let mut i = 0;
        while i < L {
            let sum = a[i] as u128 + carry;
            a[i] = sum as Limb;
            carry = sum >> LIMB_BITS;
            i += 1;
        }
        Int(a)
    }
    /// Logical shift right by one bit: a zero enters at the top.
    pub const fn shr_one_const(self) -> Self {
        let mut a = self.0;
        let mut i = 0;
        while i < L - 1 {
            a[i] = (a[i] >> 1) | (a[i + 1] << LIMB_MASK);
            i += 1;
        }
        a[L - 1] >>= 1;
        Int(a)
    }
}

impl<const L: usize> Ord for Int<L> {
    #[inline]
    fn cmp(&self, other: &Self) -> Ordering {
        if L == QUAD {
            let ((al, ah), (bl, bh)) = (halves(&self.0), halves(&other.0));
            return (ah as i128, al).cmp(&(bh as i128, bl));
        }
        limbs::cmp_signed(&self.0, &other.0)
    }
}
impl<const L: usize> PartialOrd for Int<L> {
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl<const L: usize> Ord for UInt<L> {
    #[inline]
    fn cmp(&self, other: &Self) -> Ordering {
        limbs::cmp_unsigned(&self.0, &other.0)
    }
}
impl<const L: usize> PartialOrd for UInt<L> {
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<const L: usize> FullInt for Int<L> {
    const BITS: usize = L << LIMB_LOG;
    const SIGNED: bool = true;
    type Unsigned = UInt<L>;

    #[inline(always)]
    fn limb(self, i: usize) -> Limb {
        // WHY the comparison: `limb` is total over `i` by the trait's contract. A caller converting to a wider type asks for limbs this value does not store, and the answer is defined: its sign extension. This is the definition of widening, not a guard on an index that should have been in range.
        if i < L {
            self.0[i]
        } else {
            limbs::sign_fill(&self.0)
        }
    }
    #[inline(always)]
    fn from_limbs<G: Fn(usize) -> Limb>(g: G) -> Self {
        Int(core::array::from_fn(g))
    }
    #[inline(always)]
    fn zero() -> Self {
        Int([0; L])
    }
    #[inline(always)]
    fn one() -> Self {
        let mut a = [0; L];
        a[0] = 1;
        Int(a)
    }
    #[inline(always)]
    fn min_value() -> Self {
        let mut a = [0; L];
        a[L - 1] = 1 << LIMB_MASK;
        Int(a)
    }
    #[inline(always)]
    fn max_value() -> Self {
        let mut a = [Limb::MAX; L];
        a[L - 1] = Limb::MAX >> 1;
        Int(a)
    }
    #[inline(always)]
    fn is_neg(self) -> bool {
        limbs::is_negative(&self.0)
    }
}

impl<const L: usize> FullInt for UInt<L> {
    const BITS: usize = L << LIMB_LOG;
    const SIGNED: bool = false;
    type Unsigned = UInt<L>;

    #[inline(always)]
    fn limb(self, i: usize) -> Limb {
        // WHY the comparison: as for `Int`, widening reads past the stored limbs by contract; an unsigned value extends with zeros.
        if i < L {
            self.0[i]
        } else {
            0
        }
    }
    #[inline(always)]
    fn from_limbs<G: Fn(usize) -> Limb>(g: G) -> Self {
        UInt(core::array::from_fn(g))
    }
    #[inline(always)]
    fn zero() -> Self {
        UInt([0; L])
    }
    #[inline(always)]
    fn one() -> Self {
        let mut a = [0; L];
        a[0] = 1;
        UInt(a)
    }
    #[inline(always)]
    fn min_value() -> Self {
        UInt([0; L])
    }
    #[inline(always)]
    fn max_value() -> Self {
        UInt([Limb::MAX; L])
    }
    #[inline(always)]
    fn is_neg(self) -> bool {
        false
    }
}


// ───────────────────────────── Four limbs as two u128 ─────────────────────────────
//
// `Int<4>` is the workspace of the `i128` rung, so every F7 operation runs thru it several times. At that one width the slice kernel's loops and limb-distance stages cost more than the work: 256 bits are two `u128` halves, which the machine shifts, adds and compares directly. Each operation below is the kernel's, bit for bit (tests: `four_limbs_match_the_kernel`), and each caller picks it with `L == QUAD`, which is a constant per type, so the other branch is not compiled in.

/// Limbs of the 256-bit integer.
const QUAD: usize = 1 << 2;
/// Bits of one half.
const HALF_BITS: usize = LIMB_BITS << 1;

/// The (low, high) halves. Only reached where `L == QUAD`.
#[inline(always)]
fn halves<const L: usize>(a: &[Limb; L]) -> (u128, u128) {
    (a[0] as u128 | (a[1] as u128) << LIMB_BITS, a[2] as u128 | (a[3] as u128) << LIMB_BITS)
}

#[inline(always)]
fn from_halves<const L: usize>((low, high): (u128, u128)) -> [Limb; L] {
    let mut out = [0; L];
    out[0] = low as Limb;
    out[1] = (low >> LIMB_BITS) as Limb;
    out[2] = high as Limb;
    out[3] = (high >> LIMB_BITS) as Limb;
    out
}

/// Left shift by `n` in `0..256`.
#[inline(always)]
fn quad_shl((low, high): (u128, u128), n: usize) -> (u128, u128) {
    debug_assert!(n < HALF_BITS << 1, "attempt to shift left with overflow");
    if n >= HALF_BITS {
        (0, low << (n - HALF_BITS))
    } else if n == 0 {
        (low, high)
    } else {
        (low << n, high << n | low >> (HALF_BITS - n))
    }
}

/// Right shift by `n` in `0..256`, arithmetic (the sign fills) or logical (zeros fill).
#[inline(always)]
fn quad_shr((low, high): (u128, u128), n: usize, arithmetic: bool) -> (u128, u128) {
    debug_assert!(n < HALF_BITS << 1, "attempt to shift right with overflow");
    // The high half shifted by a count below its width, with this shift's fill.
    let top = |k: usize| if arithmetic { ((high as i128) >> k) as u128 } else { high >> k };
    if n >= HALF_BITS {
        (top(n - HALF_BITS), if arithmetic { top(HALF_BITS - 1) } else { 0 })
    } else if n == 0 {
        (low, high)
    } else {
        (low >> n | high << (HALF_BITS - n), top(n))
    }
}

/// Sum modulo 2^256. `overflowing_add` is the carry out of the low half and `wrapping_add` the modulus of the high one: the wrap is the definition of the result (this is `add_wrapping`), not a guard against anything.
#[inline(always)]
fn quad_add((al, ah): (u128, u128), (bl, bh): (u128, u128)) -> (u128, u128) {
    let (low, carry) = al.overflowing_add(bl);
    (low, ah.wrapping_add(bh).wrapping_add(carry as u128))
}

/// Difference modulo 2^256: the borrow out of the low half comes off the high one. Wrapping for the same reason as `quad_add`.
#[inline(always)]
fn quad_sub((al, ah): (u128, u128), (bl, bh): (u128, u128)) -> (u128, u128) {
    let (low, borrow) = al.overflowing_sub(bl);
    (low, ah.wrapping_sub(bh).wrapping_sub(borrow as u128))
}

/// Count of leading bits equal to `bit`, 0..=256.
#[inline(always)]
fn quad_leading((low, high): (u128, u128), ones: bool) -> u32 {
    let (low, high) = if ones { (!low, !high) } else { (low, high) };
    if high != 0 {
        high.leading_zeros()
    } else {
        HALF_BITS as u32 + low.leading_zeros()
    }
}
// Shifts by a count. The count must be below the width. Past four limbs the kernel reads a limb that does not exist otherwise and panics, in every profile. At four limbs the two-`u128` path asserts it in a debug build and, like a primitive, shifts by a masked count in a release build.
impl<const L: usize> Shl<usize> for Int<L> {
    type Output = Self;
    #[inline]
    fn shl(mut self, n: usize) -> Self {
        if L == QUAD {
            return Int(from_halves(quad_shl(halves(&self.0), n)));
        }
        limbs::shl_assign(&mut self.0, n);
        self
    }
}
impl<const L: usize> Shr<usize> for Int<L> {
    type Output = Self;
    /// Arithmetic: the sign fills from the top, so the result is the floor.
    #[inline]
    fn shr(mut self, n: usize) -> Self {
        if L == QUAD {
            return Int(from_halves(quad_shr(halves(&self.0), n, true)));
        }
        let fill = limbs::sign_fill(&self.0);
        limbs::shr_assign(&mut self.0, n, fill);
        self
    }
}
impl<const L: usize> Shl<usize> for UInt<L> {
    type Output = Self;
    #[inline]
    fn shl(mut self, n: usize) -> Self {
        limbs::shl_assign(&mut self.0, n);
        self
    }
}
impl<const L: usize> Shr<usize> for UInt<L> {
    type Output = Self;
    /// Logical: zeros fill from the top.
    #[inline]
    fn shr(mut self, n: usize) -> Self {
        limbs::shr_assign(&mut self.0, n, 0);
        self
    }
}

// A negative count becomes an enormous unsigned one and takes the same panic as any count past the width.
impl<const L: usize> Shl<isize> for Int<L> {
    type Output = Self;
    #[inline]
    fn shl(self, n: isize) -> Self {
        self << n as usize
    }
}
impl<const L: usize> Shr<isize> for Int<L> {
    type Output = Self;
    #[inline]
    fn shr(self, n: isize) -> Self {
        self >> n as usize
    }
}

impl<const L: usize> Int<L> {
    /// This value as a shift count. A count that does not survive the trip thru `usize` (negative, or past 2^64) is a caller bug: asserted in a debug build, and in a release build its low limb goes on to the kernel, which panics on any count past the width.
    #[inline]
    fn shift_count(self) -> usize {
        let n: usize = self.as_();
        debug_assert!(Cast::<Self>::as_(n) == self, "shift count out of range");
        n
    }

    /// Truncating signed division: quotient toward zero, remainder with the dividend's sign, as `/` and `%` on the primitives. Both wrap for `MIN / -1`, as `wrapping_div` and `wrapping_rem` do.
    #[inline]
    fn div_rem(self, rhs: Self) -> (Self, Self) {
        let (mut u, mut v) = (self.0, rhs.0);
        let (u_negative, v_negative) = (self.is_neg(), rhs.is_neg());
        if u_negative {
            limbs::neg_assign(&mut u);
        }
        if v_negative {
            limbs::neg_assign(&mut v);
        }
        let mut q = [0; L];
        let mut scratch = [0; L];
        limbs::div_rem(&mut q, &mut u, &v, &mut scratch);
        if u_negative != v_negative {
            limbs::neg_assign(&mut q);
        }
        if u_negative {
            limbs::neg_assign(&mut u);
        }
        (Int(q), Int(u))
    }

    /// Unsigned division of the raw bits: (quotient, remainder).
    #[inline]
    fn div_rem_unsigned(self, rhs: Self) -> (Self, Self) {
        let mut u = self.0;
        let mut q = [0; L];
        let mut scratch = [0; L];
        limbs::div_rem(&mut q, &mut u, &rhs.0, &mut scratch);
        (Int(q), Int(u))
    }
}

impl<const L: usize> Shl<Int<L>> for Int<L> {
    type Output = Self;
    #[inline]
    fn shl(self, n: Int<L>) -> Self {
        self << n.shift_count()
    }
}
impl<const L: usize> Shr<Int<L>> for Int<L> {
    type Output = Self;
    #[inline]
    fn shr(self, n: Int<L>) -> Self {
        self >> n.shift_count()
    }
}

impl<const L: usize> Add for Int<L> {
    type Output = Self;
    #[inline]
    fn add(self, rhs: Self) -> Self {
        let out = self.add_wrapping(rhs);
        debug_assert!(
            self.is_neg() != rhs.is_neg() || out.is_neg() == self.is_neg(),
            "attempt to add with overflow"
        );
        out
    }
}
impl<const L: usize> Sub for Int<L> {
    type Output = Self;
    #[inline]
    fn sub(self, rhs: Self) -> Self {
        let out = self.sub_wrapping(rhs);
        debug_assert!(
            self.is_neg() == rhs.is_neg() || out.is_neg() == self.is_neg(),
            "attempt to subtract with overflow"
        );
        out
    }
}
impl<const L: usize> Neg for Int<L> {
    type Output = Self;
    #[inline]
    fn neg(self) -> Self {
        debug_assert!(self != Self::min_value(), "attempt to negate with overflow");
        self.neg_wrapping()
    }
}
impl<const L: usize> Mul for Int<L> {
    type Output = Self;
    #[inline]
    fn mul(self, rhs: Self) -> Self {
        self.mul_wrapping(rhs)
    }
}
impl<const L: usize> Div for Int<L> {
    type Output = Self;
    #[inline]
    fn div(self, rhs: Self) -> Self {
        self.div_rem(rhs).0
    }
}
impl<const L: usize> Rem for Int<L> {
    type Output = Self;
    #[inline]
    fn rem(self, rhs: Self) -> Self {
        self.div_rem(rhs).1
    }
}
impl<const L: usize> Not for Int<L> {
    type Output = Self;
    #[inline]
    fn not(mut self) -> Self {
        limbs::not_assign(&mut self.0);
        self
    }
}

macro_rules! impl_limbwise {
    ($($trait:ident, $method:ident, $op:tt);*) => {$(
        impl<const L: usize> $trait for Int<L> {
            type Output = Self;
            #[inline]
            fn $method(mut self, rhs: Self) -> Self {
                for i in 0..L {
                    self.0[i] = self.0[i] $op rhs.0[i];
                }
                self
            }
        }
    )*};
}
impl_limbwise!(BitAnd, bitand, &; BitOr, bitor, |; BitXor, bitxor, ^);

impl<const L: usize> Integer for Int<L>
where
    Int<L>: Inflate,
{
    #[inline]
    fn is_zero(&self) -> bool {
        limbs::is_zero(&self.0)
    }
    #[inline]
    fn is_negative(&self) -> bool {
        limbs::is_negative(&self.0)
    }
    #[inline]
    fn is_positive(&self) -> bool {
        !limbs::is_negative(&self.0) && !limbs::is_zero(&self.0)
    }
    #[inline]
    fn abs(&self) -> Self {
        if limbs::is_negative(&self.0) {
            -*self
        } else {
            *self
        }
    }
    #[inline]
    fn leading_zeros(self) -> u32 {
        if L == QUAD {
            return quad_leading(halves(&self.0), false);
        }
        limbs::leading_zeros(&self.0) as u32
    }
    #[inline]
    fn leading_ones(self) -> u32 {
        if L == QUAD {
            return quad_leading(halves(&self.0), true);
        }
        limbs::leading_ones(&self.0) as u32
    }
    #[inline]
    fn trailing_zeros(self) -> u32 {
        limbs::trailing_zeros(&self.0) as u32
    }
    #[inline]
    fn count_ones(self) -> u32 {
        limbs::count_ones(&self.0) as u32
    }
    /// Rotation is defined modulo the width, so the count is reduced by it; a rotation by a whole number of widths is the identity.
    #[inline]
    fn rotate_left(self, n: u32) -> Self {
        let n = n as usize % Self::BITS;
        if n == 0 {
            return self;
        }
        let low: Self = (self.into_unsigned() >> (Self::BITS - n)).as_();
        (self << n) | low
    }
    #[inline]
    fn rotate_right(self, n: u32) -> Self {
        let n = n as usize % Self::BITS;
        if n == 0 {
            return self;
        }
        let low: Self = (self.into_unsigned() >> n).as_();
        (self << (Self::BITS - n)) | low
    }
    #[inline]
    fn wrapping_add(&self, v: &Self) -> Self {
        self.add_wrapping(*v)
    }
    #[inline]
    fn wrapping_sub(&self, v: &Self) -> Self {
        self.sub_wrapping(*v)
    }
    #[inline]
    fn wrapping_mul(&self, v: &Self) -> Self {
        self.mul_wrapping(*v)
    }
    #[inline]
    fn wrapping_neg(&self) -> Self {
        self.neg_wrapping()
    }
}

// Wrapping arithmetic for every L. The operators and `WideOps` need it on widths that are only ever a workspace and so never implement `Integer`; `Integer` forwards here.
impl<const L: usize> Int<L> {
    /// The low `L` limbs of the product: two's complement multiply modulo the width.
    #[inline]
    pub fn mul_wrapping(self, v: Self) -> Self {
        let mut out = [0; L];
        limbs::mul_low(&mut out, &self.0, &v.0);
        Int(out)
    }
    #[inline]
    pub fn add_wrapping(mut self, v: Self) -> Self {
        if L == QUAD {
            return Int(from_halves(quad_add(halves(&self.0), halves(&v.0))));
        }
        limbs::add_assign(&mut self.0, &v.0, 0);
        self
    }
    #[inline]
    pub fn sub_wrapping(mut self, v: Self) -> Self {
        if L == QUAD {
            return Int(from_halves(quad_sub(halves(&self.0), halves(&v.0))));
        }
        limbs::sub_assign(&mut self.0, &v.0);
        self
    }
    #[inline]
    pub fn neg_wrapping(mut self) -> Self {
        if L == QUAD {
            return Int(from_halves(quad_sub((0, 0), halves(&self.0))));
        }
        limbs::neg_assign(&mut self.0);
        self
    }
}

/// 10^19, the largest power of ten that fits a limb, and its digit count.
const DECIMAL_CHUNK: Limb = 10_000_000_000_000_000_000;
const DECIMAL_CHUNK_DIGITS: usize = 19;

/// Writes an unsigned magnitude in decimal, as the primitives' `Display` does. The formatter's width and fill are not applied: padding needs the whole text first, and this writes as it divides, with no allocation.
///
/// The magnitude is cut into base-10^19 chunks, least significant first. A value of `L` limbs has at most `L * 64 * log10(2) / 19` chunks, which is under `1.02 * L + 1` and so always fits the `2 * L` slots of the two arrays.
fn write_decimal<const L: usize>(
    mut magnitude: [Limb; L],
    negative: bool,
    f: &mut fmt::Formatter<'_>,
) -> fmt::Result {
    let mut chunks = [[0 as Limb; L]; 2];
    let mut count = 0;
    loop {
        let chunk = limbs::div_limb_assign(&mut magnitude, DECIMAL_CHUNK);
        chunks[count / L][count % L] = chunk;
        count += 1;
        if limbs::is_zero(&magnitude) {
            break;
        }
    }
    if negative {
        f.write_str("-")?;
    }
    count -= 1;
    write!(f, "{}", chunks[count / L][count % L])?;
    while count != 0 {
        count -= 1;
        write!(f, "{:0width$}", chunks[count / L][count % L], width = DECIMAL_CHUNK_DIGITS)?;
    }
    Ok(())
}

impl<const L: usize> fmt::Display for Int<L> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // The magnitude of the most negative value is itself read unsigned, so the wrapping negate is exact for every input.
        let negative = self.is_neg();
        let mut magnitude = self.0;
        if negative {
            limbs::neg_assign(&mut magnitude);
        }
        write_decimal(magnitude, negative, f)
    }
}
impl<const L: usize> fmt::Debug for Int<L> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}
impl<const L: usize> fmt::Display for UInt<L> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_decimal(self.0, false, f)
    }
}
impl<const L: usize> fmt::Debug for UInt<L> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

// ───────────────────────────── Wide workspace ─────────────────────────────

/// Every `Int` can be the double-width workspace of the rung below it. The shifts are total, as for the primitive wides: a negative count shifts the other way, and a count of the width or more gives the mathematical limit (zero, or the sign fill for an arithmetic right shift). Escaped-path normalization legitimately produces both.
impl<const L: usize> WideOps for Int<L> {
    #[inline]
    fn w_is_zero(&self) -> bool {
        limbs::is_zero(&self.0)
    }
    #[inline]
    fn w_is_negative(&self) -> bool {
        limbs::is_negative(&self.0)
    }
    #[inline]
    fn leading_same(&self) -> isize {
        if L == QUAD {
            let halves = halves(&self.0);
            return quad_leading(halves, (halves.1 as i128) < 0) as isize;
        }
        if limbs::is_negative(&self.0) {
            limbs::leading_ones(&self.0) as isize
        } else {
            limbs::leading_zeros(&self.0) as isize
        }
    }
    #[inline]
    fn w_leading_zeros(&self) -> isize {
        if L == QUAD {
            return quad_leading(halves(&self.0), false) as isize;
        }
        limbs::leading_zeros(&self.0) as isize
    }
    #[inline]
    fn w_leading_ones(&self) -> isize {
        if L == QUAD {
            return quad_leading(halves(&self.0), true) as isize;
        }
        limbs::leading_ones(&self.0) as isize
    }
    #[inline]
    fn w_shl(self, n: isize) -> Self {
        if n < 0 {
            return self.w_shr(n.wrapping_neg());
        }
        if n as usize >= Self::BITS {
            return Self::zero();
        }
        self << n as usize
    }
    #[inline]
    fn w_shr(self, n: isize) -> Self {
        if n < 0 {
            return self.w_shl(n.wrapping_neg());
        }
        if n as usize >= Self::BITS {
            return Int([limbs::sign_fill(&self.0); L]);
        }
        self >> n as usize
    }
    #[inline]
    fn w_shr_logical(mut self, n: isize) -> Self {
        if n < 0 {
            return self.w_shl(n.wrapping_neg());
        }
        if n as usize >= Self::BITS {
            return Self::zero();
        }
        if L == QUAD {
            return Int(from_halves(quad_shr(halves(&self.0), n as usize, false)));
        }
        limbs::shr_assign(&mut self.0, n as usize, 0);
        self
    }
    #[inline]
    fn w_shl_assign(&mut self, n: isize) {
        *self = self.w_shl(n);
    }
    #[inline]
    fn w_add(self, other: Self) -> Self {
        self.add_wrapping(other)
    }
    #[inline]
    fn w_sub(self, other: Self) -> Self {
        self.sub_wrapping(other)
    }
    #[inline]
    fn w_mul(self, other: Self) -> Self {
        self.mul_wrapping(other)
    }
    #[inline]
    fn w_div(self, other: Self) -> Self {
        self.div_rem(other).0
    }
    #[inline]
    fn w_div_unsigned(self, other: Self) -> Self {
        self.div_rem_unsigned(other).0
    }
    #[inline]
    fn w_rem_unsigned(self, other: Self) -> Self {
        self.div_rem_unsigned(other).1
    }
    #[inline]
    fn w_neg(self) -> Self {
        self.neg_wrapping()
    }
    #[inline]
    fn w_and(self, other: Self) -> Self {
        self & other
    }
    #[inline]
    fn w_or(self, other: Self) -> Self {
        self | other
    }
    #[inline]
    fn w_xor(self, other: Self) -> Self {
        self ^ other
    }
    #[inline]
    fn w_not(self) -> Self {
        !self
    }
}

/// Narrowing a wide result back to its stored width keeps the low bits, whatever the two widths are.
impl<const L: usize, const W: usize> Deflate<Int<L>> for Int<W> {
    #[inline]
    fn deflate(self) -> Int<L> {
        self.as_()
    }
}
impl<const W: usize> Deflate<i128> for Int<W> {
    #[inline]
    fn deflate(self) -> i128 {
        self.as_()
    }
}

/// `i128` is the last primitive rung: its workspace is the first limb integer.
impl Inflate for i128 {
    type Wide = Int<{ 1 << 2 }>;

    #[inline]
    fn sign_extend(self) -> Self::Wide {
        self.as_()
    }
    #[inline]
    fn left_hand_load(self) -> Self::Wide {
        let wide: Self::Wide = self.as_();
        wide << <i128 as FullInt>::BITS
    }
    #[inline]
    fn inflate(self, is_normal: bool) -> Self::Wide {
        let mut wide: Self::Wide = self.as_();
        // Normal class: flip everything above the stored width, which restores the implicit sign bits. Escaped class: the mask is zero and the sign extension stands.
        let mask = -(is_normal as i64) as Limb;
        for x in wide.0[<i128 as FullInt>::BITS >> LIMB_LOG..].iter_mut() {
            *x ^= mask;
        }
        wide
    }
    #[inline]
    fn cycle_widen(self) -> Self::Wide {
        // Zero-extend: the stored bits read as an unsigned cycle position.
        (self as u128).as_()
    }
}

/// A rung above `i128`, named by its VSF marker: marker N is a fraction of `1 << N` bits, whose workspace is the rung above it.
macro_rules! impl_rung {
    ($($marker:literal),*) => {$(
        impl Inflate for Int<{ 1 << ($marker - LIMB_LOG) }> {
            type Wide = Int<{ 1 << ($marker - LIMB_LOG + 1) }>;

            #[inline]
            fn sign_extend(self) -> Self::Wide {
                self.as_()
            }
            #[inline]
            fn left_hand_load(self) -> Self::Wide {
                let wide: Self::Wide = self.as_();
                wide << <Self as FullInt>::BITS
            }
            #[inline]
            fn inflate(self, is_normal: bool) -> Self::Wide {
                let mut wide: Self::Wide = self.as_();
                // Normal class: flip everything above the stored width, which restores the implicit sign bits. Escaped class: the mask is zero and the sign extension stands.
                let mask = -(is_normal as i64) as Limb;
                for x in wide.0[1 << ($marker - LIMB_LOG)..].iter_mut() {
                    *x ^= mask;
                }
                wide
            }
            #[inline]
            fn cycle_widen(self) -> Self::Wide {
                // Zero-extend: the stored bits read as an unsigned cycle position.
                self.into_unsigned().as_()
            }
        }
    )*};
}
impl_rung!(0x8, 0x9, 0xA, 0xB, 0xC);

#[cfg(test)]
mod tests {
    use super::*;
    extern crate std;
    use std::string::ToString;

    /// xorshift64*, biased toward the limbs carries care about. Fixed seed: a failure is the same failure on every run.
    struct Stream(u64);
    impl Stream {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 >> 12;
            self.0 ^= self.0 << 25;
            self.0 ^= self.0 >> 27;
            self.0.wrapping_mul(0x2545F4914F6CDD1D)
        }
        fn limb(&mut self) -> u64 {
            match self.next() & 7 {
                0 => 0,
                1 => u64::MAX,
                2 => 1 << 63,
                3 => 1,
                _ => self.next(),
            }
        }
        fn int<const L: usize>(&mut self) -> Int<L> {
            Int(core::array::from_fn(|_| self.limb()))
        }
    }

    /// `Int<4>` takes the two-`u128` path. Every operation on it is held to the slice kernel, which the other widths run and `two_limbs_are_i128` pins to the primitive.
    #[test]
    fn four_limbs_match_the_kernel() {
        let mut s = Stream(0x8EBC6AF09C88C6E3);
        for _ in 0..1 << 12 {
            let (a, b): (Int<4>, Int<4>) = (s.int(), s.int());
            let kernel = |f: &dyn Fn(&mut [Limb; 4])| {
                let mut x = a.0;
                f(&mut x);
                Int(x)
            };
            assert_eq!(a.add_wrapping(b), kernel(&|x| {
                limbs::add_assign(x, &b.0, 0);
            }));
            assert_eq!(a.sub_wrapping(b), kernel(&|x| {
                limbs::sub_assign(x, &b.0);
            }));
            assert_eq!(a.neg_wrapping(), kernel(&|x| limbs::neg_assign(x)));
            assert_eq!(a.cmp(&b), limbs::cmp_signed(&a.0, &b.0));
            assert_eq!(a.cmp(&a), Ordering::Equal);
            assert_eq!(a.leading_same(), if limbs::is_negative(&a.0) { limbs::leading_ones(&a.0) } else { limbs::leading_zeros(&a.0) } as isize);
            assert_eq!(a.w_leading_zeros(), limbs::leading_zeros(&a.0) as isize);
            assert_eq!(a.w_leading_ones(), limbs::leading_ones(&a.0) as isize);
            // Every count, so both halves, the boundary between them, and zero are all taken.
            for n in 0..1usize << 8 {
                assert_eq!(a << n, kernel(&|x| limbs::shl_assign(x, n)), "shl {n}");
                let fill = limbs::sign_fill(&a.0);
                assert_eq!(a >> n, kernel(&|x| limbs::shr_assign(x, n, fill)), "shr {n}");
                assert_eq!(a.w_shr_logical(n as isize), kernel(&|x| limbs::shr_assign(x, n, 0)), "logical shr {n}");
            }
        }
    }

    type I2 = Int<2>;
    fn prim(a: I2) -> i128 {
        a.as_()
    }

    /// `Int<2>` is exactly `i128`, so every operation has a primitive to answer to. The code under test is generic in L, so this pins the logic for every width.
    #[test]
    fn two_limbs_are_i128() {
        let mut s = Stream(0x9E3779B97F4A7C15);
        for _ in 0..1 << 14 {
            let (a, b): (I2, I2) = (s.int(), s.int());
            let (x, y) = (prim(a), prim(b));
            assert_eq!(a.cmp(&b), x.cmp(&y));
            assert_eq!(a.into_unsigned().cmp(&b.into_unsigned()), (x as u128).cmp(&(y as u128)));
            assert_eq!(prim(a.add_wrapping(b)), x.wrapping_add(y));
            assert_eq!(prim(a.sub_wrapping(b)), x.wrapping_sub(y));
            assert_eq!(prim(a.mul_wrapping(b)), x.wrapping_mul(y));
            assert_eq!(prim(a.neg_wrapping()), x.wrapping_neg());
            assert_eq!(prim(!a), !x);
            assert_eq!(prim(a & b), x & y);
            assert_eq!(prim(a | b), x | y);
            assert_eq!(prim(a ^ b), x ^ y);
            if y != 0 {
                assert_eq!(prim(a.w_div(b)), x.wrapping_div(y), "{x} / {y}");
                assert_eq!(prim(a.div_rem(b).1), x.wrapping_rem(y), "{x} % {y}");
                assert_eq!(prim(a.w_div_unsigned(b)), ((x as u128) / (y as u128)) as i128);
                assert_eq!(prim(a.w_rem_unsigned(b)), ((x as u128) % (y as u128)) as i128);
            }
            assert_eq!(a.leading_same(), x.leading_zeros().max(x.leading_ones()) as isize);
            assert_eq!(a.w_leading_zeros(), x.leading_zeros() as isize);
            assert_eq!(a.w_leading_ones(), x.leading_ones() as isize);
            assert_eq!(a.is_neg(), x < 0);
            assert_eq!(I2::min_value(), i128::MIN.as_());
            assert_eq!(I2::max_value(), i128::MAX.as_());
            assert_eq!(I2::one(), 1i128.as_());
            // Total wide shifts, across both signs of count and past the width.
            for n in -140isize..140 {
                let reference_shl = if n <= -128 {
                    x >> 127
                } else if n < 0 {
                    x >> -n
                } else if n >= 128 {
                    0
                } else {
                    x << n
                };
                assert_eq!(prim(a.w_shl(n)), reference_shl, "{x} w_shl {n}");
                assert_eq!(prim(a.w_shr(n.wrapping_neg())), reference_shl, "{x} w_shr {}", -n);
                let reference_logical = if n <= -128 || n >= 128 {
                    0
                } else if n < 0 {
                    x << -n
                } else {
                    ((x as u128) >> n) as i128
                };
                assert_eq!(prim(a.w_shr_logical(n)), reference_logical, "{x} w_shr_logical {n}");
            }
            assert_eq!(a.to_string(), x.to_string());
            assert_eq!(a.into_unsigned().to_string(), (x as u128).to_string());
        }
    }

    /// Conversion has the meaning of `as` between every pair of widths and signs.
    #[test]
    fn cast_is_as() {
        let mut s = Stream(0xD1B54A32D192ED03);
        for _ in 0..1 << 14 {
            let a: I2 = s.int();
            let x = prim(a);
            macro_rules! narrow {
                ($($t:ty),*) => {$(
                    let got: $t = a.as_();
                    assert_eq!(got, x as $t);
                    let back: I2 = got.as_();
                    assert_eq!(prim(back), got as i128);
                    let wide: Int<4> = got.as_();
                    let again: $t = wide.as_();
                    assert_eq!(again, got);
                    assert_eq!(wide.is_neg(), (got as i128) < 0 && <$t as FullInt>::SIGNED);
                    assert_eq!(a.saturate::<$t>() as i128, x.clamp(<$t>::MIN as i128, <$t>::MAX as i128), "saturate {x}");
                )*};
            }
            narrow!(i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, usize);
            // Widening then narrowing is the identity; widening keeps the sign.
            let wide: Int<4> = a.as_();
            assert_eq!(wide.is_neg(), x < 0);
            assert_eq!(Cast::<I2>::as_(wide), a);
            // Left-aligned cast: the value's top bits stay on top.
            let lifted: Int<4> = a.sa();
            assert_eq!(lifted, wide << 128usize);
            assert_eq!(lifted.sa::<I2>(), a);
            assert_eq!(a.sa::<i64>(), (x >> 64) as i64);
        }
    }

    /// Widths no primitive covers: the algebra pins the result. Division is checked by reconstruction in the kernel; here the signed layer is checked against it.
    #[test]
    fn wide_identities() {
        let mut s = Stream(0xA0761D6478BD642F);
        for _ in 0..1 << 12 {
            let (a, b, c): (Int<8>, Int<8>, Int<8>) = (s.int(), s.int(), s.int());
            assert_eq!(a.add_wrapping(b).sub_wrapping(b), a);
            assert_eq!(a.mul_wrapping(b), b.mul_wrapping(a));
            assert_eq!(
                a.mul_wrapping(b.add_wrapping(c)),
                a.mul_wrapping(b).add_wrapping(a.mul_wrapping(c))
            );
            assert_eq!(a.neg_wrapping().neg_wrapping(), a);
            assert_eq!(a.add_wrapping(a.neg_wrapping()), Int::zero());
            if !limbs::is_zero(&b.0) {
                let (q, r) = a.div_rem(b);
                assert_eq!(q.mul_wrapping(b).add_wrapping(r), a, "q * b + r");
                // Remainder carries the dividend's sign and is smaller in magnitude than the divisor.
                if !limbs::is_zero(&r.0) {
                    assert_eq!(r.is_neg(), a.is_neg());
                }
            }
            for n in [0usize, 1, 63, 64, 65, 200, 511] {
                assert_eq!((a << n).w_shr_logical(n as isize) << n, a << n);
                assert_eq!((a >> n).is_neg(), a.is_neg());
            }
        }
    }

    #[test]
    fn decimal_of_a_known_wide_value() {
        // 2^255 - 1, the largest F8 fraction.
        let max = F8::max_value();
        assert_eq!(
            max.to_string(),
            "57896044618658097711785492504343953926634992332820282019728792003956564819967"
        );
        assert_eq!(
            F8::min_value().to_string(),
            "-57896044618658097711785492504343953926634992332820282019728792003956564819968"
        );
        assert_eq!(F8::zero().to_string(), "0");
    }

    #[test]
    fn inflate_matches_the_primitive_rungs() {
        let mut s = Stream(0xE7037ED1A0B428DB);
        for _ in 0..1 << 12 {
            let a: I2 = s.int();
            let x = prim(a);
            // i64 → i128 is the widest primitive pair; F8 → Int<8> must do the same thing one rung up. Compare thru the shared low limbs and the pattern above them.
            let stored = x as i64;
            for normal in [false, true] {
                let reference: i128 = stored.inflate(normal);
                let wide = x.inflate(normal);
                assert_eq!(Cast::<i128>::as_(wide), x, "low half is the stored value");
                let high: i128 = (wide >> 128usize).as_();
                let expected_high = if normal { !(x >> 127) } else { x >> 127 };
                assert_eq!(high, expected_high, "high half of inflate({normal})");
                let reference_high = (reference >> 64) as i64;
                let expected_reference_high = if normal { !(stored >> 63) } else { stored >> 63 };
                assert_eq!(reference_high, expected_reference_high);
            }
            let widened = x.cycle_widen();
            assert_eq!(Cast::<i128>::as_(widened), x);
            assert!(limbs::is_zero(&widened.0[2..]));
            assert_eq!(x.left_hand_load(), x.sign_extend() << 128usize);
        }
    }
}
