//! The per-type constants of the limb rungs (fractions above `i128`).
//!
//! These are the same constants, with the same bit patterns and exponents, as the primitive rungs in `scalar.rs` and `circle.rs`. Only the way a fraction is written differs: a primitive takes a literal, a limb integer takes one of `Int`'s compile-time constructors. The transcendental values come from `wide_table.rs`; the 128-bit literals of the primitive rungs are the top two limbs of those same tables.
//!
//! The limb rungs pair with exponents `E4` and up only: an exponent has to be able to count its own fraction's bits, and a 256-bit fraction does not fit an 8-bit exponent. `at_binade` (constants/mod.rs) still writes the epsilon and contiguous constants, so a pairing added past that rule would get the escaped value and not a wrapped exponent.

use crate::constants::wide_table as T;
use crate::core::int::{F8, F9, FA, FB, FC};
use crate::core::integer::FullInt;
use crate::core::limbs::LIMB_MASK;
use crate::{Circle, CircleConstants, Scalar, ScalarConstants};

macro_rules! impl_scalar_constants_wide {
    ($($f:ty, $e:ty);*) => {$(
impl Scalar<$f, $e> {
    // Fraction (N0): no stored sign bit; the MSB encodes value sign via implicit complement. Exponent (AMBIG=0): stored = logical ^ MIN, bit pattern 0 is the ambiguous sentinel. Both exactly as in `scalar.rs`.
    pub const MAX:     Self = Self { fraction: <$f>::ONES, exponent: -1 };
    pub const MIN:     Self = Self { fraction: <$f>::ZERO, exponent: -1 };
    pub const MIN_POS: Self = Self { fraction: <$f>::MIN,  exponent: 1 };
    pub const MAX_NEG: Self = Self { fraction: <$f>::MAX,  exponent: 1 };
    // Epsilon / contiguous: logical exps at ±FRAC_BITS and ±(FRAC_BITS-1), the binade boundaries of a FRAC_BITS-wide fraction.
    pub const POS_NORMAL_EPSILON: Self = at_binade!($e, -(<$f as FullInt>::BITS as i128), |exponent| Self { fraction: <$f>::MIN, exponent }, Self::VANISHED_POS);
    pub const NEG_NORMAL_EPSILON: Self = at_binade!($e, -1 - (<$f as FullInt>::BITS as i128), |exponent| Self { fraction: <$f>::ZERO, exponent }, Self::VANISHED_NEG);
    pub const MAX_CONTIGUOUS:     Self = at_binade!($e, <$f as FullInt>::BITS as i128 - 1, |exponent| Self { fraction: <$f>::ONES, exponent }, Self::EXPLODED_POS);
    pub const MIN_CONTIGUOUS:     Self = at_binade!($e, <$f as FullInt>::BITS as i128 - 1, |exponent| Self { fraction: <$f>::low(1), exponent }, Self::EXPLODED_NEG);
    pub const ZERO:                Self = Self { fraction: <$f>::ZERO, exponent: 0 };
    pub const INFINITY:            Self = Self { fraction: <$f>::ONES, exponent: 0 };
    pub const ONE:                 Self = Self { fraction: <$f>::MIN,  exponent: <$e>::MIN };
    pub const NEG_ONE:             Self = Self { fraction: <$f>::ZERO, exponent: <$e>::MAX };
    pub const EFFECTIVELY_POS_ONE: Self = Self { fraction: <$f>::ONES, exponent: <$e>::MAX };
    pub const EFFECTIVELY_NEG_ONE: Self = Self { fraction: <$f>::low(1), exponent: <$e>::MAX };
    pub const TWO:                 Self = Self { fraction: <$f>::MIN,  exponent: 1 ^ <$e>::MIN };
    pub const HALF:                Self = Self { fraction: <$f>::MIN,  exponent: <$e>::MAX };
    // Escape patterns at the ambiguous exponent, class by leading-same-bit count: exploded `01` / `10`, vanished `001` / `110`.
    pub const EXPLODED_POS: Self = Self { fraction: <$f>::top(1 << (LIMB_MASK - 1)), exponent: 0 };
    pub const EXPLODED_NEG: Self = Self { fraction: <$f>::MIN,                       exponent: 0 };
    pub const VANISHED_POS: Self = Self { fraction: <$f>::top(1 << (LIMB_MASK - 2)), exponent: 0 };
    pub const VANISHED_NEG: Self = Self { fraction: <$f>::top(3 << (LIMB_MASK - 1)), exponent: 0 };

    // Transcendentals: the table's mantissa floored to this width. A negative constant is the floor of the negated value, as on the primitive rungs.
    pub const PI: Self = Self { fraction: <$f>::from_table(&T::PI), exponent: 1 ^ <$e>::MIN };
    pub const NEG_PI: Self = Self { fraction: <$f>::from_table_negated(&T::PI), exponent: 1 ^ <$e>::MIN };
    pub const TAU: Self = Self { fraction: <$f>::from_table(&T::PI), exponent: 2 ^ <$e>::MIN };
    pub const NEG_TAU: Self = Self { fraction: <$f>::from_table_negated(&T::PI), exponent: 2 ^ <$e>::MIN };
    pub const TWO_PI: Self = Self::TAU;
    pub const HALF_PI: Self = Self { fraction: <$f>::from_table(&T::PI), exponent: 0 ^ <$e>::MIN };
    pub const NEG_HALF_PI: Self = Self { fraction: <$f>::from_table_negated(&T::PI), exponent: 0 ^ <$e>::MIN };
    pub const FOURTH_PI: Self = Self { fraction: <$f>::from_table(&T::PI), exponent: -1 ^ <$e>::MIN };
    pub const NEG_FOURTH_PI: Self = Self { fraction: <$f>::from_table_negated(&T::PI), exponent: -1 ^ <$e>::MIN };
    pub const EIGHTH_PI: Self = Self { fraction: <$f>::from_table(&T::PI), exponent: -2 ^ <$e>::MIN };
    pub const THIRD_PI: Self = Self { fraction: <$f>::from_table(&T::THIRD_PI), exponent: 0 ^ <$e>::MIN };
    pub const SIXTH_PI: Self = Self { fraction: <$f>::from_table(&T::THIRD_PI), exponent: -1 ^ <$e>::MIN };
    pub const ONE_OVER_PI: Self = Self { fraction: <$f>::from_table(&T::ONE_OVER_PI), exponent: -2 ^ <$e>::MIN };
    pub const TWO_OVER_PI: Self = Self { fraction: <$f>::from_table(&T::ONE_OVER_PI), exponent: -1 ^ <$e>::MIN };
    pub const SQRT_PI: Self = Self { fraction: <$f>::from_table(&T::SQRT_PI), exponent: 0 ^ <$e>::MIN };
    pub const ONE_OVER_SQRT_PI: Self = Self { fraction: <$f>::from_table(&T::ONE_OVER_SQRT_PI), exponent: -1 ^ <$e>::MIN };
    pub const TWO_OVER_SQRT_PI: Self = Self { fraction: <$f>::from_table(&T::ONE_OVER_SQRT_PI), exponent: 0 ^ <$e>::MIN };
    pub const ONE_OVER_SQRT_TAU: Self = Self { fraction: <$f>::from_table(&T::ONE_OVER_SQRT_TAU), exponent: -2 ^ <$e>::MIN };
    pub const E: Self = Self { fraction: <$f>::from_table(&T::E), exponent: 1 ^ <$e>::MIN };
    pub const LN_TWO: Self = Self { fraction: <$f>::from_table(&T::LN_TWO), exponent: -1 ^ <$e>::MIN };
    pub const LB_E: Self = Self { fraction: <$f>::from_table(&T::LB_E), exponent: 0 ^ <$e>::MIN };
    pub const SQRT_TWO: Self = Self { fraction: <$f>::from_table(&T::SQRT_TWO), exponent: 0 ^ <$e>::MIN };
    pub const ONE_OVER_SQRT_TWO: Self = Self { fraction: <$f>::from_table(&T::SQRT_TWO), exponent: -1 ^ <$e>::MIN };
    pub const SQRT_THREE: Self = Self { fraction: <$f>::from_table(&T::SQRT_THREE), exponent: 0 ^ <$e>::MIN };
    pub const ONE_OVER_SQRT_THREE: Self = Self { fraction: <$f>::from_table(&T::ONE_OVER_SQRT_THREE), exponent: -1 ^ <$e>::MIN };
    pub const EULER_GAMMA: Self = Self { fraction: <$f>::from_table(&T::EULER_GAMMA), exponent: -1 ^ <$e>::MIN };
    pub const PHI: Self = Self { fraction: <$f>::from_table(&T::PHI), exponent: 0 ^ <$e>::MIN };
    pub const CATALAN: Self = Self { fraction: <$f>::from_table(&T::CATALAN), exponent: -1 ^ <$e>::MIN };
}

forward_scalar_constants!($f, $e);
    )*};
}

