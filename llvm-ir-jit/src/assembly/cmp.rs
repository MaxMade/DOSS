//! x86_64 `CMP` instruction

use core::fmt::Display;

use crate::assembly::operand::Operand;
use crate::assembly::operand::Operands;

/// `CMP` instruction
#[derive(Debug, Clone)]
pub struct Cmp {
    left_src: Operands,
    right_src: Operands,
}

impl Cmp {
    /// Create a new `CMP` instruction.
    pub const fn new(left_src: Operands, right_src: Operands) -> Self {
        if let Operands::Immediate(_) = right_src {
            // XXX: Reverse operand order
            return Self {
                left_src: right_src,
                right_src: left_src,
            };
        }
        Self {
            left_src,
            right_src,
        }
    }
}

impl Display for Cmp {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "cmp{} {}, {}",
            self.left_src.instruction_suffix(),
            self.left_src,
            self.right_src
        )
    }
}
