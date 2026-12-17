use crate::core::limbs::{Limb, LIMB_BITS};
use core::cmp::Ordering;
use core::fmt::{Debug, Display};
use core::ops::{Add, BitAnd, BitOr, BitXor, Div, Mul, Neg, Not, Rem, Shl, Shr, Sub};

/// # Cast
///
/// Conversion between any two integer types Spirix handles, with the meaning of Rust's `as`: the source is extended to any width by its own signedness (sign bits for a signed source, zeros for an unsigned one) and the target keeps the low bits it has room for.
///
/// One blanket impl covers every pair of [`FullInt`] types, so generic code never has to name the pairs it converts between.
pub trait Cast<T> {
    fn as_(self) -> T;
}

impl<S: FullInt, T: FullInt> Cast<T> for S {
    #[inline(always)]
    fn as_(self) -> T {
        T::from_limbs(|i| self.limb(i))
    }
}

/// # FullInt
///
/// Any integer Spirix can convert to or from: the twelve primitive integers and the limb integers of the wide rungs, signed and unsigned alike.
///
/// A type is described by its width, its signedness and its limbs. Everything else here (`as_`, `saturate`, `sa`, `cmp_unsigned`) is derived from those three, so it means the same thing at every width.
pub trait FullInt:
    Copy + Ord + Shl<usize, Output = Self> + Shr<usize, Output = Self> + 'static
{
    /// Width in bits.
    const BITS: usize;
    /// True when the top bit is a sign.
    const SIGNED: bool;
    /// The unsigned type of the same width (itself, for a type that is already unsigned). Viewing a stored AMBIG=0 exponent thru it gives its cyclic position in [0, 2^N) with no sign extension.
    type Unsigned: FullInt;

    /// Limb `i` of the value, little-endian. A limb at or past the type's own width reads as its extension: sign bits for a signed type, zeros for an unsigned one. That makes `limb` total over `i`, which is what lets one function convert between any two widths.
    fn limb(self, i: usize) -> Limb;
    /// Builds the value from a limb source, reading as many limbs as the type holds and keeping the low `BITS` bits.
    fn from_limbs<G: Fn(usize) -> Limb>(g: G) -> Self;

    fn zero() -> Self;
    fn one() -> Self;
    fn min_value() -> Self;
    fn max_value() -> Self;

    /// True for a signed type with its top bit set. Always false for an unsigned type.
    fn is_neg(self) -> bool;

    /// Reinterpret the bit pattern as the same-width unsigned type. For an i8 stored exponent in AMBIG=0 form, this gives the unsigned cycle position (0 = AMBIG, 1..255 = normal). Widening this thru `.saturate::<isize>()` afterward gives a positive integer in [0, 2^N), suitable for native AMBIG=0 arithmetic without XOR translation.
    #[inline(always)]
    fn into_unsigned(self) -> Self::Unsigned {
        self.as_()
    }

    /// Converts self to type I, saturating at bounds instead of wrapping.
    ///
    /// When a value cannot be represented in the target type:
    /// - Positive values become the maximum value of type I
    /// - Negative values become the minimum value of type I
    /// - Values within range are converted exactly
    ///
    /// The value fits exactly when the cast survives the trip back AND reads with the same sign on both sides; the second half is what catches `200u8 → i8` (round-trips, but as -56) and `-1i8 → u8`.
    #[inline(always)]
    fn saturate<I: FullInt>(self) -> I {
        let cast: I = self.as_();
        let back: Self = cast.as_();
        if back == self && cast.is_neg() == self.is_neg() {
            cast
        } else if self.is_neg() {
            I::min_value()
        } else {
            I::max_value()
        }
    }

    /// Compare as unsigned (zero-cost: same bits, unsigned flags)
    #[inline(always)]
    fn cmp_unsigned(&self, other: &Self) -> Ordering {
        self.into_unsigned().cmp(&other.into_unsigned())
    }

    /// Left aligned cast (as backwards): the top bits of the source become the top bits of the target. Widening pads zeros on the right; narrowing drops the low bits.
    #[inline(always)]
    fn sa<I: FullInt>(self) -> I {
        if Self::BITS < I::BITS {
            let cast: I = self.as_();
            cast << (I::BITS - Self::BITS)
        } else if Self::BITS > I::BITS {
            (self >> (Self::BITS - I::BITS)).as_()
        } else {
            self.as_()
        }
    }
}

