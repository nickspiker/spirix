//! The limb rungs: fractions above 128 bits (F8 = 256 bits thru FC = 4096 bits).
//!
//! No primitive and no IEEE type can answer for these widths, so each rung answers to the rung below it. A value of rung N lifts exactly into rung N+1 (the extra bits are zeros), and Spirix floors, so an operation done one rung up and narrowed back must give the bits the narrow rung computed itself: a floor of a floor is the floor. The chain starts at F7, whose arithmetic the rest of the suite checks against IEEE and exhaustive references.
//!
//! The transcendental constants are checked two independent ways: against the hand-entered constants of the primitive rungs (the top bits must be the same bits), and against Spirix's own exp / ln / atan / sqrt at each width (MPFR wrote the tables; the arithmetic has never seen them).

use spirix::*;

/// xorshift64*: fixed seed, so a failure is the same failure on every run.
struct Stream(u64);
impl Stream {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545F4914F6CDD1D)
    }
}

/// A fraction of random bits. Every bit pattern is a valid normal fraction (N0 has no stored sign bit), so random bits are random normal values.
trait RandomBits {
    fn random_bits(s: &mut Stream) -> Self;
}
impl RandomBits for i64 {
    fn random_bits(s: &mut Stream) -> Self {
        s.next() as i64
    }
}
impl RandomBits for i128 {
    fn random_bits(s: &mut Stream) -> Self {
        (s.next() as i128) << 64 | s.next() as i128
    }
}
impl<const L: usize> RandomBits for Int<L> {
    fn random_bits(s: &mut Stream) -> Self {
        Int(std::array::from_fn(|_| s.next()))
    }
}

/// A random normal Scalar with logical exponent in -40..=40. The spread stays below every fraction width under test; `sums_floor_at_every_gap` covers the gaps past it.
macro_rules! random_normal {
    ($f:ty, $s:expr) => {
        Scalar::<$f, i64> {
            fraction: <$f>::random_bits($s),
            exponent: i64::MIN ^ (($s.next() % 81) as i64 - 40),
        }
    };
}

/// Runs each operation at `$narrow` and one rung up at `$wide`, and compares the narrowed wide result with the narrow one, bit for bit.
macro_rules! rung_against_the_rung_above {
    ($name:ident, $narrow:ty, $wide:ty, $rounds:expr) => {
        #[test]
        fn $name() {
            type N = Scalar<$narrow, i64>;
            type W = Scalar<$wide, i64>;
            let mut s = Stream(0x9E3779B97F4A7C15);
            for round in 0..$rounds {
                let a: N = random_normal!($narrow, &mut s);
                let b: N = random_normal!($narrow, &mut s);
                let (wa, wb) = (W::from(&a), W::from(&b));
                // Lifting is exact: narrowing it back is the identity.
                assert!(same(&N::from(&wa), &a), "round {round}: lift then narrow changed {a:?}");

                let exact: [(&str, N, N); 5] = [
                    ("add", a + b, N::from(&(wa + wb))),
                    ("sub", a - b, N::from(&(wa - wb))),
                    ("mul", a * b, N::from(&(wa * wb))),
                    ("square", a.square(), N::from(&wa.square())),
                    ("sqrt", a.magnitude().sqrt(), N::from(&wa.magnitude().sqrt())),
                ];
                for (op, narrow, wide) in exact.iter() {
                    assert!(
                        same(narrow, wide),
                        "round {round}: {op} of {a:?} and {b:?}: narrow rung gave {narrow:?}, rung above floors to {wide:?}"
                    );
                }

                // Division lands on the floor or one unit below it, at every width (the primitive rungs do the same against each other). It is never above.
                let narrow = a / b;
                let wide = N::from(&(wa / wb));
                assert_eq!(narrow.exponent, wide.exponent, "round {round}: div binade");
                let below = Integer::wrapping_sub(&wide.fraction, &narrow.fraction);
                assert!(
                    below == <$narrow as ZeroOne>::ZERO || below == <$narrow as ZeroOne>::ONE,
                    "round {round}: div of {a:?} by {b:?}: narrow rung gave {narrow:?}, rung above floors to {wide:?}"
                );
            }
        }
    };
}

