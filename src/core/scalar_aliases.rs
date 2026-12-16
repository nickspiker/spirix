use crate::Scalar;

/// ScalarF3E3: Minimal precision and range floating-point type
/// - Fraction: 8-bit (2³) provides ~2.1 decimal digits precision
/// - Exponent: 8-bit (2³) supports values up to ~10^±38.5
pub type ScalarF3E3 = Scalar<i8, i8>;

/// ScalarF4E3: Limited precision with small range floating-point type
/// - Fraction: 16-bit (2⁴) provides ~4.5 decimal digits precision
/// - Exponent: 8-bit (2³) supports values up to ~10^±38.5
pub type ScalarF4E3 = Scalar<i16, i8>;

/// ScalarF5E3: Standard precision with small range floating-point type
/// - Fraction: 32-bit (2⁵) provides ~9.3 decimal digits precision
/// - Exponent: 8-bit (2³) supports values up to ~10^±38.5
pub type ScalarF5E3 = Scalar<i32, i8>;

/// ScalarF6E3: High precision with small range floating-point type
/// - Fraction: 64-bit (2⁶) provides ~18.9 decimal digits precision
/// - Exponent: 8-bit (2³) supports values up to ~10^±38.5
pub type ScalarF6E3 = Scalar<i64, i8>;

/// ScalarF7E3: Ultra-high precision with small range floating-point type
/// - Fraction: 128-bit (2⁷) provides ~38.2 decimal digits precision
/// - Exponent: 8-bit (2³) supports values up to ~10^±38.5
pub type ScalarF7E3 = Scalar<i128, i8>;

/// ScalarF3E4: Minimal precision with medium range floating-point type
/// - Fraction: 8-bit (2³) provides ~2.1 decimal digits precision
/// - Exponent: 16-bit (2⁴) supports values up to ~10^±9860
pub type ScalarF3E4 = Scalar<i8, i16>;

/// ScalarF4E4: Limited precision and medium range floating-point type
/// - Fraction: 16-bit (2⁴) provides ~4.5 decimal digits precision
/// - Exponent: 16-bit (2⁴) supports values up to ~10^±9860
pub type ScalarF4E4 = Scalar<i16, i16>;

/// ScalarF5E4: Standard precision with medium range floating-point type
/// - Fraction: 32-bit (2⁵) provides ~9.3 decimal digits precision
/// - Exponent: 16-bit (2⁴) supports values up to ~10^±9860
pub type ScalarF5E4 = Scalar<i32, i16>;

/// ScalarF6E4: High precision with medium range floating-point type
/// - Fraction: 64-bit (2⁶) provides ~18.9 decimal digits precision
/// - Exponent: 16-bit (2⁴) supports values up to ~10^±9860
pub type ScalarF6E4 = Scalar<i64, i16>;

/// ScalarF7E4: Ultra-high precision with medium range floating-point type
/// - Fraction: 128-bit (2⁷) provides ~38.2 decimal digits precision
/// - Exponent: 16-bit (2⁴) supports values up to ~10^±9860
pub type ScalarF7E4 = Scalar<i128, i16>;

/// ScalarF3E5: Minimal precision with large range floating-point type
/// - Fraction: 8-bit (2³) provides ~2.1 decimal digits precision
/// - Exponent: 32-bit (2⁵) supports values up to ~10^(10^8.81)
pub type ScalarF3E5 = Scalar<i8, i32>;

/// ScalarF4E5: Limited precision with large range floating-point type
/// - Fraction: 16-bit (2⁴) provides ~4.5 decimal digits precision
/// - Exponent: 32-bit (2⁵) supports values up to ~10^(10^8.81)
pub type ScalarF4E5 = Scalar<i16, i32>;

/// ScalarF5E5: Standard precision with large range floating-point type
/// - Fraction: 32-bit (2⁵) provides ~9.3 decimal digits precision
/// - Exponent: 32-bit (2⁵) supports values up to ~10^(10^8.81)
pub type ScalarF5E5 = Scalar<i32, i32>;

/// ScalarF6E5: High precision with large range floating-point type
/// - Fraction: 64-bit (2⁶) provides ~18.9 decimal digits precision
/// - Exponent: 32-bit (2⁵) supports values up to ~10^(10^8.81)
pub type ScalarF6E5 = Scalar<i64, i32>;

/// ScalarF7E5: Ultra-high precision with large range floating-point type
/// - Fraction: 128-bit (2⁷) provides ~38.2 decimal digits precision
/// - Exponent: 32-bit (2⁵) supports values up to ~10^(10^8.81)
pub type ScalarF7E5 = Scalar<i128, i32>;