/// # Integer Trait
///
/// The requirements on the types that hold a `Scalar` or `Circle` fraction and exponent: a signed two's complement integer of fixed width.
///
/// It restricts types to signed fixed-width integers to ensure:
/// - Precise control over bit layouts and numerical operations
/// - Consistent handling for all variants
/// - Correct exponent representation and scaling
/// - Mathematical comparisons and Rust implementation compatibility
///
/// Rust's built-in signed integers satisfy it, and so do the limb integers of the wide rungs. The trait is Spirix's own: it names exactly the operations the arithmetic uses, so a type qualifies by implementing them and nothing else. IEEE floating-point types would clearly break Spirix.
///
/// The method names and signatures follow Rust's primitive integers. The `wrapping_*` family and the sign tests take `&self`, as the generic code that calls them was written.
pub trait Integer:
    FullInt
    + Inflate
    + Debug
    + Display
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Rem<Output = Self>
    + Neg<Output = Self>
    + Not<Output = Self>
    + BitAnd<Output = Self>
    + BitOr<Output = Self>
    + BitXor<Output = Self>
    + Shl<isize, Output = Self>
    + Shr<isize, Output = Self>
    + Shl<Self, Output = Self>
    + Shr<Self, Output = Self>
{
    fn is_zero(&self) -> bool;
    fn is_negative(&self) -> bool;
    fn is_positive(&self) -> bool;
    fn abs(&self) -> Self;
    fn leading_zeros(self) -> u32;
    fn leading_ones(self) -> u32;
    fn trailing_zeros(self) -> u32;
    fn count_ones(self) -> u32;
    fn rotate_left(self, n: u32) -> Self;
    fn rotate_right(self, n: u32) -> Self;
    fn wrapping_add(&self, v: &Self) -> Self;
    fn wrapping_sub(&self, v: &Self) -> Self;
    fn wrapping_mul(&self, v: &Self) -> Self;
    fn wrapping_neg(&self) -> Self;
}

macro_rules! impl_full_int {
    (signed: $($t:ty => $u:ty),*) => {$(
        impl FullInt for $t {
            const BITS: usize = <$t>::BITS as usize;
            const SIGNED: bool = true;
            type Unsigned = $u;
            #[inline(always)]
            fn limb(self, i: usize) -> Limb {
                let wide = self as i128;
                match i {
                    0 => wide as Limb,
                    1 => (wide >> LIMB_BITS) as Limb,
                    _ => (wide >> 127) as Limb,
                }
            }
            #[inline(always)]
            fn from_limbs<G: Fn(usize) -> Limb>(g: G) -> Self {
                if <Self as FullInt>::BITS > LIMB_BITS {
                    (g(0) as u128 | (g(1) as u128) << LIMB_BITS) as $t
                } else {
                    g(0) as $t
                }
            }
            #[inline(always)]
            fn zero() -> Self { 0 }
            #[inline(always)]
            fn one() -> Self { 1 }
            #[inline(always)]
            fn min_value() -> Self { <$t>::MIN }
            #[inline(always)]
            fn max_value() -> Self { <$t>::MAX }
            #[inline(always)]
            fn is_neg(self) -> bool { self < 0 }
        }
    )*};
    (unsigned: $($t:ty),*) => {$(
        impl FullInt for $t {
            const BITS: usize = <$t>::BITS as usize;
            const SIGNED: bool = false;
            type Unsigned = $t;
            #[inline(always)]
            fn limb(self, i: usize) -> Limb {
                let wide = self as u128;
                match i {
                    0 => wide as Limb,
                    1 => (wide >> LIMB_BITS) as Limb,
                    _ => 0,
                }
            }
            #[inline(always)]
            fn from_limbs<G: Fn(usize) -> Limb>(g: G) -> Self {
                if <Self as FullInt>::BITS > LIMB_BITS {
                    (g(0) as u128 | (g(1) as u128) << LIMB_BITS) as $t
                } else {
                    g(0) as $t
                }
            }
            #[inline(always)]
            fn zero() -> Self { 0 }
            #[inline(always)]
            fn one() -> Self { 1 }
            #[inline(always)]
            fn min_value() -> Self { <$t>::MIN }
            #[inline(always)]
            fn max_value() -> Self { <$t>::MAX }
            #[inline(always)]
            fn is_neg(self) -> bool { false }
        }
    )*};
}