/// Zero and one of a fraction type, for the division tolerance above.
trait ZeroOne {
    const ZERO: Self;
    const ONE: Self;
}
impl ZeroOne for i128 {
    const ZERO: Self = 0;
    const ONE: Self = 1;
}
impl<const L: usize> ZeroOne for Int<L> {
    const ZERO: Self = Int::<L>::ZERO;
    const ONE: Self = Int::<L>::low(1);
}

fn same<F: Integer, E: Integer>(a: &Scalar<F, E>, b: &Scalar<F, E>) -> bool {
    a.fraction == b.fraction && a.exponent == b.exponent
}

rung_against_the_rung_above!(f7_agrees_with_f8, i128, F8, 1 << 13);
rung_against_the_rung_above!(f8_agrees_with_f9, F8, F9, 1 << 12);
rung_against_the_rung_above!(f9_agrees_with_fa, F9, FA, 1 << 10);
rung_against_the_rung_above!(fa_agrees_with_fb, FA, FB, 1 << 8);
rung_against_the_rung_above!(fb_agrees_with_fc, FB, FC, 1 << 6);

/// Every constant of a limb rung, narrowed to 64 bits, is the 64-bit constant the primitive rung wrote from its own literal. That covers the negative constants too: both sides floor.
///
/// The positive transcendentals are also held to F7's full 128 bits. (F7's negative constants are the exact negation of its floored literal, having no bits below the cut to floor with, so they are left to the F6 check.)
fn constants_match_the_primitive_rungs<F: Integer>()
where
    Scalar<F, i64>: ScalarConstants,
{
    macro_rules! narrow_to {
        ($target:ty: $($c:ident),*) => {$(
            assert!(
                same(&<$target>::from(&<Scalar<F, i64> as ScalarConstants>::$c), &<$target>::$c),
                concat!(stringify!($c), " narrowed to ", stringify!($target), " is not that rung's constant")
            );
        )*};
    }
    narrow_to!(ScalarF6E6:
        ZERO, ONE, NEG_ONE, TWO, HALF, PI, NEG_PI, TAU, NEG_TAU, TWO_PI, HALF_PI, NEG_HALF_PI,
        THIRD_PI, FOURTH_PI, NEG_FOURTH_PI, SIXTH_PI, EIGHTH_PI, ONE_OVER_PI, TWO_OVER_PI,
        SQRT_PI, ONE_OVER_SQRT_PI, TWO_OVER_SQRT_PI, ONE_OVER_SQRT_TAU, E, LN_TWO, LB_E,
        SQRT_TWO, ONE_OVER_SQRT_TWO, SQRT_THREE, ONE_OVER_SQRT_THREE, EULER_GAMMA, PHI, CATALAN
    );
    narrow_to!(ScalarF7E6:
        PI, TAU, HALF_PI, THIRD_PI, FOURTH_PI, SIXTH_PI, EIGHTH_PI, ONE_OVER_PI, TWO_OVER_PI,
        SQRT_PI, ONE_OVER_SQRT_PI, TWO_OVER_SQRT_PI, ONE_OVER_SQRT_TAU, E, LN_TWO, LB_E,
        SQRT_TWO, ONE_OVER_SQRT_TWO, SQRT_THREE, ONE_OVER_SQRT_THREE, EULER_GAMMA, PHI, CATALAN
    );
}

#[test]
fn constants_are_the_primitive_constants_extended() {
    constants_match_the_primitive_rungs::<F8>();
    constants_match_the_primitive_rungs::<F9>();
    constants_match_the_primitive_rungs::<FA>();
    constants_match_the_primitive_rungs::<FB>();
    constants_match_the_primitive_rungs::<FC>();
}

