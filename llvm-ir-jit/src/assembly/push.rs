//! x86_64 `PUSH` instruction

use core::fmt::Display;

use crate::assembly::operand::Operand;
use crate::assembly::operand::Operands;

/// `PUSH` instruction
#[derive(Debug, Clone)]
pub struct Push {
    operand: Operands,
}

impl Push {
    /// Create a new `PUSH` instruction.
    pub const fn new(operand: Operands) -> Self {
        Self { operand }
    }
}

impl Display for Push {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "push{} {}",
            self.operand.instruction_suffix(),
            self.operand
        )
    }
}
