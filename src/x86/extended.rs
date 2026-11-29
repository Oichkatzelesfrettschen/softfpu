//! x87 arithmetic on canonical 80-bit encodings. These functions use [`super::X86`]
//! and report [`super::Exceptions`]. Rounding detects tininess after rounding.

use super::{
    Computed, Double, Exceptions, Extended, Precision, Relation, Rounded, Rounding, Single,
    Unrounded, X86, indefinite,
};
use crate::nan::NanPolicy;
use crate::{Tininess, round};

/// The x87 real indefinite, a negative quiet NaN with a zero payload.
pub const DEFAULT_NAN: Extended = Extended {
    sign_exponent: 0xFFFF,
    significand: 0xC000_0000_0000_0000,
};

/// Tests whether a canonical operand is a signalling NaN.
#[inline]
pub fn is_signalling_nan(value: Extended) -> bool {
    <X86 as NanPolicy<Extended>>::is_signalling(value)
}

/// Adds using the x86 policy. See [`crate::Extended::add`] for the operand cases.
#[inline]
pub fn add(a: Extended, b: Extended, rounding: Rounding) -> Computed<Extended> {
    a.add::<X86>(b, rounding).map_exceptions(Exceptions::from)
}

/// Subtracts using the x86 policy. See [`crate::Extended::subtract`] for the operand cases.
#[inline]
pub fn subtract(a: Extended, b: Extended, rounding: Rounding) -> Computed<Extended> {
    a.subtract::<X86>(b, rounding)
        .map_exceptions(Exceptions::from)
}

/// Multiplies using the x86 policy. See [`crate::Extended::multiply`] for the operand cases.
#[inline]
pub fn multiply(a: Extended, b: Extended) -> Computed<Extended> {
    a.multiply::<X86>(b).map_exceptions(Exceptions::from)
}

/// Divides using the x86 policy. See [`crate::Extended::divide`] for the operand cases.
#[inline]
pub fn divide(a: Extended, b: Extended) -> Computed<Extended> {
    a.divide::<X86>(b).map_exceptions(Exceptions::from)
}

/// Takes the square root using the x86 policy. See [`crate::Extended::sqrt`] for the operand cases.
#[inline]
pub fn sqrt(a: Extended) -> Computed<Extended> {
    a.sqrt::<X86>().map_exceptions(Exceptions::from)
}

/// Compares using the x86 policy. See [`crate::Extended::compare`] for the operand cases.
#[inline]
pub fn compare(a: Extended, b: Extended, signalling: bool) -> (Relation, Exceptions) {
    let (relation, flags) = a.compare::<X86>(b, signalling);
    (relation, Exceptions::from(flags))
}

/// Selects and quiets the x87 NaN result. At least one operand must be NaN.
/// A signalling operand raises IE.
#[inline]
pub fn propagate_nan(a: Extended, b: Extended) -> (Extended, Exceptions) {
    let (value, flags) = a.propagate_nan::<X86>(b);
    (value, Exceptions::from(flags))
}

/// Rounds at `precision` on the extended grid with masked exceptions and
/// after-rounding tininess.
#[inline]
pub fn round(
    value: Unrounded<Extended>,
    rounding: Rounding,
    precision: Precision,
) -> Rounded<Extended> {
    value
        .round(rounding, precision, Tininess::AfterRounding)
        .map_exceptions(Exceptions::from)
}

/// Rounds at `precision` with an unbounded exponent. On overflow, subtracts
/// 24,576 from the exponent and raises OE. On a tiny result, adds 24,576 and
/// raises UE, even if exact. If the exponent remains out of range, returns
/// signed infinity or signed zero and raises PE. Inexact rounding also raises PE.
///
/// Half the smallest normal is exact. Masked rounding delivers a denormal.
/// The unmasked response raises UE and adjusts the exponent.
///
/// ```
/// use softfpu::{Computed, Extended, Precision, Rounding};
/// use softfpu::x86::{Exceptions, extended};
///
/// let min_normal = Extended { sign_exponent: 1, significand: 1 << 63 };
/// let half = Extended { sign_exponent: 0x3ffe, significand: 1 << 63 };
/// let Computed::Unfinished(u) = extended::multiply(min_normal, half) else {
///     panic!("an exact tiny product still needs a range response");
/// };
/// let masked = extended::round(u, Rounding::Nearest, Precision::Extended);
/// let unmasked = extended::round_unmasked(u, Rounding::Nearest, Precision::Extended);
/// assert_eq!((masked.value.exponent(), masked.exceptions), (0, Exceptions::NONE));
/// assert_eq!((unmasked.value.exponent(), unmasked.exceptions), (24_576, Exceptions::UE));
/// ```
#[inline]
pub fn round_unmasked(
    value: Unrounded<Extended>,
    rounding: Rounding,
    precision: Precision,
) -> Rounded<Extended> {
    let (negative, exponent, significand, extra) = value.parts();
    let parts = adjusted(negative, exponent, significand, extra, rounding, precision);
    let (overflow, underflow, inexact) = parts.flags;
    Rounded {
        value: Extended {
            sign_exponent: u16::from(negative) << 15 | parts.field,
            significand: parts.significand,
        },
        exceptions: Exceptions::OE.when(overflow)
            | Exceptions::UE.when(underflow)
            | Exceptions::PE.when(inexact),
        rounded_up: parts.rounded_up,
        tiny: parts.tiny,
    }
}

