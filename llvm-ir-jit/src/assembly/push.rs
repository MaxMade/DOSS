//! x86_64 `PUSH` instruction

use core::fmt::Display;

use crate::assembly::operand::Operand;

/// `PUSH` instruction
#[derive(Debug, Clone)]
pub struct Push {
    operand: Operand,
}

impl Push {
    /// Create a new `PUSH` instruction.
    pub const fn new(operand: Operand) -> Self {
        Self { operand }
    }
}

impl Display for Push {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "push {}", self.operand)
    }
}