/// ScalarF3E6: Minimal precision with huge range floating-point type
/// - Fraction: 8-bit (2³) provides ~2.1 decimal digits precision
/// - Exponent: 64-bit (2⁶) supports values up to ~10^(10^18.4)
pub type ScalarF3E6 = Scalar<i8, i64>;

/// ScalarF4E6: Limited precision with huge range floating-point type
/// - Fraction: 16-bit (2⁴) provides ~4.5 decimal digits precision
/// - Exponent: 64-bit (2⁶) supports values up to ~10^(10^18.4)
pub type ScalarF4E6 = Scalar<i16, i64>;

/// ScalarF5E6: Standard precision with huge range floating-point type
/// - Fraction: 32-bit (2⁵) provides ~9.3 decimal digits precision
/// - Exponent: 64-bit (2⁶) supports values up to ~10^(10^18.4)
pub type ScalarF5E6 = Scalar<i32, i64>;

/// ScalarF6E6: High precision with huge range floating-point type
/// - Fraction: 64-bit (2⁶) provides ~18.9 decimal digits precision
/// - Exponent: 64-bit (2⁶) supports values up to ~10^(10^18.4)
pub type ScalarF6E6 = Scalar<i64, i64>;

/// ScalarF7E6: Ultra-high precision with huge range floating-point type
/// - Fraction: 128-bit (2⁷) provides ~38.2 decimal digits precision
/// - Exponent: 64-bit (2⁶) supports values up to ~10^(10^18.4)
pub type ScalarF7E6 = Scalar<i128, i64>;

/// ScalarF3E7: Minimal precision with ridiculous range floating-point type
/// - Fraction: 8-bit (2³) provides ~2.1 decimal digits precision
/// - Exponent: 128-bit (2⁷) supports values up to ~10^(10^37.7)
pub type ScalarF3E7 = Scalar<i8, i128>;

/// ScalarF4E7: Limited precision with ridiculous range floating-point type
/// - Fraction: 16-bit (2⁴) provides ~4.5 decimal digits precision
/// - Exponent: 128-bit (2⁷) supports values up to ~10^(10^37.7)
pub type ScalarF4E7 = Scalar<i16, i128>;

/// ScalarF5E7: Standard precision with ridiculous range floating-point type
/// - Fraction: 32-bit (2⁵) provides ~9.3 decimal digits precision
/// - Exponent: 128-bit (2⁷) supports values up to ~10^(10^37.7)
pub type ScalarF5E7 = Scalar<i32, i128>;

/// ScalarF6E7: High precision with ridiculous range floating-point type
/// - Fraction: 64-bit (2⁶) provides ~18.9 decimal digits precision
/// - Exponent: 128-bit (2⁷) supports values up to ~10^(10^37.7)
pub type ScalarF6E7 = Scalar<i64, i128>;

/// ScalarF7E7: Ultra-high precision and ridiculous range floating-point type
/// - Fraction: 128-bit (2⁷) provides ~38.2 decimal digits precision
/// - Exponent: 128-bit (2⁷) supports values up to ~10^(10^37.7)
pub type ScalarF7E7 = Scalar<i128, i128>;

// ───────────────────────────── Limb rungs: fractions above 128 bits ─────────────────────────────
// They pair with E4 and up: an exponent has to be able to count its own fraction's bits, and 256 does not fit an i8.
use crate::core::int::{F8, F9, FA, FB, FC};

/// ScalarF8E4: limb rung 8
/// - Fraction: 256-bit (marker 8) provides ~77.0 decimal digits precision
/// - Exponent: 16-bit (2⁴) supports values up to ~10^±9864
pub type ScalarF8E4 = Scalar<F8, i16>;

/// ScalarF8E5: limb rung 8
/// - Fraction: 256-bit (marker 8) provides ~77.0 decimal digits precision
/// - Exponent: 32-bit (2⁵) supports values up to ~10^±(10^8.81)
pub type ScalarF8E5 = Scalar<F8, i32>;

/// ScalarF8E6: limb rung 8
/// - Fraction: 256-bit (marker 8) provides ~77.0 decimal digits precision
/// - Exponent: 64-bit (2⁶) supports values up to ~10^±(10^18.4)
pub type ScalarF8E6 = Scalar<F8, i64>;

/// ScalarF8E7: limb rung 8
/// - Fraction: 256-bit (marker 8) provides ~77.0 decimal digits precision
/// - Exponent: 128-bit (2⁷) supports values up to ~10^±(10^37.7)
pub type ScalarF8E7 = Scalar<F8, i128>;