/// The tables against the arithmetic. Each constant is recomputed by Spirix's own routine at the rung's width and must agree with the table to within `slack` units in the last place: the routines are iterative and floor at every step, so their last few bits are not the table's correctly floored ones.
macro_rules! constants_agree_with_the_arithmetic {
    ($name:ident, $t:ty, $slack_bits:expr) => {
        #[test]
        fn $name() {
            type T = $t;
            let bits = (std::mem::size_of::<T>() - std::mem::size_of::<i64>()) as i64 * 8;
            // 2^-(bits - slack_bits): the largest difference allowed, for values of magnitude around one.
            let tolerance = T { fraction: T::ONE.fraction, exponent: i64::MIN ^ -(bits - $slack_bits) };
            let close = |what: &str, computed: T, table: T| {
                let difference = (computed - table).magnitude();
                assert!(difference < tolerance, "{what}: computed {computed} vs table {table}");
            };
            close("sqrt(2)", T::TWO.sqrt(), T::SQRT_TWO);
            close("sqrt(3)", T::from(3).sqrt(), T::SQRT_THREE);
            close("exp(1)", T::ONE.exp(), T::E);
            close("ln(2)", T::TWO.ln(), T::LN_TWO);
            close("4 atan(1)", T::ONE.atan() * 4i32, T::PI);
            close("sqrt(pi)^2", T::SQRT_PI.square(), T::PI);
            close("pi * (1/pi)", T::PI * T::ONE_OVER_PI, T::ONE);
            close("phi^2 - phi", T::PHI.square() - T::PHI, T::ONE);
            close("ln(2) * lb(e)", T::LN_TWO * T::LB_E, T::ONE);
        }
    };
}
constants_agree_with_the_arithmetic!(f8_constants_agree_with_the_arithmetic, ScalarF8E6, 8);
constants_agree_with_the_arithmetic!(f9_constants_agree_with_the_arithmetic, ScalarF9E6, 8);
constants_agree_with_the_arithmetic!(fa_constants_agree_with_the_arithmetic, ScalarFAE6, 8);

/// The limb rungs start at `E4`: an exponent has to be able to count its own fraction's bits. `F7E3` is the one pairing at that edge (128 bits over an 8-bit exponent), and its epsilons, at 2^-128 and below, are one binade under where the exponent stops. They are the vanished value of their sign, not a wrapped exponent.
#[test]
fn f7e3_epsilon_is_past_its_exponent() {
    type T = ScalarF7E3;
    assert!(T::POS_NORMAL_EPSILON.vanished() && T::POS_NORMAL_EPSILON.is_positive());
    assert!(T::NEG_NORMAL_EPSILON.vanished() && T::NEG_NORMAL_EPSILON.is_negative());
    assert!(CircleF7E3::NEG_NORMAL_EPSILON.vanished() && CircleF7E3::POS_NORMAL_EPSILON.is_normal());
    assert!(T::MAX_CONTIGUOUS.is_normal() && T::MIN_CONTIGUOUS.is_normal());
    // One exponent width up they are ordinary numbers, as on every limb rung.
    assert!(ScalarF7E4::POS_NORMAL_EPSILON.is_normal() && ScalarF7E4::NEG_NORMAL_EPSILON.is_normal());
    assert!(ScalarF8E4::POS_NORMAL_EPSILON.is_normal() && ScalarFCE4::NEG_NORMAL_EPSILON.is_normal() && ScalarFCE4::MAX_CONTIGUOUS.is_normal());
}

/// Classes on a limb rung at its narrowest exponent.
#[test]
fn classes_on_a_limb_rung() {
    type T = ScalarF8E4;

    assert!(T::ONE.is_normal() && T::ZERO.is_zero() && T::INFINITY.is_infinite());
    assert!((T::MAX * T::TWO).exploded());
    assert!((T::MIN * T::TWO).exploded() && (T::MIN * T::TWO).is_negative());
    assert!((T::MIN_POS / T::TWO).vanished());
    assert!((T::MAX * T::TWO * T::ZERO).is_zero());
    assert!((T::ONE / T::ZERO).is_infinite());
    assert!(((T::MAX * T::TWO) * (T::MIN_POS / T::TWO)).is_undefined());
    assert!((T::ZERO / T::ZERO).is_undefined());
    assert!(T::ONE + T::ONE == T::TWO);
    assert!(T::PI > T::from(3) && T::PI < T::from(4));
}

