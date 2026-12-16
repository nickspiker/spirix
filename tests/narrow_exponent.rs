//! `F7E3`: a 128-bit fraction over an 8-bit exponent, the one pairing whose fraction is as wide as its exponent's whole range (the limb rungs start at `E4` for that reason). Every count measured in fraction bits sits at the edge of what the exponent type holds there, so each operation is held to the same operation at `E6`, where nothing is tight: wherever the `E6` result is a normal inside `E3`'s range, the `E3` result is that value, bit for bit.

use spirix::*;

struct Stream(u64);
impl Stream {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545F4914F6CDD1D)
    }
}

macro_rules! held_to_e6 {
    ($name:ident, $f:ty, $rounds:expr) => {
        #[test]
        fn $name() {
            type S3 = Scalar<$f, i8>;
            type S6 = Scalar<$f, i64>;
            type C3 = Circle<$f, i8>;
            type C6 = Circle<$f, i64>;
            let mut s = Stream(0x94D049BB133111EB);
            let mut tally = [0usize; 2];
            for round in 0..$rounds {
                // Sparse and dense fractions both: a sparse one keeps a far smaller operand's bits visible in the sum.
                let draw = |s: &mut Stream| -> S6 {
                    let mut fraction: $f = ((s.next() as u128) << 64 | s.next() as u128) as $f;
                    if s.next() & 1 == 0 {
                        let low = (std::mem::size_of::<$f>() << 3) - 9;
                        fraction = (fraction >> low) << low;
                    }
                    S6 { fraction, exponent: i64::MIN ^ ((s.next() % 241) as i64 - 120) } + S6::ZERO
                };
                let (a, b) = (draw(&mut s), draw(&mut s));
                let (a3, b3) = (S3::from(&a), S3::from(&b));
                // The per-bit functions cost a multiply per fraction bit; a slice of the rounds carries them. `exp`, `sin`, `cos` and `atan` are not here: they work thru squares and series terms that fall below 2^-127 before a 128-bit fraction is filled, and at E3 a value that small has vanished, which costs `sin` and `cos` their last digits (relative error near 1e-39). That is the range of the type, not a count that overflowed.
                let slow: &[(&str, S6, S3)] = &if round & 0x3F == 0 {
                    [("ln", a.magnitude().ln(), a3.magnitude().ln())]
                } else {
                    [("", S6::ZERO, S3::ZERO); 1]
                };
                let scalar: [(&str, S6, S3); 10] = [
                    ("rem", a % b, a3 % b3),
                    ("and", a & b, a3 & b3),
                    ("or", a | b, a3 | b3),
                    ("xor", a ^ b, a3 ^ b3),
                    ("add", a + b, a3 + b3),
                    ("sub", a - b, a3 - b3),
                    ("mul", a * b, a3 * b3),
                    ("div", a / b, a3 / b3),
                    ("square", a.square(), a3.square()),
                    ("sqrt", a.magnitude().sqrt(), a3.magnitude().sqrt()),
                ];
                for (op, wide, narrow) in scalar.iter().chain(slow.iter()) {
                    let logical = wide.exponent ^ i64::MIN;
                    if wide.is_normal() && logical.abs() < 127 {
                        tally[0] += 1;
                        assert!(
                            narrow.fraction == wide.fraction && (narrow.exponent ^ i8::MIN) as i64 == logical,
                            "round {round}: {op} of {a:?} and {b:?}: E3 gave {narrow:?}, E6 gave {wide:?}"
                        );
                    }
                }
                let (z, w) = (C6::from((a, draw(&mut s))), C6::from((b, draw(&mut s))));
                let (z3, w3) = (C3::from(&z), C3::from(&w));
                let circle: [(&str, C6, C3); 8] = [
                    ("circle add", z + w, z3 + w3),
                    ("circle sub", z - w, z3 - w3),
                    ("circle mul", z * w, z3 * w3),
                    ("circle div", z / w, z3 / w3),
                    ("circle + scalar", z + b, z3 + b3),
                    ("scalar + circle", a + w, a3 + w3),
                    ("circle - scalar", z - b, z3 - b3),
                    ("scalar - circle", a - w, a3 - w3),
                ];
                for (op, wide, narrow) in circle.iter() {
                    let logical = wide.exponent ^ i64::MIN;
                    if wide.is_normal() && logical.abs() < 127 && z3.is_normal() && w3.is_normal() {
                        tally[1] += 1;
                        assert!(
                            narrow.real == wide.real && narrow.imaginary == wide.imaginary && (narrow.exponent ^ i8::MIN) as i64 == logical,
                            "round {round}: {op} of {z:?} and {w:?} (scalars {a:?}, {b:?}): E3 gave {narrow:?}, E6 gave {wide:?}"
                        );
                    }
                }
            }
            // The comparison is only worth its name if most draws reach it.
            assert!(tally[0] > $rounds && tally[1] > $rounds, "too few comparable results: {tally:?}");
        }
    };
}

held_to_e6!(f7e3_is_f7e6_inside_its_range, i128, 1 << 12);
