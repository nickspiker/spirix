//! The constant-time kernels against the variable-time ones: identical bits for every class of operand.
//!
//! F3E3 is swept exhaustively in the fraction (all 256 patterns, so every class and every undefined code) across the exponents at the cycle's ends and middle. The wider rungs are sampled, weighted toward the patterns where the paths diverge: unit fractions, equal and adjacent exponents, the ambiguous exponent, the ends of the range.

use spirix::*;

/// xorshift64*: a fixed stream, so a failure reproduces.
struct Stream(u64);
impl Stream {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545F4914F6CDD1D)
    }
    fn wide(&mut self) -> u128 {
        (self.next() as u128) << 64 | self.next() as u128
    }
}

macro_rules! check_pair {
    ($a:expr, $b:expr) => {{
        let (a, b) = ($a, $b);
        let pairs = [
            ("add", a.scalar_add_scalar_vt(&b), a.scalar_add_scalar_ct(&b)),
            ("subtract", a.scalar_subtract_scalar_vt(&b), a.scalar_subtract_scalar_ct(&b)),
            ("multiply", a.scalar_multiply_scalar_vt(&b), a.scalar_multiply_scalar_ct(&b)),
            ("divide", a.scalar_divide_scalar_vt(&b), a.scalar_divide_scalar_ct(&b)),
        ];
        assert!(
            a.compare_vt(&b) == a.compare_ct(&b),
            "compare: a = ({:#x}, {:#x}), b = ({:#x}, {:#x}): vt = {:?}, ct = {:?}",
            a.fraction, a.exponent, b.fraction, b.exponent, a.compare_vt(&b), a.compare_ct(&b)
        );
        for (name, vt, ct) in pairs {
            assert!(
                vt.fraction == ct.fraction && vt.exponent == ct.exponent,
                "{name}: a = ({:#x}, {:#x}), b = ({:#x}, {:#x}): vt = ({:#x}, {:#x}), ct = ({:#x}, {:#x})",
                a.fraction, a.exponent, b.fraction, b.exponent, vt.fraction, vt.exponent, ct.fraction, ct.exponent
            );
        }
    }};
}

// The integer conversions have no separate variable-time entry point: the public conversion is the variable-time one when the feature is off, which is the build that makes this a comparison of the two kernels.
macro_rules! check_to_integers {
    ($a:expr, $($t:ty),*) => {{
        let a = $a;
        $(
            let public: $t = a.into();
            let ct: $t = a.ct_to_integer();
            assert!(
                public == ct,
                "to {}: a = ({:#x}, {:#x}): public = {:#x}, ct = {:#x}",
                stringify!($t), a.fraction, a.exponent, public, ct
            );
        )*
    }};
}

macro_rules! check_one {
    ($a:expr) => {{
        let a = $a;
        check_to_integers!(a, i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize);
        let mut negated_vt = a;
        negated_vt.scalar_negate_vt();
        let mut negated_ct = a;
        negated_ct.scalar_negate_ct();
        let singles = [
            ("negate", negated_vt, negated_ct),
            ("square", a.square_vt(), a.square_ct()),
            ("sqrt", a.sqrt_vt(), a.sqrt_ct()),
            ("floor", a.floor_vt(), a.floor_ct()),
            ("ceil", a.ceil_vt(), a.ceil_ct()),
            ("round", a.round_vt(), a.round_ct()),
        ];
        for (name, vt, ct) in singles {
            assert!(
                vt.fraction == ct.fraction && vt.exponent == ct.exponent,
                "{name}: a = ({:#x}, {:#x}): vt = ({:#x}, {:#x}), ct = ({:#x}, {:#x})",
                a.fraction, a.exponent, vt.fraction, vt.exponent, ct.fraction, ct.exponent
            );
        }
    }};
}

#[test]
fn f3e3_single_operand_exhaustive() {
    for fraction in i8::MIN..=i8::MAX {
        for exponent in i8::MIN..=i8::MAX {
            check_one!(ScalarF3E3 { fraction, exponent });
        }
    }
}

