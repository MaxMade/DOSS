//! x86_64 `POP` instruction

use core::fmt::Display;

use crate::assembly::operand::Operand;
use crate::assembly::operand::Operands;

/// `POP` instruction
#[derive(Debug, Clone)]
pub struct Pop {
    operand: Operands,
}

impl Pop {
    /// Create a new `POP` instruction.
    pub const fn new(operand: Operands) -> Self {
        Self { operand }
    }
}

impl Display for Pop {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "pop{} {}",
            self.operand.instruction_suffix(),
            self.operand
        )
    }
}
