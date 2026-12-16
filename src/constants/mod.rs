/// A constant at logical binade `k`: normal when the exponent type can hold `k`, the given escaped value otherwise. The stored exponent is `k ^ MIN`, and the logical range is `-MAX ..= MAX` (the pattern `MIN` would store as the ambiguous exponent).
///
/// One pairing needs it: `F7E3`, whose 128-bit fraction has its epsilon at 2^-128, one binade below where an 8-bit exponent stops. That constant is not a normal number of its type, so it is what the arithmetic produces for it: the vanished value of its sign.
macro_rules! at_binade {
    ($e:ty, $k:expr, |$exponent:ident| $normal:expr, $escaped:expr) => {{
        let k: i128 = $k;
        if k >= -(<$e>::MAX as i128) && k <= <$e>::MAX as i128 {
            let $exponent = (k as $e) ^ <$e>::MIN;
            $normal
        } else {
            $escaped
        }
    }};
}

#[macro_use]
mod circle;
#[macro_use]
mod scalar;
mod wide;
mod wide_table;

pub use circle::CircleConstants;
pub use scalar::ScalarConstants;