#[test]
fn f3e3_pairs_every_fraction() {
    // The ambiguous exponent, both ends of the cycle, and the unit binades in its middle.
    let exponents: [i8; 14] = [0, 1, 2, 3, 9, 119, 126, 127, -128, -127, -120, -3, -2, -1];
    for fa in i8::MIN..=i8::MAX {
        for ea in exponents {
            let a = ScalarF3E3 { fraction: fa, exponent: ea };
            for fb in i8::MIN..=i8::MAX {
                for eb in exponents {
                    check_pair!(a, ScalarF3E3 { fraction: fb, exponent: eb });
                }
            }
        }
    }
}

#[test]
fn f3e3_pairs_every_exponent() {
    // Every exponent pair, over the fractions at the class and binade boundaries.
    let fractions: [i8; 16] = [0, 1, 0x1F, 0x20, 0x3F, 0x40, 0x55, 0x7F, -128, -127, -86, -65, -64, -33, -32, -1];
    for ea in i8::MIN..=i8::MAX {
        for eb in i8::MIN..=i8::MAX {
            for fa in fractions {
                for fb in fractions {
                    check_pair!(
                        ScalarF3E3 { fraction: fa, exponent: ea },
                        ScalarF3E3 { fraction: fb, exponent: eb }
                    );
                }
            }
        }
    }
}

macro_rules! sampled {
    ($name:ident, $f:ty, $e:ty, $rounds:expr) => {
        #[test]
        fn $name() {
            const FB: u32 = <$f>::BITS;
            let mut stream = Stream(0x9E3779B97F4A7C15 ^ (FB as u64) << 8 ^ <$e>::BITS as u64);
            let fraction = |stream: &mut Stream| -> $f {
                let raw = stream.wide() as $f;
                match stream.next() % 12 {
                    // Units and class boundaries.
                    0 => 0,
                    1 => <$f>::MIN,
                    2 => <$f>::MIN >> 1,
                    3 => -(<$f>::MIN >> 1),
                    4 => -(<$f>::MIN >> 2),
                    5 => -1,
                    // One low bit set or clear beside a boundary: the last place of a rounding.
                    6 => (<$f>::MIN) | (raw & 3),
                    7 => raw & 3,
                    8 => !(raw & 3),
                    _ => raw,
                }
            };
            let exponent = |stream: &mut Stream, near: $e| -> $e {
                let raw = stream.wide() as $e;
                match stream.next() % 10 {
                    0 => 0,
                    1 => 1,
                    2 => -1,
                    3 => <$e>::MIN,
                    4 => near,
                    // Within a fraction's width of the other operand, where alignment matters.
                    5 | 6 => near.wrapping_add((raw % (FB as $e).wrapping_mul(2).max(4))),
                    7 => raw % 4,
                    _ => raw,
                }
            };
            // An ambiguous exponent over a uniform prefix is Zero or Infinity; nothing produces the patterns between.
            let canonical = |fraction: $f, exponent: $e| -> Scalar<$f, $e> {
                let prefix = (fraction >> (FB - 8)) as i8;
                let fraction = if exponent == 0 && (prefix == 0 || prefix == -1) {
                    prefix as $f
                } else {
                    fraction
                };
                Scalar::<$f, $e> { fraction, exponent }
            };
            for _ in 0..$rounds {
                let ea = exponent(&mut stream, <$e>::MIN);
                let eb = exponent(&mut stream, ea);
                let a = canonical(fraction(&mut stream), ea);
                let b = canonical(fraction(&mut stream), eb);
                check_pair!(a, b);
                check_one!(a);
            }
        }
    };
}

sampled!(f4e3_sampled, i16, i8, 1 << 21);
sampled!(f3e4_sampled, i8, i16, 1 << 21);
sampled!(f5e3_sampled, i32, i8, 1 << 21);
sampled!(f5e5_sampled, i32, i32, 1 << 21);
sampled!(f6e4_sampled, i64, i16, 1 << 22);
sampled!(f6e6_sampled, i64, i64, 1 << 21);
sampled!(f4e6_sampled, i16, i64, 1 << 20);
sampled!(f6e3_sampled, i64, i8, 1 << 21);

macro_rules! check_from_signed {
    ($value:expr, $i:ty, $($f:ty, $e:ty);*) => {{
        let value: $i = $value;
        $(
            let public = Scalar::<$f, $e>::from(value);
            let wide = value as i128;
            let ct = Scalar::<$f, $e>::ct_from_integer(wide.unsigned_abs(), value < 0, value == <$i>::MIN, <$i>::BITS as isize);
            assert!(
                public.fraction == ct.fraction && public.exponent == ct.exponent,
                "from {} {:#x} to F{}E{}: public = ({:#x}, {:#x}), ct = ({:#x}, {:#x})",
                stringify!($i), value, <$f>::BITS, <$e>::BITS, public.fraction, public.exponent, ct.fraction, ct.exponent
            );
        )*
    }};
}