impl_full_int!(signed: i8 => u8, i16 => u16, i32 => u32, i64 => u64, i128 => u128, isize => usize);
impl_full_int!(unsigned: u8, u16, u32, u64, u128, usize);

macro_rules! impl_integer {
    ($($t:ty),*) => {$(
        impl Integer for $t {
            #[inline(always)]
            fn is_zero(&self) -> bool { *self == 0 }
            #[inline(always)]
            fn is_negative(&self) -> bool { *self < 0 }
            #[inline(always)]
            fn is_positive(&self) -> bool { *self > 0 }
            #[inline(always)]
            fn abs(&self) -> Self { <$t>::abs(*self) }
            #[inline(always)]
            fn leading_zeros(self) -> u32 { <$t>::leading_zeros(self) }
            #[inline(always)]
            fn leading_ones(self) -> u32 { <$t>::leading_ones(self) }
            #[inline(always)]
            fn trailing_zeros(self) -> u32 { <$t>::trailing_zeros(self) }
            #[inline(always)]
            fn count_ones(self) -> u32 { <$t>::count_ones(self) }
            #[inline(always)]
            fn rotate_left(self, n: u32) -> Self { <$t>::rotate_left(self, n) }
            #[inline(always)]
            fn rotate_right(self, n: u32) -> Self { <$t>::rotate_right(self, n) }
            #[inline(always)]
            fn wrapping_add(&self, v: &Self) -> Self { <$t>::wrapping_add(*self, *v) }
            #[inline(always)]
            fn wrapping_sub(&self, v: &Self) -> Self { <$t>::wrapping_sub(*self, *v) }
            #[inline(always)]
            fn wrapping_mul(&self, v: &Self) -> Self { <$t>::wrapping_mul(*self, *v) }
            #[inline(always)]
            fn wrapping_neg(&self) -> Self { <$t>::wrapping_neg(*self) }
        }
    )*};
}

// The primitive signed integers. The limb integers of the wide rungs implement it beside their own definition.
impl_integer!(i8, i16, i32, i64, i128);

/// Wide arithmetic operations for inflate/operate/deflate pipeline. Implemented per stored/wide pair: i8/i16, i16/i32, i32/i64, i64/i128, i128/Int<4>, and each limb rung with the rung of twice its limbs.
pub trait WideOps: Sized + Copy {
    fn w_is_zero(&self) -> bool;
    fn w_is_negative(&self) -> bool;
    fn leading_same(&self) -> isize;
    fn w_leading_zeros(&self) -> isize;
    fn w_leading_ones(&self) -> isize;
    fn w_shl(self, n: isize) -> Self;
    fn w_shr(self, n: isize) -> Self;
    fn w_shr_logical(self, n: isize) -> Self;
    fn w_shl_assign(&mut self, n: isize);
    fn w_add(self, other: Self) -> Self;
    fn w_sub(self, other: Self) -> Self;
    fn w_mul(self, other: Self) -> Self;
    fn w_div(self, other: Self) -> Self;
    fn w_div_unsigned(self, other: Self) -> Self;
    fn w_rem_unsigned(self, other: Self) -> Self;
    fn w_neg(self) -> Self;
    fn w_and(self, other: Self) -> Self;
    fn w_or(self, other: Self) -> Self;
    fn w_xor(self, other: Self) -> Self;
    fn w_not(self) -> Self;

    // Constant-time forms (see core/ct.rs). Same results as the forms above at every input; the instructions executed do not depend on `self` or on the count. The defaults fall back to the forms above: a width that has not been given its own constant-time kernel yet says so by not overriding them.
    #[inline]
    fn w_shl_ct(self, n: isize) -> Self {
        self.w_shl(n)
    }
    #[inline]
    fn w_shr_ct(self, n: isize) -> Self {
        self.w_shr(n)
    }
    #[inline]
    fn w_shr_logical_ct(self, n: isize) -> Self {
        self.w_shr_logical(n)
    }
    #[inline]
    fn leading_same_ct(&self) -> isize {
        self.leading_same()
    }
    #[inline]
    fn w_leading_zeros_ct(&self) -> isize {
        self.w_leading_zeros()
    }
}

