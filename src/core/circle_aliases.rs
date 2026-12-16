use crate::Circle;

/// CircleF3E3: Minimal precision and range complex floating-point type
/// - Fraction: 8-bit (2³) provides ~2.1 decimal digits precision
/// - Exponent: 8-bit (2³) supports values up to ~10^±38.5
pub type CircleF3E3 = Circle<i8, i8>;

/// CircleF4E3: Limited precision with small range complex floating-point type
/// - Fraction: 16-bit (2⁴) provides ~4.5 decimal digits precision
/// - Exponent: 8-bit (2³) supports values up to ~10^±38.5
pub type CircleF4E3 = Circle<i16, i8>;

/// CircleF5E3: Standard precision with small range complex floating-point type
/// - Fraction: 32-bit (2⁵) provides ~9.3 decimal digits precision
/// - Exponent: 8-bit (2³) supports values up to ~10^±38.5
pub type CircleF5E3 = Circle<i32, i8>;

/// CircleF6E3: High precision with small range complex floating-point type
/// - Fraction: 64-bit (2⁶) provides ~18.9 decimal digits precision
/// - Exponent: 8-bit (2³) supports values up to ~10^±38.5
pub type CircleF6E3 = Circle<i64, i8>;

/// CircleF7E3: Ultra-high precision with small range complex floating-point type
/// - Fraction: 128-bit (2⁷) provides ~38.2 decimal digits precision
/// - Exponent: 8-bit (2³) supports values up to ~10^±38.5
pub type CircleF7E3 = Circle<i128, i8>;

/// CircleF3E4: Minimal precision with medium range complex floating-point type
/// - Fraction: 8-bit (2³) provides ~2.1 decimal digits precision
/// - Exponent: 16-bit (2⁴) supports values up to ~10^±9860
pub type CircleF3E4 = Circle<i8, i16>;

/// CircleF4E4: Limited precision and medium range complex floating-point type
/// - Fraction: 16-bit (2⁴) provides ~4.5 decimal digits precision
/// - Exponent: 16-bit (2⁴) supports values up to ~10^±9860
pub type CircleF4E4 = Circle<i16, i16>;

/// CircleF5E4: Standard precision with medium range complex floating-point type
/// - Fraction: 32-bit (2⁵) provides ~9.3 decimal digits precision
/// - Exponent: 16-bit (2⁴) supports values up to ~10^±9860
pub type CircleF5E4 = Circle<i32, i16>;

/// CircleF6E4: High precision with medium range complex floating-point type
/// - Fraction: 64-bit (2⁶) provides ~18.9 decimal digits precision
/// - Exponent: 16-bit (2⁴) supports values up to ~10^±9860
pub type CircleF6E4 = Circle<i64, i16>;

/// CircleF7E4: Ultra-high precision with medium range complex floating-point type
/// - Fraction: 128-bit (2⁷) provides ~38.2 decimal digits precision
/// - Exponent: 16-bit (2⁴) supports values up to ~10^±9860
pub type CircleF7E4 = Circle<i128, i16>;

/// CircleF3E5: Minimal precision with large range complex floating-point type
/// - Fraction: 8-bit (2³) provides ~2.1 decimal digits precision
/// - Exponent: 32-bit (2⁵) supports values up to ~10^(10^8.81)
pub type CircleF3E5 = Circle<i8, i32>;

/// CircleF4E5: Limited precision with large range complex floating-point type
/// - Fraction: 16-bit (2⁴) provides ~4.5 decimal digits precision
/// - Exponent: 32-bit (2⁵) supports values up to ~10^(10^8.81)
pub type CircleF4E5 = Circle<i16, i32>;

/// CircleF5E5: Standard precision with large range complex floating-point type
/// - Fraction: 32-bit (2⁵) provides ~9.3 decimal digits precision
/// - Exponent: 32-bit (2⁵) supports values up to ~10^(10^8.81)
pub type CircleF5E5 = Circle<i32, i32>;

/// CircleF6E5: High precision with large range complex floating-point type
/// - Fraction: 64-bit (2⁶) provides ~18.9 decimal digits precision
/// - Exponent: 32-bit (2⁵) supports values up to ~10^(10^8.81)
pub type CircleF6E5 = Circle<i64, i32>;

/// CircleF7E5: Ultra-high precision with large range complex floating-point type
/// - Fraction: 128-bit (2⁷) provides ~38.2 decimal digits precision
/// - Exponent: 32-bit (2⁵) supports values up to ~10^(10^8.81)
pub type CircleF7E5 = Circle<i128, i32>;