#[test]
fn conversions_to_and_from_primitives() {
    type T = ScalarF9E6;
    for v in [0i64, 1, -1, 42, -42, i64::MAX, i64::MIN, 1 << 40, -(1 << 40) + 7] {
        assert_eq!(T::from(v).to_i64(), v, "i64 {v}");
        assert_eq!(T::from(v as i128).to_i128(), v as i128, "i128 {v}");
    }
    for v in [0u64, 1, u64::MAX, 1 << 63] {
        assert_eq!(T::from(v).to_u64(), v, "u64 {v}");
    }
    // A 512-bit fraction holds every f64 exactly.
    for v in [0.0f64, 1.0, -1.0, 0.1, -123456.789e-30, f64::MAX, f64::MIN_POSITIVE, 4.9e-324] {
        assert_eq!(T::from(v).to_f64(), v, "f64 {v}");
    }
    // Saturation at the target's bounds, by sign.
    assert_eq!(T::MAX.to_i64(), i64::MAX);
    assert_eq!(T::MIN.to_i64(), i64::MIN);
    assert_eq!(T::MAX.to_u8(), u8::MAX);
    assert_eq!(T::from(-5).to_u64(), 0);
    assert_eq!((T::from(1) << 200i32).to_i128(), i128::MAX);
    // Floors.
    assert_eq!((T::from(7) / T::from(2)).to_i32(), 3);
    assert_eq!((T::from(-7) / T::from(2)).to_i32(), -4);
    // Across rungs: widening is exact, narrowing floors.
    let third = T::ONE / T::from(3);
    assert!(same(&T::from(&ScalarFAE6::from(&third)), &third));
    assert!(ScalarF8E6::from(&third) <= ScalarF8E6::ONE / ScalarF8E6::from(3));
}

#[test]
fn display_carries_the_full_precision() {
    // 77 significant digits is what 256 bits hold.
    let third = ScalarF8E6::ONE / ScalarF8E6::from(3);
    let text = format!("{third}");
    assert!(text.starts_with("+0.3333333333333333333333333333333333333333333333333333333333333333333333"), "{text}");
    assert_eq!(format!("{}", ScalarF8E6::from(42)), "+42");
    assert_eq!(
        format!("{}", ScalarF8E6::PI).get(..61),
        Some("+3.1415926535897932384626433832795028841971693993751058209749")
    );
    assert_eq!(format!("{}", ScalarF8E4::MAX * ScalarF8E4::TWO), "⦉+↑⦊");
}

#[test]
fn circles_on_a_limb_rung() {
    type C = CircleF8E6;
    type S = ScalarF8E6;
    let z = C::from((3, 4));
    let w = C::from((-2, 5));
    assert!(z.magnitude() == S::from(5));
    assert!(z * w == w * z);
    assert!(z * w == C::from((-26, 7)));
    assert!(z + w == C::from((1, 9)));
    assert!((z * w) / w == z || ((z * w) / w - z).magnitude() < S::POS_NORMAL_EPSILON * S::from(1 << 6));
    assert!(C::ONE.is_normal() && C::ZERO.is_zero() && C::INFINITY.is_infinite());
    assert!(C::POS_I * C::POS_I == C::NEG_ONE);
    // The Circle constants are the Scalar ones on the real axis.
    assert!((C::PI.r() - S::PI).magnitude() <= S::POS_NORMAL_EPSILON * S::from(4));
    assert!(C::PI.i().is_zero());
    assert!((C::E.r() - S::E).magnitude() <= S::POS_NORMAL_EPSILON * S::from(4));
    // And narrow to the primitive rung's Circle constants.
    let narrowed = CircleF6E6::from(&C::PI);
    assert!(narrowed.real == CircleF6E6::PI.real && narrowed.exponent == CircleF6E6::PI.exponent);
}

