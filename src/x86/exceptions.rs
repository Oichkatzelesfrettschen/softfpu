// The six x87 and SSE exception flags.

use core::ops::{BitAnd, BitOr, BitOrAssign};

/// x87 status-word and MXCSR exception bits in architectural order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Exceptions(pub u8);

impl Exceptions {
    /// Invalid operation (bit 0).
    pub const IE: Exceptions = Exceptions(1 << 0);
    /// Denormal operand (bit 1), supplied by the instruction caller.
    pub const DE: Exceptions = Exceptions(1 << 1);
    /// Divide by zero (bit 2).
    pub const ZE: Exceptions = Exceptions(1 << 2);
    /// Overflow (bit 3).
    pub const OE: Exceptions = Exceptions(1 << 3);
    /// Underflow (bit 4).
    pub const UE: Exceptions = Exceptions(1 << 4);
    /// Precision or inexact result (bit 5).
    pub const PE: Exceptions = Exceptions(1 << 5);
    /// No exception bits.
    pub const NONE: Exceptions = Exceptions(0);
    /// All six exception bits.
    pub const ALL: Exceptions = Exceptions(0x3F);

    /// Returns whether every bit of `other` is set.
    #[inline]
    pub fn contains(self, other: Exceptions) -> bool {
        self.0 & other.0 == other.0
    }

    /// Returns these bits if `condition` is true and no bits otherwise.
    #[inline]
    pub fn when(self, condition: bool) -> Exceptions {
        Exceptions(self.0 & u8::from(condition).wrapping_neg())
    }

    /// Returns the pre-computation exceptions in self, which are IE, DE and ZE
    /// (SDM vol. 1, 4.9.1).
    #[inline]
    pub fn pre_computation(self) -> Exceptions {
        Exceptions(self.0 & 0b000_111)
    }

    /// Returns the post-computation exceptions in self, which are OE, UE and
    /// PE.
    #[inline]
    pub fn post_computation(self) -> Exceptions {
        Exceptions(self.0 & 0b111_000)
    }
}

// Maps invalid to IE, divide-by-zero to ZE, overflow to OE, underflow to UE
// and inexact to PE.
impl From<crate::Flags> for Exceptions {
    #[inline]
    fn from(flags: crate::Flags) -> Exceptions {
        // The Flags bits are invalid 1, divide-by-zero 2, overflow 4,
        // underflow 8 and inexact 16. The Exceptions bits are IE 1, ZE 4,
        // OE 8, UE 16 and PE 32. Invalid keeps its bit, and the other four
        // move up one place.
        let bits = flags.bits();
        Exceptions((bits & 1) | (bits & 0b1_1110) << 1)
    }
}

impl BitOr for Exceptions {
    type Output = Exceptions;

    #[inline]
    fn bitor(self, other: Exceptions) -> Exceptions {
        Exceptions(self.0 | other.0)
    }
}

impl BitAnd for Exceptions {
    type Output = Exceptions;

    #[inline]
    fn bitand(self, other: Exceptions) -> Exceptions {
        Exceptions(self.0 & other.0)
    }
}

impl BitOrAssign for Exceptions {
    #[inline]
    fn bitor_assign(&mut self, other: Exceptions) {
        self.0 |= other.0;
    }
}