/// CircleF3E6: Minimal precision with huge range complex floating-point type
/// - Fraction: 8-bit (2³) provides ~2.1 decimal digits precision
/// - Exponent: 64-bit (2⁶) supports values up to ~10^(10^18.4)
pub type CircleF3E6 = Circle<i8, i64>;

/// CircleF4E6: Limited precision with huge range complex floating-point type
/// - Fraction: 16-bit (2⁴) provides ~4.5 decimal digits precision
/// - Exponent: 64-bit (2⁶) supports values up to ~10^(10^18.4)
pub type CircleF4E6 = Circle<i16, i64>;

/// CircleF5E6: Standard precision with huge range complex floating-point type
/// - Fraction: 32-bit (2⁵) provides ~9.3 decimal digits precision
/// - Exponent: 64-bit (2⁶) supports values up to ~10^(10^18.4)
pub type CircleF5E6 = Circle<i32, i64>;

/// CircleF6E6: High precision with huge range complex floating-point type
/// - Fraction: 64-bit (2⁶) provides ~18.9 decimal digits precision
/// - Exponent: 64-bit (2⁶) supports values up to ~10^(10^18.4)
pub type CircleF6E6 = Circle<i64, i64>;

/// CircleF7E6: Ultra-high precision with huge range complex floating-point type
/// - Fraction: 128-bit (2⁷) provides ~38.2 decimal digits precision
/// - Exponent: 64-bit (2⁶) supports values up to ~10^(10^18.4)
pub type CircleF7E6 = Circle<i128, i64>;

/// CircleF3E7: Minimal precision with ridiculous range complex floating-point type
/// - Fraction: 8-bit (2³) provides ~2.1 decimal digits precision
/// - Exponent: 128-bit (2⁷) supports values up to ~10^(10^37.7)
pub type CircleF3E7 = Circle<i8, i128>;

/// CircleF4E7: Limited precision with ridiculous range complex floating-point type
/// - Fraction: 16-bit (2⁴) provides ~4.5 decimal digits precision
/// - Exponent: 128-bit (2⁷) supports values up to ~10^(10^37.7)
pub type CircleF4E7 = Circle<i16, i128>;

/// CircleF5E7: Standard precision with ridiculous range complex floating-point type
/// - Fraction: 32-bit (2⁵) provides ~9.3 decimal digits precision
/// - Exponent: 128-bit (2⁷) supports values up to ~10^(10^37.7)
pub type CircleF5E7 = Circle<i32, i128>;

/// CircleF6E7: High precision with ridiculous range complex floating-point type
/// - Fraction: 64-bit (2⁶) provides ~18.9 decimal digits precision
/// - Exponent: 128-bit (2⁷) supports values up to ~10^(10^37.7)
pub type CircleF6E7 = Circle<i64, i128>;

/// CircleF7E7: Ultra-high precision and ridiculous range complex floating-point type
/// - Fraction: 128-bit (2⁷) provides ~38.2 decimal digits precision
/// - Exponent: 128-bit (2⁷) supports values up to ~10^(10^37.7)
pub type CircleF7E7 = Circle<i128, i128>;

// ───────────────────────────── Limb rungs: fractions above 128 bits ─────────────────────────────
// They pair with E4 and up: an exponent has to be able to count its own fraction's bits, and 256 does not fit an i8.
use crate::core::int::{F8, F9, FA, FB, FC};

/// CircleF8E4: limb rung 8
/// - Fraction: 256-bit (marker 8) provides ~76.7 decimal digits precision
/// - Exponent: 16-bit (2⁴) supports values up to ~10^±9864
pub type CircleF8E4 = Circle<F8, i16>;

/// CircleF8E5: limb rung 8
/// - Fraction: 256-bit (marker 8) provides ~76.7 decimal digits precision
/// - Exponent: 32-bit (2⁵) supports values up to ~10^±(10^8.81)
pub type CircleF8E5 = Circle<F8, i32>;

/// CircleF8E6: limb rung 8
/// - Fraction: 256-bit (marker 8) provides ~76.7 decimal digits precision
/// - Exponent: 64-bit (2⁶) supports values up to ~10^±(10^18.4)
pub type CircleF8E6 = Circle<F8, i64>;

/// CircleF8E7: limb rung 8
/// - Fraction: 256-bit (marker 8) provides ~76.7 decimal digits precision
/// - Exponent: 128-bit (2⁷) supports values up to ~10^±(10^37.7)
pub type CircleF8E7 = Circle<F8, i128>;