/// Totality: any bit pattern, including the non-canonical ones the pub fields allow, goes thru every operation without a panic and never lands in two classes at once. A non-canonical fraction under the ambiguous exponent belongs to no class at all, on the primitive rungs as on these.
macro_rules! total_over_raw_bits {
    ($name:ident, $f:ty, $e:ty, $rounds:expr) => {
        #[test]
        fn $name() {
            type T = Scalar<$f, $e>;
            let one_class = |v: &T, what: &str| {
                let claims = [v.is_zero(), v.is_infinite(), v.vanished(), v.exploded(), v.is_undefined(), v.is_normal()];
                let count = claims.iter().filter(|&&c| c).count();
                assert!(count < 2, "{what}: {count} classes claim {v:?}");
            };
            let mut s = Stream(0xD1B54A32D192ED03);
            let raw = |s: &mut Stream| -> T {
                // Half the draws take the ambiguous exponent, so the escaped and undefined patterns get as much traffic as the normal ones; the fraction's top bits are then steered thru every N-level.
                let mut fraction = <$f>::random_bits(s);
                let exponent = if s.next() & 1 == 0 { 0 } else { s.next() as $e };
                let steer = s.next() % 6;
                if steer < 5 {
                    let top = fraction.0.len() - 1;
                    let pattern: u64 = match steer {
                        0 => 0,
                        1 => u64::MAX,
                        2 => 1 << 62,
                        3 => 1 << 61,
                        _ => 7 << 60,
                    };
                    fraction.0[top] = pattern ^ (s.next() & 0xFF);
                }
                T { fraction, exponent }
            };
            for round in 0..$rounds {
                let (a, b) = (raw(&mut s), raw(&mut s));
                one_class(&a, "input");
                one_class(&(a + b), "add");
                one_class(&(a - b), "sub");
                one_class(&(a * b), "mul");
                one_class(&(a / b), "div");
                one_class(&(a % b), "rem");
                one_class(&(-a), "neg");
                one_class(&a.square(), "square");
                one_class(&a.sqrt(), "sqrt");
                one_class(&a.magnitude(), "magnitude");
                let _ = a < b;
                let _ = a == b;
                let _ = (a.to_i64(), a.to_u64(), a.to_i128(), a.to_f64(), a.to_f32());
                let _ = format!("{a} {a:?}");
                // The iterative functions cost a multiply per fraction bit; a slice of the rounds keeps the test quick.
                if round & 0x1F == 0 {
                    one_class(&a.exp(), "exp");
                    one_class(&a.ln(), "ln");
                    one_class(&a.sin(), "sin");
                    one_class(&a.cos(), "cos");
                    one_class(&a.atan(), "atan");
                }
            }
        }
    };
}
total_over_raw_bits!(f8e4_is_total_over_raw_bits, F8, i16, 1 << 11);
total_over_raw_bits!(f8e7_is_total_over_raw_bits, F8, i128, 1 << 11);
total_over_raw_bits!(f9e4_is_total_over_raw_bits, F9, i16, 1 << 9);

/// A sum is the floored exact sum at every exponent gap, not only while the smaller operand still reaches the larger one's last place: computed one rung up and narrowed, it is the same bits. Past the last place a positive operand leaves the larger one alone and a negative one takes it to the value just below.
macro_rules! sums_floor_at_every_gap {
    ($name:ident, $narrow:ty, $wide:ty, $rounds:expr) => {
        #[test]
        fn $name() {
            type N = Scalar<$narrow, i64>;
            type W = Scalar<$wide, i64>;
            let mut s = Stream(0xBF58476D1CE4E5B9);
            let span = (std::mem::size_of::<$wide>() as u64) << 5;
            for round in 0..$rounds {
                let draw = |s: &mut Stream| -> N {
                    N { fraction: <$narrow>::random_bits(s), exponent: i64::MIN ^ ((s.next() % span) as i64 - (span >> 1) as i64) }
                };
                let (a, b) = (draw(&mut s), draw(&mut s));
                let (wa, wb) = (W::from(&a), W::from(&b));
                for (op, narrow, wide) in [("add", a + b, N::from(&(wa + wb))), ("sub", a - b, N::from(&(wa - wb)))] {
                    assert!(same(&narrow, &wide), "round {round}: {op} of {a:?} and {b:?}: narrow rung gave {narrow:?}, rung above floors to {wide:?}");
                }
            }
        }
    };
}
sums_floor_at_every_gap!(f6_sums_floor_like_f7, i64, i128, 1 << 13);
sums_floor_at_every_gap!(f7_sums_floor_like_f8, i128, F8, 1 << 13);
sums_floor_at_every_gap!(f8_sums_floor_like_f9, F8, F9, 1 << 12);
sums_floor_at_every_gap!(fb_sums_floor_like_fc, FB, FC, 1 << 7);