macro_rules! check_from_unsigned {
    ($value:expr, $u:ty, $($f:ty, $e:ty);*) => {{
        let value: $u = $value;
        $(
            let public = Scalar::<$f, $e>::from(value);
            let ct = Scalar::<$f, $e>::ct_from_integer(value as u128, false, false, <$u>::BITS as isize);
            assert!(
                public.fraction == ct.fraction && public.exponent == ct.exponent,
                "from {} {:#x} to F{}E{}: public = ({:#x}, {:#x}), ct = ({:#x}, {:#x})",
                stringify!($u), value, <$f>::BITS, <$e>::BITS, public.fraction, public.exponent, ct.fraction, ct.exponent
            );
        )*
    }};
}

#[test]
fn from_integers_narrow_exhaustive() {
    for value in i16::MIN..=i16::MAX {
        check_from_signed!(value, i16, i8, i8; i16, i8; i32, i8; i64, i16; i8, i16; i64, i64);
        check_from_unsigned!(value as u16, u16, i8, i8; i16, i8; i32, i8; i64, i16; i8, i16; i64, i64);
    }
    for value in i8::MIN..=i8::MAX {
        check_from_signed!(value, i8, i8, i8; i16, i8; i32, i8; i64, i16; i8, i16; i64, i64);
        check_from_unsigned!(value as u8, u8, i8, i8; i16, i8; i32, i8; i64, i16; i8, i16; i64, i64);
    }
}

#[test]
fn from_integers_wide_sampled() {
    let mut stream = Stream(0xD1B54A32D192ED03);
    for _ in 0..(1 << 20) {
        // Every length of leading run, with the low bits random, all ones or all zeros: the powers of two and their neighbours on both sides.
        let raw = stream.wide();
        let length = (stream.next() % 129) as u32;
        let top = if length == 128 { 0 } else { u128::MAX >> length };
        let value = match stream.next() % 4 {
            0 => raw & top,
            1 => top,
            2 => top ^ (top >> 1),
            _ => (top ^ (top >> 1)).wrapping_add(raw & 3).wrapping_sub(1),
        };
        check_from_unsigned!(value, u128, i8, i8; i16, i8; i32, i8; i64, i16; i8, i16; i64, i64; i32, i32);
        check_from_unsigned!(value as u64, u64, i8, i8; i16, i8; i32, i8; i64, i16; i8, i16; i64, i64; i32, i32);
        check_from_unsigned!(value as u32, u32, i8, i8; i16, i8; i32, i8; i64, i16; i8, i16; i64, i64; i32, i32);
        check_from_unsigned!(value as usize, usize, i8, i8; i64, i16);
        for signed in [value as i128, (value as i128).wrapping_neg(), !(value as i128)] {
            check_from_signed!(signed, i128, i8, i8; i16, i8; i32, i8; i64, i16; i8, i16; i64, i64; i32, i32);
            check_from_signed!(signed as i64, i64, i8, i8; i16, i8; i32, i8; i64, i16; i8, i16; i64, i64; i32, i32);
            check_from_signed!(signed as i32, i32, i8, i8; i16, i8; i32, i8; i64, i16; i8, i16; i64, i64; i32, i32);
            check_from_signed!(signed as isize, isize, i8, i8; i64, i16);
        }
    }
    for value in [i128::MIN, i128::MAX, 0, 1, -1] {
        check_from_signed!(value, i128, i8, i8; i16, i8; i32, i8; i64, i16; i8, i16; i64, i64; i32, i32);
        check_from_signed!(value as i64, i64, i8, i8; i64, i16);
    }
    check_from_signed!(i64::MIN, i64, i8, i8; i16, i8; i32, i8; i64, i16; i8, i16; i64, i64; i32, i32);
    check_from_signed!(i32::MIN, i32, i8, i8; i16, i8; i32, i8; i64, i16; i8, i16; i64, i64; i32, i32);
}

