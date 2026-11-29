//! NaN propagation and conversion policy.
//!
//! Implement [`NanPolicy`] for each supported format. Binary operations pass
//! operands in their original order. A format conversion calls the source
//! policy's [`NanPolicy::export`], then the destination policy's
//! [`NanPolicy::import`]. [`crate::x86::X86`] implements the x86 rules.

use crate::{Extended, Flags};

/// A NaN payload exchanged between format policies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Payload {
    /// Sign of the exported NaN.
    pub negative: bool,
    /// Whether the source policy classifies the NaN as signalling.
    pub signalling: bool,
    /// Fraction bits below the source quiet bit, left-aligned in 64 bits.
    pub fraction: u64,
}

/// NaN behavior for one format. The core classifies NaNs from their encoding.
/// Implementations choose their signalling, propagation and conversion rules.
pub trait NanPolicy<T> {
    /// NaN returned for an invalid operation with no NaN operand.
    const DEFAULT: T;

    /// Returns true only for a NaN this policy classifies as signalling.
    fn is_signalling(value: T) -> bool;

    /// Quiets the NaN `value` for a unary operation. Return the result and
    /// [`Flags::INVALID`] if the operation signals invalid, or [`Flags::NONE`] otherwise.
    fn quiet(value: T) -> (T, Flags);

    /// Selects a quiet NaN when one or both operands are NaNs. Return the
    /// result and [`Flags::INVALID`] if the policy signals invalid, or
    /// [`Flags::NONE`] otherwise. Subtraction passes the original signs.
    fn choose(first: T, second: T) -> (T, Flags);

    /// Exports the sign, signalling status and left-aligned payload of a source NaN.
    fn export(value: T) -> Payload;

    /// Constructs a quiet destination NaN. Return [`Flags::INVALID`] if this
    /// conversion signals invalid operation, or [`Flags::NONE`] otherwise.
    fn import(payload: Payload) -> (T, Flags);
}

impl Extended {
    /// Returns the binary NaN and flags chosen by `N`. At least one operand must be NaN.
    pub fn propagate_nan<N: NanPolicy<Extended>>(self, other: Extended) -> (Extended, Flags) {
        N::choose(self, other)
    }
}