/// Epsilon is the last place just below ONE. Added to ONE it is below ONE's own last place and the sum floors back to ONE; subtracted, the difference is exact and is the value just below ONE.
macro_rules! epsilon_at_one {
    ($($t:ident),*) => {$({
        let (one, epsilon) = ($t::ONE, $t::POS_NORMAL_EPSILON);
        assert!(epsilon.is_normal() && epsilon.is_positive(), stringify!($t));
        assert!(one + epsilon == one, "{}: ONE + epsilon", stringify!($t));
        assert!(one - epsilon < one, "{}: ONE - epsilon", stringify!($t));
        assert!(one + (-epsilon) == one - epsilon, "{}: adding the negative is subtracting", stringify!($t));
        assert!((one - epsilon) + epsilon == one, "{}: and it adds back exactly", stringify!($t));
        // Nothing lies between: half of epsilon is below the last place on both sides, so it floors to the same two values.
        let half = epsilon / $t::TWO;
        assert!(one + half == one && one - half == one - epsilon, "{}: half an epsilon", stringify!($t));
        // The same at the other end of the binade below, and mirrored for a negative: the floor is toward −∞ on both.
        assert!(-one - epsilon < -one && -one + half == -one, "{}: at NEG_ONE", stringify!($t));
    })*};
}

#[test]
fn epsilon_is_the_last_place_below_one() {
    epsilon_at_one!(
        ScalarF3E3, ScalarF3E7, ScalarF4E4, ScalarF5E3, ScalarF5E5, ScalarF6E3, ScalarF6E6, ScalarF7E4, ScalarF7E7, ScalarF8E4, ScalarF8E6, ScalarF9E6, ScalarFAE5, ScalarFBE6,
        ScalarFCE4, ScalarFCE7
    );
}

/// Circle sums floor each component at every exponent gap too: computed one rung up and narrowed, they are the same bits. That holds for the Scalar-with-Circle sums as well: a Scalar keeps one more bit than a Circle component, and it enters the sum with that bit.
macro_rules! circle_sums_floor_at_every_gap {
    ($name:ident, $narrow:ty, $wide:ty, $rounds:expr) => {
        #[test]
        fn $name() {
            type N = Scalar<$narrow, i64>;
            type W = Scalar<$wide, i64>;
            type CN = Circle<$narrow, i64>;
            type CW = Circle<$wide, i64>;
            let mut s = Stream(0x2545F4914F6CDD1D);
            let span = (std::mem::size_of::<$wide>() as u64) << 5;
            for round in 0..$rounds {
                let draw = |s: &mut Stream| -> N {
                    N { fraction: <$narrow>::random_bits(s), exponent: i64::MIN ^ ((s.next() % span) as i64 - (span >> 1) as i64) }
                };
                // Components of one Circle a few binades apart, the two Circles any distance apart.
                let near = |s: &mut Stream, x: N| -> N {
                    N { fraction: <$narrow>::random_bits(s), exponent: i64::MIN ^ ((x.exponent ^ i64::MIN) + (s.next() % 9) as i64 - 4) }
                };
                let (a, b) = (draw(&mut s), draw(&mut s));
                let (z, w) = (CN::from((a, near(&mut s, a))), CN::from((b, near(&mut s, b))));
                let (wa, wb, wz, ww) = (W::from(&a), W::from(&b), CW::from(&z), CW::from(&w));
                let cases: [(&str, CN, CW); 6] = [
                    ("circle + circle", z + w, wz + ww),
                    ("circle - circle", z - w, wz - ww),
                    ("circle + scalar", z + b, wz + wb),
                    ("scalar + circle", a + w, wa + ww),
                    ("circle - scalar", z - b, wz - wb),
                    ("scalar - circle", a - w, wa - ww),
                ];
                for (op, narrow, wide) in cases.iter() {
                    let floored = CN::from(wide);
                    assert!(
                        narrow.real == floored.real && narrow.imaginary == floored.imaginary && narrow.exponent == floored.exponent,
                        "round {round}: {op} of {z:?} and {w:?} (scalars {a:?}, {b:?}): narrow rung gave {narrow:?}, rung above floors to {floored:?}"
                    );
                }
            }
        }
    };
}
circle_sums_floor_at_every_gap!(f6_circle_sums_floor_like_f7, i64, i128, 1 << 12);
circle_sums_floor_at_every_gap!(f7_circle_sums_floor_like_f8, i128, F8, 1 << 12);
circle_sums_floor_at_every_gap!(f8_circle_sums_floor_like_f9, F8, F9, 1 << 11);
