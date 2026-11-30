//! Binary32 and binary64 arithmetic with round-to-nearest, ties to even.
//!
//! Operations use gradual underflow, detect tininess after rounding, and
//! select NaNs according to the [x86 policy](crate::x86::X86). Each returns
//! a [`Rounded`] value with the core [`Flags`](crate::Flags).

use crate::x86::X86;
use crate::{Double, Rounded, Rounding, Single, Tininess, Unrounded};

/// Binary floating-point arithmetic under this module's rounding and NaN rules.
/// The crate implements these operations for [`Single`] and [`Double`].
pub trait Binary: Copy {
    /// Adds two operands with the rounding used by [`add`].
    fn add(a: Self, b: Self) -> Rounded<Self>;
    /// Computes the difference returned by [`subtract`].
    fn subtract(a: Self, b: Self) -> Rounded<Self>;
    /// Computes the product returned by [`multiply`].
    fn multiply(a: Self, b: Self) -> Rounded<Self>;
    /// Computes the quotient returned by [`divide`].
    fn divide(a: Self, b: Self) -> Rounded<Self>;
    /// Computes the square root returned by [`sqrt`].
    fn sqrt(a: Self) -> Rounded<Self>;
}

/// Adds two operands.
pub fn add<T: Binary>(a: T, b: T) -> Rounded<T> {
    T::add(a, b)
}

/// Subtracts the second operand from the first.
pub fn subtract<T: Binary>(a: T, b: T) -> Rounded<T> {
    T::subtract(a, b)
}

/// Multiplies two operands.
pub fn multiply<T: Binary>(a: T, b: T) -> Rounded<T> {
    T::multiply(a, b)
}

/// Divides the first operand by the second.
pub fn divide<T: Binary>(a: T, b: T) -> Rounded<T> {
    T::divide(a, b)
}

/// Computes the square root.
pub fn sqrt<T: Binary>(a: T) -> Rounded<T> {
    T::sqrt(a)
}

macro_rules! binary {
    ($format:ty, $round:ident) => {
        fn $round(value: Unrounded<$format>) -> Rounded<$format> {
            value.round(Rounding::Nearest, Tininess::AfterRounding)
        }

        impl Binary for $format {
            #[inline]
            fn add(a: Self, b: Self) -> Rounded<Self> {
                a.add::<X86>(b, Rounding::Nearest).settle($round)
            }

            #[inline]
            fn subtract(a: Self, b: Self) -> Rounded<Self> {
                a.subtract::<X86>(b, Rounding::Nearest).settle($round)
            }

            #[inline]
            fn multiply(a: Self, b: Self) -> Rounded<Self> {
                a.multiply::<X86>(b).settle($round)
            }

            #[inline]
            fn divide(a: Self, b: Self) -> Rounded<Self> {
                a.divide::<X86>(b).settle($round)
            }

            #[inline]
            fn sqrt(a: Self) -> Rounded<Self> {
                a.sqrt::<X86>().settle($round)
            }
        }
    };
}

binary!(Single, round_single);
binary!(Double, round_double);