macro_rules! check_circles {
    ($a:expr, $b:expr) => {{
        let (a, b) = ($a, $b);
        let mut negated_vt = a;
        negated_vt.circle_negate_vt();
        let mut negated_ct = a;
        negated_ct.circle_negate_ct();
        let results = [
            ("negate", negated_vt, negated_ct),
            ("add", a.circle_add_circle_vt(&b), a.circle_add_circle_ct(&b)),
            ("subtract", a.circle_subtract_circle_vt(&b), a.circle_subtract_circle_ct(&b)),
            ("multiply", a.circle_multiply_circle_vt(&b), a.circle_multiply_circle_ct(&b)),
            ("divide", a.circle_divide_circle_vt(&b), a.circle_divide_circle_ct(&b)),
        ];
        for (name, vt, ct) in results {
            assert!(
                vt.real == ct.real && vt.imaginary == ct.imaginary && vt.exponent == ct.exponent,
                "circle {name}: a = ({:#x}, {:#x}, {:#x}), b = ({:#x}, {:#x}, {:#x}): vt = ({:#x}, {:#x}, {:#x}), ct = ({:#x}, {:#x}, {:#x})",
                a.real, a.imaginary, a.exponent, b.real, b.imaginary, b.exponent,
                vt.real, vt.imaginary, vt.exponent, ct.real, ct.imaginary, ct.exponent
            );
        }
    }};
}

macro_rules! sampled_circles {
    ($name:ident, $f:ty, $e:ty, $rounds:expr) => {
        #[test]
        fn $name() {
            const FB: u32 = <$f>::BITS;
            let mut stream = Stream(0xA0761D6478BD642F ^ (FB as u64) << 8 ^ <$e>::BITS as u64);
            let component = |stream: &mut Stream| -> $f {
                let raw = stream.wide() as $f;
                match stream.next() % 12 {
                    0 => 0,
                    1 => <$f>::MIN,
                    2 => <$f>::MIN >> 1,
                    3 => -(<$f>::MIN >> 1),
                    4 => -(<$f>::MIN >> 2),
                    5 => -1,
                    // A short component beside a full one: the pair is normalized by the larger.
                    6 => raw >> (stream.next() % FB as u64) as u32,
                    7 => (<$f>::MIN) | (raw & 3),
                    8 => (<$f>::MAX) ^ (raw & 3),
                    _ => raw,
                }
            };
            // A normal Circle is held canonical: its larger component fills the fraction. (The kernels' answers for a normal exponent over a short pair agree as well, but nothing produces one.)
            let circle = |stream: &mut Stream, exponent: $e| -> Circle<$f, $e> {
                let (mut real, mut imaginary) = (component(stream), component(stream));
                if exponent != 0 {
                    let run = |x: $f| x.leading_zeros().max(x.leading_ones());
                    let lead = run(real).min(run(imaginary));
                    if lead == FB {
                        real = -(<$f>::MIN >> 1);
                    } else if lead > 1 {
                        real <<= lead - 1;
                        imaginary <<= lead - 1;
                    }
                }
                Circle::<$f, $e> { real, imaginary, exponent }
            };
            let exponent = |stream: &mut Stream, near: $e| -> $e {
                let raw = stream.wide() as $e;
                match stream.next() % 10 {
                    0 => 0,
                    1 => 1,
                    2 => -1,
                    3 => <$e>::MIN,
                    4 => near,
                    5 | 6 => near.wrapping_add((raw % (FB as $e).wrapping_mul(2).max(4))),
                    7 => raw % 4,
                    _ => raw,
                }
            };
            for _ in 0..$rounds {
                let ea = exponent(&mut stream, <$e>::MIN);
                let eb = exponent(&mut stream, ea);
                let a = circle(&mut stream, ea);
                let b = circle(&mut stream, eb);
                check_circles!(a, b);
            }
        }
    };
}

sampled_circles!(circle_f3e3_sampled, i8, i8, 1 << 24);
sampled_circles!(circle_f4e3_sampled, i16, i8, 1 << 21);
sampled_circles!(circle_f3e4_sampled, i8, i16, 1 << 21);
sampled_circles!(circle_f5e3_sampled, i32, i8, 1 << 21);
sampled_circles!(circle_f5e5_sampled, i32, i32, 1 << 21);
sampled_circles!(circle_f6e4_sampled, i64, i16, 1 << 22);
sampled_circles!(circle_f6e6_sampled, i64, i64, 1 << 21);