/// CircleF9E4: limb rung 9
/// - Fraction: 512-bit (marker 9) provides ~153.8 decimal digits precision
/// - Exponent: 16-bit (2⁴) supports values up to ~10^±9864
pub type CircleF9E4 = Circle<F9, i16>;

/// CircleF9E5: limb rung 9
/// - Fraction: 512-bit (marker 9) provides ~153.8 decimal digits precision
/// - Exponent: 32-bit (2⁵) supports values up to ~10^±(10^8.81)
pub type CircleF9E5 = Circle<F9, i32>;

/// CircleF9E6: limb rung 9
/// - Fraction: 512-bit (marker 9) provides ~153.8 decimal digits precision
/// - Exponent: 64-bit (2⁶) supports values up to ~10^±(10^18.4)
pub type CircleF9E6 = Circle<F9, i64>;

/// CircleF9E7: limb rung 9
/// - Fraction: 512-bit (marker 9) provides ~153.8 decimal digits precision
/// - Exponent: 128-bit (2⁷) supports values up to ~10^±(10^37.7)
pub type CircleF9E7 = Circle<F9, i128>;

/// CircleFAE4: limb rung A
/// - Fraction: 1024-bit (marker A) provides ~307.9 decimal digits precision
/// - Exponent: 16-bit (2⁴) supports values up to ~10^±9864
pub type CircleFAE4 = Circle<FA, i16>;

/// CircleFAE5: limb rung A
/// - Fraction: 1024-bit (marker A) provides ~307.9 decimal digits precision
/// - Exponent: 32-bit (2⁵) supports values up to ~10^±(10^8.81)
pub type CircleFAE5 = Circle<FA, i32>;

/// CircleFAE6: limb rung A
/// - Fraction: 1024-bit (marker A) provides ~307.9 decimal digits precision
/// - Exponent: 64-bit (2⁶) supports values up to ~10^±(10^18.4)
pub type CircleFAE6 = Circle<FA, i64>;

/// CircleFAE7: limb rung A
/// - Fraction: 1024-bit (marker A) provides ~307.9 decimal digits precision
/// - Exponent: 128-bit (2⁷) supports values up to ~10^±(10^37.7)
pub type CircleFAE7 = Circle<FA, i128>;

/// CircleFBE4: limb rung B
/// - Fraction: 2048-bit (marker B) provides ~616.2 decimal digits precision
/// - Exponent: 16-bit (2⁴) supports values up to ~10^±9864
pub type CircleFBE4 = Circle<FB, i16>;

/// CircleFBE5: limb rung B
/// - Fraction: 2048-bit (marker B) provides ~616.2 decimal digits precision
/// - Exponent: 32-bit (2⁵) supports values up to ~10^±(10^8.81)
pub type CircleFBE5 = Circle<FB, i32>;

/// CircleFBE6: limb rung B
/// - Fraction: 2048-bit (marker B) provides ~616.2 decimal digits precision
/// - Exponent: 64-bit (2⁶) supports values up to ~10^±(10^18.4)
pub type CircleFBE6 = Circle<FB, i64>;

/// CircleFBE7: limb rung B
/// - Fraction: 2048-bit (marker B) provides ~616.2 decimal digits precision
/// - Exponent: 128-bit (2⁷) supports values up to ~10^±(10^37.7)
pub type CircleFBE7 = Circle<FB, i128>;

/// CircleFCE4: limb rung C
/// - Fraction: 4096-bit (marker C) provides ~1232.7 decimal digits precision
/// - Exponent: 16-bit (2⁴) supports values up to ~10^±9864
pub type CircleFCE4 = Circle<FC, i16>;

/// CircleFCE5: limb rung C
/// - Fraction: 4096-bit (marker C) provides ~1232.7 decimal digits precision
/// - Exponent: 32-bit (2⁵) supports values up to ~10^±(10^8.81)
pub type CircleFCE5 = Circle<FC, i32>;

/// CircleFCE6: limb rung C
/// - Fraction: 4096-bit (marker C) provides ~1232.7 decimal digits precision
/// - Exponent: 64-bit (2⁶) supports values up to ~10^±(10^18.4)
pub type CircleFCE6 = Circle<FC, i64>;

/// CircleFCE7: limb rung C
/// - Fraction: 4096-bit (marker C) provides ~1232.7 decimal digits precision
/// - Exponent: 128-bit (2⁷) supports values up to ~10^±(10^37.7)
pub type CircleFCE7 = Circle<FC, i128>;