/// Rounds to the destination integer width. NaN, infinity or an out-of-range
/// rounded value returns the most negative integer with IE alone.
#[inline]
pub fn to_i16(a: Extended, rounding: Rounding) -> Rounded<i16> {
    indefinite(a.to_i16(rounding), i16::MIN)
}

/// Rounds to the destination integer width. NaN, infinity or an out-of-range
/// rounded value returns the most negative integer with IE alone.
#[inline]
pub fn to_i32(a: Extended, rounding: Rounding) -> Rounded<i32> {
    indefinite(a.to_i32(rounding), i32::MIN)
}

/// Rounds to the destination integer width. NaN, infinity or an out-of-range
/// rounded value returns the most negative integer with IE alone.
#[inline]
pub fn to_i64(a: Extended, rounding: Rounding) -> Rounded<i64> {
    indefinite(a.to_i64(rounding), i64::MIN)
}

/// Rounds to an integral extended value under the x86 NaN policy.
/// A zero result retains its sign. Precision control does not apply.
#[inline]
pub fn round_to_integral(a: Extended, rounding: Rounding) -> Rounded<Extended> {
    a.round_to_integral::<X86>(rounding)
        .map_exceptions(Exceptions::from)
}

/// Widens binary32 exactly. A signalling NaN is quieted and raises IE.
#[inline]
pub fn from_single(value: Single) -> (Extended, Exceptions) {
    let (converted, flags) = Extended::from_single::<X86>(value);
    (converted, Exceptions::from(flags))
}

/// Widens binary64 exactly. A signalling NaN is quieted and raises IE.
#[inline]
pub fn from_double(value: Double) -> (Extended, Exceptions) {
    let (converted, flags) = Extended::from_double::<X86>(value);
    (converted, Exceptions::from(flags))
}

/// Narrows to binary32 with the x86 NaN policy. Finite nonzero inputs return
/// an intermediate for the destination rounding.
#[inline]
pub fn to_single(a: Extended) -> Computed<Single> {
    a.to_single::<X86>().map_exceptions(Exceptions::from)
}

/// Narrows to binary64 with the x86 NaN policy. Finite nonzero inputs return
/// an intermediate for the destination rounding.
#[inline]
pub fn to_double(a: Extended) -> Computed<Double> {
    a.to_double::<X86>().map_exceptions(Exceptions::from)
}

// The exponent adjustment of the x87 unmasked overflow and underflow
// responses (doc/rounding.md#unmasked-range-responses).
const ADJUSTMENT: i32 = 24_576;

// Computes the x87 register response to an unmasked overflow or underflow
// (doc/rounding.md#unmasked-range-responses). It
// reports the flags as (overflow, underflow, inexact), and the facade names
// them.
#[inline]
fn adjusted(
    negative: bool,
    exponent: i32,
    significand: u64,
    extra: u64,
    rounding: Rounding,
    precision: Precision,
) -> round::ExtendedParts<(bool, bool, bool)> {
    let (exponent, significand, inexact, up) = round::unbounded(
        negative,
        exponent,
        significand,
        extra,
        rounding,
        precision.discarded(),
    );
    let overflow = exponent > Extended::MAX_EXPONENT;
    let tiny = exponent < Extended::MIN_EXPONENT;
    let adjusted = if overflow {
        exponent - ADJUSTMENT
    } else if tiny {
        exponent + ADJUSTMENT
    } else {
        exponent
    };
    if adjusted > Extended::MAX_EXPONENT {
        round::ExtendedParts {
            field: Extended::EXPONENT_MASK,
            significand: 1 << 63,
            flags: (overflow, tiny, true),
            rounded_up: true,
            tiny,
        }
    } else if adjusted < Extended::MIN_EXPONENT {
        round::ExtendedParts {
            field: 0,
            significand: 0,
            flags: (overflow, tiny, true),
            rounded_up: false,
            tiny,
        }
    } else {
        round::ExtendedParts {
            field: (adjusted + Extended::BIAS) as u16,
            significand,
            flags: (overflow, tiny, inexact),
            rounded_up: up,
            tiny,
        }
    }
}