/// Restore the implicit sign bits into a wider type for arithmetic.
pub trait Inflate: Sized + Copy {
    type Wide: WideOps + Deflate<Self> + FullInt;
    fn sign_extend(self) -> Self::Wide;
    fn left_hand_load(self) -> Self::Wide;
    /// Branchless inflate-or-sign-extend. Normal class: inflate (XOR mask). Escaped class: sign_extend (no XOR).
    fn inflate(self, is_normal: bool) -> Self::Wide;
    /// Zero-extends the stored bit pattern into Wide, treating self as an unsigned cycle position. Used by AMBIG=0 native exponent arithmetic so cycle position math has enough headroom to detect wrap without the i8/i16/i32-only `isize` widening trap. For i8 (Wide=i16) this is `(self as u8) as i16`; for i128 (Wide=Int<4>) it's a zero-padded byte-copy thru Int<4>::from_le_bytes.
    fn cycle_widen(self) -> Self::Wide;
}

/// Extract stored fraction from wide result (take low FRAC bits).
pub trait Deflate<Stored>: Sized {
    fn deflate(self) -> Stored;
}

macro_rules! impl_wide_ops {
    ($wide:ty, $uwide:ty, $stored:ty, $frac:expr) => {
        impl Inflate for $stored {
            type Wide = $wide;

            #[inline]
            fn sign_extend(self) -> $wide {
                self as $wide
            }

            #[inline]
            fn left_hand_load(self) -> $wide {
                (self as $wide) << $frac
            }

            #[inline]
            fn inflate(self, is_normal: bool) -> $wide {
                let wide = self as $wide;
                let mask = (-(is_normal as $wide)) & ((-1 as $wide) << $frac);
                wide ^ mask
            }

            #[inline]
            fn cycle_widen(self) -> $wide {
                // Cast thru SAME-WIDTH unsigned (zero-extension) — NOT thru $uwide which is the unsigned-of-Wide and sign-extends.
                (self as <$stored as FullInt>::Unsigned) as $wide
            }
        }

        impl Deflate<$stored> for $wide {
            #[inline]
            fn deflate(self) -> $stored {
                self as $stored
            }
        }

        impl WideOps for $wide {
            #[inline]
            fn w_is_zero(&self) -> bool {
                *self == 0
            }
            #[inline]
            fn w_is_negative(&self) -> bool {
                *self < 0
            }
            #[inline]
            fn leading_same(&self) -> isize {
                self.leading_ones().max(self.leading_zeros()) as isize
            }
            #[inline]
            fn w_leading_zeros(&self) -> isize {
                (*self as $uwide).leading_zeros() as isize
            }
            #[inline]
            fn w_leading_ones(&self) -> isize {
                (*self as $uwide).leading_ones() as isize
            }
            // Total shifts: a negative count shifts the other way, and a count past the width saturates to the mathematical limit (0 for shl / logical shr, the sign fill for arithmetic shr). Rust's raw shift would PANIC on both in checked builds and silently mask the count in release (x << width == x << 0) — neither is the multiply-by-2^n the pipelines mean. Escaped-path normalization legitimately produces counts of -1 (leading == 1 with n_level == -2) and width (a zero or all-same wide), so the primitives must absorb them.
            #[inline]
            fn w_shl(self, n: isize) -> Self {
                const BITS: isize = (core::mem::size_of::<$wide>() * 8) as isize;
                if n < 0 {
                    return self.w_shr(n.wrapping_neg());
                }
                if n >= BITS {
                    return 0;
                }
                self << n
            }
            #[inline]
            fn w_shr(self, n: isize) -> Self {
                const BITS: isize = (core::mem::size_of::<$wide>() * 8) as isize;
                if n < 0 {
                    return self.w_shl(n.wrapping_neg());
                }
                if n >= BITS {
                    return if self < 0 { -1 } else { 0 };
                }
                self >> n
            }
            #[inline]
            fn w_shr_logical(self, n: isize) -> Self {
                const BITS: isize = (core::mem::size_of::<$wide>() * 8) as isize;
                if n < 0 {
                    return self.w_shl(n.wrapping_neg());
                }
                if n >= BITS {
                    return 0;
                }
                ((self as $uwide) >> n) as $wide
            }
            #[inline]
            fn w_shl_assign(&mut self, n: isize) {
                *self = self.w_shl(n);
            }
            #[inline]
            fn w_add(self, other: Self) -> Self {
                <$wide>::wrapping_add(self, other)
            }
            #[inline]
            fn w_sub(self, other: Self) -> Self {
                <$wide>::wrapping_sub(self, other)
            }
            #[inline]
            fn w_mul(self, other: Self) -> Self {
                <$wide>::wrapping_mul(self, other)
            }
            #[inline]
            fn w_div(self, other: Self) -> Self {
                self.wrapping_div(other)
            }
            #[inline]
            fn w_div_unsigned(self, other: Self) -> Self {
                ((self as $uwide) / (other as $uwide)) as $wide
            }
            #[inline]
            fn w_rem_unsigned(self, other: Self) -> Self {
                ((self as $uwide) % (other as $uwide)) as $wide
            }
            #[inline]
            fn w_neg(self) -> Self {
                <$wide>::wrapping_neg(self)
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
            // Total shifts with no branch on the count. Both directions are computed at the count's magnitude reduced into the width, and masks pick the direction and the past-the-width limit (0, or the sign fill for an arithmetic right shift).
            #[inline]
            fn w_shl_ct(self, n: isize) -> Self {
                const BITS: isize = (core::mem::size_of::<$wide>() * 8) as isize;
                let neg = n >> (isize::BITS - 1);
                let a = (n ^ neg).wrapping_sub(neg);
                // `a < 0` is isize::MIN, whose magnitude does not fit: it is past every width.
                let big = crate::core::ct::mask((a >= BITS) | (a < 0));
                let s = (a & (BITS - 1)) as u32;
                let left = self.wrapping_shl(s) & !(big as $wide);
                let fill = self >> (BITS - 1);
                let right = (self.wrapping_shr(s) & !(big as $wide)) | (fill & (big as $wide));
                (left & !(neg as $wide)) | (right & (neg as $wide))
            }
            #[inline]
            fn w_shr_ct(self, n: isize) -> Self {
                self.w_shl_ct(n.wrapping_neg())
            }
            #[inline]
            fn w_shr_logical_ct(self, n: isize) -> Self {
                const BITS: isize = (core::mem::size_of::<$wide>() * 8) as isize;
                let neg = n >> (isize::BITS - 1);
                let a = (n ^ neg).wrapping_sub(neg);
                let big = crate::core::ct::mask((a >= BITS) | (a < 0));
                let s = (a & (BITS - 1)) as u32;
                let left = self.wrapping_shl(s);
                let right = ((self as $uwide).wrapping_shr(s)) as $wide;
                ((left & (neg as $wide)) | (right & !(neg as $wide))) & !(big as $wide)
            }
            #[inline]
            fn leading_same_ct(&self) -> isize {
                const BITS: isize = (core::mem::size_of::<$wide>() * 8) as isize;
                // Folding the sign fill in turns the run of leading sign bits into a run of leading zeros.
                let folded = (*self ^ (*self >> (BITS - 1))) as $uwide;
                crate::core::ct::leading_zeros_128(folded as u128).wrapping_sub(128 - BITS)
            }
            #[inline]
            fn w_leading_zeros_ct(&self) -> isize {
                const BITS: isize = (core::mem::size_of::<$wide>() * 8) as isize;
                crate::core::ct::leading_zeros_128((*self as $uwide) as u128).wrapping_sub(128 - BITS)
            }
        }
    };
}

impl_wide_ops!(i16, u16, i8, 8);
impl_wide_ops!(i32, u32, i16, 16);
impl_wide_ops!(i64, u64, i32, 32);
impl_wide_ops!(i128, u128, i64, 64);

