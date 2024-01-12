//! x86_64 `POP` instruction

use core::fmt::Display;

use crate::assembly::operand::Operand;

/// `POP` instruction
#[derive(Debug, Clone)]
pub struct Pop {
    operand: Operand,
}

impl Pop {
    /// Create a new `POP` instruction.
    pub const fn new(operand: Operand) -> Self {
        Self { operand }
    }
}

impl Display for Pop {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "pop {}", self.operand)
    }
}