/// ScalarF9E4: limb rung 9
/// - Fraction: 512-bit (marker 9) provides ~154.1 decimal digits precision
/// - Exponent: 16-bit (2⁴) supports values up to ~10^±9864
pub type ScalarF9E4 = Scalar<F9, i16>;

/// ScalarF9E5: limb rung 9
/// - Fraction: 512-bit (marker 9) provides ~154.1 decimal digits precision
/// - Exponent: 32-bit (2⁵) supports values up to ~10^±(10^8.81)
pub type ScalarF9E5 = Scalar<F9, i32>;

/// ScalarF9E6: limb rung 9
/// - Fraction: 512-bit (marker 9) provides ~154.1 decimal digits precision
/// - Exponent: 64-bit (2⁶) supports values up to ~10^±(10^18.4)
pub type ScalarF9E6 = Scalar<F9, i64>;

/// ScalarF9E7: limb rung 9
/// - Fraction: 512-bit (marker 9) provides ~154.1 decimal digits precision
/// - Exponent: 128-bit (2⁷) supports values up to ~10^±(10^37.7)
pub type ScalarF9E7 = Scalar<F9, i128>;

/// ScalarFAE4: limb rung A
/// - Fraction: 1024-bit (marker A) provides ~308.2 decimal digits precision
/// - Exponent: 16-bit (2⁴) supports values up to ~10^±9864
pub type ScalarFAE4 = Scalar<FA, i16>;

/// ScalarFAE5: limb rung A
/// - Fraction: 1024-bit (marker A) provides ~308.2 decimal digits precision
/// - Exponent: 32-bit (2⁵) supports values up to ~10^±(10^8.81)
pub type ScalarFAE5 = Scalar<FA, i32>;

/// ScalarFAE6: limb rung A
/// - Fraction: 1024-bit (marker A) provides ~308.2 decimal digits precision
/// - Exponent: 64-bit (2⁶) supports values up to ~10^±(10^18.4)
pub type ScalarFAE6 = Scalar<FA, i64>;

/// ScalarFAE7: limb rung A
/// - Fraction: 1024-bit (marker A) provides ~308.2 decimal digits precision
/// - Exponent: 128-bit (2⁷) supports values up to ~10^±(10^37.7)
pub type ScalarFAE7 = Scalar<FA, i128>;

/// ScalarFBE4: limb rung B
/// - Fraction: 2048-bit (marker B) provides ~616.5 decimal digits precision
/// - Exponent: 16-bit (2⁴) supports values up to ~10^±9864
pub type ScalarFBE4 = Scalar<FB, i16>;

/// ScalarFBE5: limb rung B
/// - Fraction: 2048-bit (marker B) provides ~616.5 decimal digits precision
/// - Exponent: 32-bit (2⁵) supports values up to ~10^±(10^8.81)
pub type ScalarFBE5 = Scalar<FB, i32>;

/// ScalarFBE6: limb rung B
/// - Fraction: 2048-bit (marker B) provides ~616.5 decimal digits precision
/// - Exponent: 64-bit (2⁶) supports values up to ~10^±(10^18.4)
pub type ScalarFBE6 = Scalar<FB, i64>;

/// ScalarFBE7: limb rung B
/// - Fraction: 2048-bit (marker B) provides ~616.5 decimal digits precision
/// - Exponent: 128-bit (2⁷) supports values up to ~10^±(10^37.7)
pub type ScalarFBE7 = Scalar<FB, i128>;

/// ScalarFCE4: limb rung C
/// - Fraction: 4096-bit (marker C) provides ~1233.0 decimal digits precision
/// - Exponent: 16-bit (2⁴) supports values up to ~10^±9864
pub type ScalarFCE4 = Scalar<FC, i16>;

/// ScalarFCE5: limb rung C
/// - Fraction: 4096-bit (marker C) provides ~1233.0 decimal digits precision
/// - Exponent: 32-bit (2⁵) supports values up to ~10^±(10^8.81)
pub type ScalarFCE5 = Scalar<FC, i32>;

/// ScalarFCE6: limb rung C
/// - Fraction: 4096-bit (marker C) provides ~1233.0 decimal digits precision
/// - Exponent: 64-bit (2⁶) supports values up to ~10^±(10^18.4)
pub type ScalarFCE6 = Scalar<FC, i64>;

/// ScalarFCE7: limb rung C
/// - Fraction: 4096-bit (marker C) provides ~1233.0 decimal digits precision
/// - Exponent: 128-bit (2⁷) supports values up to ~10^±(10^37.7)
pub type ScalarFCE7 = Scalar<FC, i128>;
