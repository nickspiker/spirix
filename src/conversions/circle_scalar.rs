use crate::{Circle, CircleConstants, Integer, Scalar, ScalarConstants};

/// # Decompose a Complex Number into Components
///
/// Converts a `Circle` complex number into its real and imaginary `Scalar` components.
///
/// This function maintains all special states (Zero, Infinity, normal, exploded, vanished, undefined) during the conversion, ensuring the returned `Scalar` components exactly represent the original complex number.
///
/// ## Example
///
/// ```rust
/// use spirix::{Circle, CircleF5E3, ScalarF5E3};
/// use spirix::conversions::circle_scalar::IntoScalars;
///
/// // Create a complex number
/// let z = CircleF5E3::from((3_i32, -2_i32));
///
/// // Decompose into real and imaginary parts
/// let (real, imaginary): (ScalarF5E3, ScalarF5E3) = z.into_scalars();
///
/// // Verify the components
/// assert_eq!(real, 3_i32);
/// assert_eq!(imaginary, -2_i32);
///
/// // Special states are preserved
/// let exploded: CircleF5E3 = CircleF5E3::MAX * 5_i32;
/// let (exploded_real, zero_imaginary): (ScalarF5E3, ScalarF5E3) = exploded.into_scalars();
///
/// assert!(exploded_real.exploded());
/// assert!(zero_imaginary.is_zero());
/// ```
///
/// Decomposing a Circle allows you to perform operations on its components:
///
/// ```rust
/// use spirix::{Circle, CircleF5E3, ScalarF5E3};
/// use spirix::conversions::circle_scalar::IntoScalars;
///
/// let z = CircleF5E3::from((4_i32, 3_i32));
/// let (real, imaginary): (ScalarF5E3, ScalarF5E3) = z.into_scalars();
///
/// // Calculate magnitude using the Pythagorean formula
/// let magnitude = (real.square() + imaginary.square()).sqrt();
/// assert_eq!(magnitude, 5_i32);
/// ```
pub trait IntoScalars<F: Integer, E: Integer> {
    /// Creates a tuple of Scalars from a Circle
    ///
    /// # Returns
    ///
    /// A tuple of Scalars `(real, imaginary)` containing the real and imaginary components
    fn into_scalars(&self) -> (Scalar<F, E>, Scalar<F, E>);
}

impl<F: Integer, E: Integer> IntoScalars<F, E> for Circle<F, E>
where
    Circle<F, E>: CircleConstants,
    Scalar<F, E>: ScalarConstants,
{
    fn into_scalars(&self) -> (Scalar<F, E>, Scalar<F, E>) {
        (self.r(), self.i())
    }
}

/// Implementation for mutable Circle references
///
/// Allows converting a mutable reference to a Circle into its real and imaginary Scalar components without consuming the original.
impl<F: Integer, E: Integer> IntoScalars<F, E> for &mut Circle<F, E>
where
    Circle<F, E>: CircleConstants,
    Scalar<F, E>: ScalarConstants,
{
    fn into_scalars(&self) -> (Scalar<F, E>, Scalar<F, E>) {
        (self.r(), self.i())
    }
}

/// Implementation for immutable Circle references
///
/// Allows converting an immutable reference to a Circle into its real and imaginary Scalar components without consuming the original.
impl<F: Integer, E: Integer> IntoScalars<F, E> for &Circle<F, E>
where
    Circle<F, E>: CircleConstants,
    Scalar<F, E>: ScalarConstants,
{
    fn into_scalars(&self) -> (Scalar<F, E>, Scalar<F, E>) {
        (self.r(), self.i())
    }
}