macro_rules! impl_circle_constants_wide {
    ($($f:ty, $e:ty);*) => {$(
impl Circle<$f, $e> {
    // Explicit sign in the MSB, N-1 normalization: +1 is `01` then zeros, -1 is `10` then zeros. Exponent as for Scalar. Both exactly as in `circle.rs`.
    pub const MAX:     Self = Self { real: <$f>::MAX, imaginary: <$f>::ZERO, exponent: -1 };
    pub const MIN:     Self = Self { real: <$f>::MIN, imaginary: <$f>::ZERO, exponent: -1 };
    pub const MIN_POS: Self = Self { real: <$f>::top(1 << (LIMB_MASK - 1)), imaginary: <$f>::ZERO, exponent: 1 };
    pub const MAX_NEG: Self = Self { real: <$f>::MIN, imaginary: <$f>::ZERO, exponent: 1 };
    pub const POS_NORMAL_EPSILON: Self = at_binade!($e, 1 - (<$f as FullInt>::BITS as i128), |exponent| Self { real: <$f>::top(1 << (LIMB_MASK - 1)), imaginary: <$f>::ZERO, exponent }, Self { real: <$f>::top(1 << (LIMB_MASK - 2)), imaginary: <$f>::ZERO, exponent: 0 });
    pub const NEG_NORMAL_EPSILON: Self = at_binade!($e, -(<$f as FullInt>::BITS as i128), |exponent| Self { real: <$f>::MIN, imaginary: <$f>::ZERO, exponent }, Self { real: <$f>::top(3 << (LIMB_MASK - 1)), imaginary: <$f>::ZERO, exponent: 0 });
    pub const MAX_CONTIGUOUS:     Self = at_binade!($e, <$f as FullInt>::BITS as i128 - 2, |exponent| Self { real: <$f>::MIN.add_limb_const(1).not_const(), imaginary: <$f>::ZERO, exponent }, Self { real: <$f>::top(1 << (LIMB_MASK - 1)), imaginary: <$f>::ZERO, exponent: 0 });
    pub const MIN_CONTIGUOUS:     Self = at_binade!($e, <$f as FullInt>::BITS as i128 - 2, |exponent| Self { real: <$f>::MIN.add_limb_const(1), imaginary: <$f>::ZERO, exponent }, Self { real: <$f>::MIN, imaginary: <$f>::ZERO, exponent: 0 });
    pub const ZERO:                Self = Self { real: <$f>::ZERO, imaginary: <$f>::ZERO, exponent: 0 };
    pub const INFINITY:            Self = Self { real: <$f>::ONES, imaginary: <$f>::ONES, exponent: 0 };
    pub const ONE:                 Self = Self { real: <$f>::top(1 << (LIMB_MASK - 1)), imaginary: <$f>::ZERO, exponent: <$e>::MIN };
    pub const NEG_ONE:             Self = Self { real: <$f>::MIN, imaginary: <$f>::ZERO, exponent: <$e>::MAX };
    pub const EFFECTIVELY_POS_ONE: Self = Self { real: <$f>::MAX, imaginary: <$f>::ZERO, exponent: <$e>::MAX };
    pub const EFFECTIVELY_NEG_ONE: Self = Self { real: <$f>::MIN.add_limb_const(1), imaginary: <$f>::ZERO, exponent: <$e>::MAX };
    pub const TWO:                 Self = Self { real: <$f>::top(1 << (LIMB_MASK - 1)), imaginary: <$f>::ZERO, exponent: 1 ^ <$e>::MIN };
    pub const HALF:                Self = Self { real: <$f>::top(1 << (LIMB_MASK - 1)), imaginary: <$f>::ZERO, exponent: <$e>::MAX };
    pub const POS_I:               Self = Self { real: <$f>::ZERO, imaginary: <$f>::top(1 << (LIMB_MASK - 1)), exponent: <$e>::MIN };
    pub const NEG_I:               Self = Self { real: <$f>::ZERO, imaginary: <$f>::MIN, exponent: <$e>::MAX };

    // Transcendentals: the table's mantissa under an explicit sign bit, so shifted down one; a negative constant is its exact negation, as on the primitive rungs.
    pub const PI: Self = Self { real: <$f>::from_table(&T::PI).shr_one_const(), imaginary: <$f>::ZERO, exponent: 1 ^ <$e>::MIN };
    pub const NEG_PI: Self = Self { real: <$f>::from_table(&T::PI).shr_one_const().neg_const(), imaginary: <$f>::ZERO, exponent: 1 ^ <$e>::MIN };
    pub const TAU: Self = Self { real: <$f>::from_table(&T::PI).shr_one_const(), imaginary: <$f>::ZERO, exponent: 2 ^ <$e>::MIN };
    pub const NEG_TAU: Self = Self { real: <$f>::from_table(&T::PI).shr_one_const().neg_const(), imaginary: <$f>::ZERO, exponent: 2 ^ <$e>::MIN };
    pub const TWO_PI: Self = Self::TAU;
    pub const PI_OVER_TWO: Self = Self { real: <$f>::from_table(&T::PI).shr_one_const(), imaginary: <$f>::ZERO, exponent: <$e>::MIN };
    pub const NEG_PI_OVER_TWO: Self = Self { real: <$f>::from_table(&T::PI).shr_one_const().neg_const(), imaginary: <$f>::ZERO, exponent: <$e>::MIN };
    pub const PI_OVER_THREE: Self = Self { real: <$f>::from_table(&T::THIRD_PI).shr_one_const(), imaginary: <$f>::ZERO, exponent: <$e>::MIN };
    pub const PI_OVER_FOUR: Self = Self { real: <$f>::from_table(&T::PI).shr_one_const(), imaginary: <$f>::ZERO, exponent: <$e>::MAX };
    pub const PI_OVER_SIX: Self = Self { real: <$f>::from_table(&T::THIRD_PI).shr_one_const(), imaginary: <$f>::ZERO, exponent: <$e>::MAX };
    pub const PI_OVER_EIGHT: Self = Self { real: <$f>::from_table(&T::PI).shr_one_const(), imaginary: <$f>::ZERO, exponent: -2 ^ <$e>::MIN };
    pub const ONE_OVER_PI: Self = Self { real: <$f>::from_table(&T::ONE_OVER_PI).shr_one_const(), imaginary: <$f>::ZERO, exponent: -2 ^ <$e>::MIN };
    pub const TWO_OVER_PI: Self = Self { real: <$f>::from_table(&T::ONE_OVER_PI).shr_one_const(), imaginary: <$f>::ZERO, exponent: <$e>::MAX };
    pub const E: Self = Self { real: <$f>::from_table(&T::E).shr_one_const(), imaginary: <$f>::ZERO, exponent: 1 ^ <$e>::MIN };
    pub const LN_TWO: Self = Self { real: <$f>::from_table(&T::LN_TWO).shr_one_const(), imaginary: <$f>::ZERO, exponent: <$e>::MAX };
    pub const LB_E: Self = Self { real: <$f>::from_table(&T::LB_E).shr_one_const(), imaginary: <$f>::ZERO, exponent: <$e>::MIN };
    pub const SQRT_TWO: Self = Self { real: <$f>::from_table(&T::SQRT_TWO).shr_one_const(), imaginary: <$f>::ZERO, exponent: <$e>::MIN };
}

forward_circle_constants!($f, $e);
    )*};
}

/// Every limb rung against every exponent width that can count its bits (`E4` and up).
macro_rules! impl_wide_rungs {
    ($($f:ty),*) => {$(
        impl_scalar_constants_wide!($f, i16; $f, i32; $f, i64; $f, i128);
        impl_circle_constants_wide!($f, i16; $f, i32; $f, i64; $f, i128);
    )*};
}
impl_wide_rungs!(F8, F9, FA, FB, FC);
