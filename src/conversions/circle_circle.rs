use crate::{Circle, CircleConstants, Integer, Scalar, ScalarConstants};
use crate::core::integer::Cast;

/// # Circle Type Conversion
///
/// This implementation provides conversion between Circle types of different sizes. It maintains bitwise consistency when converting between different fraction and exponent sizes and preserving special states.
///
/// ## Implementation Details
///
/// The conversion handles several special cases:
/// - Ambiguous values (exploded, vanished, undefined) have their states preserved
/// - Precision is maintained to the maximum extent possible when converting
/// - Phase and orientation information is preserved
/// - If the exponent cannot fit into the destination type, appropriate escaped states are used
///
/// The left handed cast preserves the most significant bits during conversion, ensuring that phase information (like undefined prefixes) is maintained even when converting between different sizes.
impl<FS: Integer, ES: Integer, FD: Integer, ED: Integer> From<&Circle<FS, ES>> for Circle<FD, ED>
where
    Circle<FS, ES>: CircleConstants,
    Circle<FD, ED>: CircleConstants,
    Scalar<FS, ES>: ScalarConstants,
    Scalar<FD, ED>: ScalarConstants,
    // Standard conversion set for source types
    // Standard conversion set for destination types
{
    /// Converts a Circle from one precision/range type to another
    ///
    /// This implementation handles several conversion cases:
    ///
    /// 0. Escaped values: Preserves escaped states (exploded, vanished, undefined)
    ///
    /// 1. Normal values with representable exponents: Maintains normalization but may lose precision if the destination fraction type is smaller than the source
    ///
    /// 2. Values with exponents that exceed destination range: Converts to appropriate escaped states (exploded for large values, vanished for small values)
    ///
    /// The left handed cast preserves the most significant bits during conversion, ensuring that phase information (like undefined prefixes) is maintained even when converting between different sizes.
    fn from(source: &Circle<FS, ES>) -> Self {
        let real: FD = source.real.sa();
        let imaginary: FD = source.imaginary.sa();

        if !source.is_normal() {
            // INFINITY needs all-ones components in the destination width; sa would shift in zeros.
            if source.is_infinite() {
                return Self::INFINITY;
            }
            // ZERO, exploded, vanished, undefined: sa keeps the prefix bits (and as much phase as fits), and the class lives at the AMBIG exponent (0).
            return Self {
                real,
                imaginary,
                exponent: ED::zero(),
            };
        }

        // AMBIG=0 cross-width exponent: the true signed exponent is stored ^ E::MIN in each width, so translate true to true (XOR the source MIN, sign-extend or truncate, XOR the destination MIN). A plain `.as_()` of the stored exponent sign-extends the wrong bit.
        let logical_es: ES = source.exponent ^ ES::min_value();
        let src_bits = (core::mem::size_of::<ES>() * 8) as isize;
        let dst_bits = (core::mem::size_of::<ED>() * 8) as isize;
        if src_bits > dst_bits {
            // Narrowing: the destination holds true exponents -ED::MAX..=ED::MAX (true ED::MIN would XOR onto AMBIG). Above that explodes (N1 components as-is), below vanishes (components >> 1), both keeping orientation.
            let logical_ed_max_as_es: ES = ED::max_value().as_();
            let logical_ed_min_as_es: ES = ES::zero().wrapping_sub(&logical_ed_max_as_es);
            if logical_es > logical_ed_max_as_es {
                return Self {
                    real,
                    imaginary,
                    exponent: ED::zero(),
                };
            }
            if logical_es < logical_ed_min_as_es {
                return Self {
                    real: real >> 1isize,
                    imaginary: imaginary >> 1isize,
                    exponent: ED::zero(),
                };
            }
        }
        let logical_ed: ED = logical_es.as_();
        Self {
            real,
            imaginary,
            exponent: logical_ed ^ ED::min_value(),
        }
    }
}
