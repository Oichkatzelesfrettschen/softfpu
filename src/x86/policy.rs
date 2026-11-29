// x86's NaN rules.

use super::extended;
use crate::nan::{NanPolicy, Payload};
use crate::{Double, Extended, Flags, Single};

/// x86 NaN selection, quieting and conversion policy. See the [module rules](super).
pub struct X86;

// The binary32 rules. A NaN is quiet when fraction bit 22 is set.
impl NanPolicy<Single> for X86 {
    const DEFAULT: Single = Single(0xFFC0_0000);

    #[inline]
    fn is_signalling(value: Single) -> bool {
        value.is_nan() && value.0 & 1 << 22 == 0
    }

    #[inline]
    fn quiet(value: Single) -> (Single, Flags) {
        (
            Single(value.0 | 1 << 22),
            Flags::INVALID.when(Self::is_signalling(value)),
        )
    }

    // Returns a quieted copy of the first NaN in operand order.
    // Sets INVALID if either operand is a signalling NaN.
    #[inline]
    fn choose(first: Single, second: Single) -> (Single, Flags) {
        let chosen = if first.is_nan() { first } else { second };
        let invalid = Self::is_signalling(first) | Self::is_signalling(second);
        (Single(chosen.0 | 1 << 22), Flags::INVALID.when(invalid))
    }

    #[inline]
    fn export(value: Single) -> Payload {
        Payload {
            negative: value.negative(),
            signalling: Self::is_signalling(value),
            fraction: u64::from(value.0 & 0x3F_FFFF) << 42,
        }
    }

    // Returns a quiet NaN with the payload's sign and its leading 22 fraction
    // bits.
    #[inline]
    fn import(payload: Payload) -> (Single, Flags) {
        let bits =
            u32::from(payload.negative) << 31 | 0x7FC0_0000 | (payload.fraction >> 42) as u32;
        (Single(bits), Flags::INVALID.when(payload.signalling))
    }
}

// The binary64 rules. A NaN is quiet when fraction bit 51 is set.
impl NanPolicy<Double> for X86 {
    const DEFAULT: Double = Double(0xFFF8_0000_0000_0000);

    #[inline]
    fn is_signalling(value: Double) -> bool {
        value.is_nan() && value.0 & 1 << 51 == 0
    }

    #[inline]
    fn quiet(value: Double) -> (Double, Flags) {
        (
            Double(value.0 | 1 << 51),
            Flags::INVALID.when(Self::is_signalling(value)),
        )
    }

    #[inline]
    fn choose(first: Double, second: Double) -> (Double, Flags) {
        let chosen = if first.is_nan() { first } else { second };
        let invalid = Self::is_signalling(first) | Self::is_signalling(second);
        (Double(chosen.0 | 1 << 51), Flags::INVALID.when(invalid))
    }

    #[inline]
    fn export(value: Double) -> Payload {
        Payload {
            negative: value.negative(),
            signalling: Self::is_signalling(value),
            fraction: (value.0 & 0x7_FFFF_FFFF_FFFF) << 13,
        }
    }

    #[inline]
    fn import(payload: Payload) -> (Double, Flags) {
        let bits =
            u64::from(payload.negative) << 63 | 0x7FF8_0000_0000_0000 | payload.fraction >> 13;
        (Double(bits), Flags::INVALID.when(payload.signalling))
    }
}

// The 80-bit rules. A NaN is quiet when significand bit 62 is set.
impl NanPolicy<Extended> for X86 {
    const DEFAULT: Extended = extended::DEFAULT_NAN;

    #[inline]
    fn is_signalling(value: Extended) -> bool {
        value.is_nan() && value.significand & 1 << 62 == 0
    }

    #[inline]
    fn quiet(value: Extended) -> (Extended, Flags) {
        let quieted = Extended {
            sign_exponent: value.sign_exponent,
            significand: value.significand | 1 << 62,
        };
        (quieted, Flags::INVALID.when(Self::is_signalling(value)))
    }

    // Returns the NaN result of a two-operand operation. If exactly one
    // operand is a NaN, the result is that NaN. If both are NaNs, the result
    // is the one with the larger significand, or the positive one when the
    // significands are equal. A quiet NaN has significand bit 62 set and a
    // signalling one does not, so the comparison prefers a quiet NaN to a
    // signalling one. The result is quieted.
    #[inline]
    fn choose(first: Extended, second: Extended) -> (Extended, Flags) {
        let (first_signals, second_signals) =
            (Self::is_signalling(first), Self::is_signalling(second));
        let take_first = if !second.is_nan() {
            true
        } else if !first.is_nan() {
            false
        } else if first.significand != second.significand {
            first.significand > second.significand
        } else {
            !first.negative()
        };
        let chosen = if take_first { first } else { second };
        let quieted = Extended {
            sign_exponent: chosen.sign_exponent,
            significand: chosen.significand | 1 << 62,
        };
        (quieted, Flags::INVALID.when(first_signals | second_signals))
    }

    #[inline]
    fn export(value: Extended) -> Payload {
        Payload {
            negative: value.negative(),
            signalling: Self::is_signalling(value),
            fraction: value.significand << 2,
        }
    }

    #[inline]
    fn import(payload: Payload) -> (Extended, Flags) {
        let value = Extended {
            sign_exponent: u16::from(payload.negative) << 15 | Extended::EXPONENT_MASK,
            significand: 0xC000_0000_0000_0000 | payload.fraction >> 2,
        };
        (value, Flags::INVALID.when(payload.signalling))
    }
}
