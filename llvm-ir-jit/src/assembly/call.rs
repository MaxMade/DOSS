//! x86_64 `CALL` instruction

use core::fmt::Display;

use crate::assembly::operand::Operand;
use crate::assembly::operand::Operands;

/// `CALL` instruction
#[derive(Debug, Clone)]
pub struct Call {
    target: Operands,
}

impl Call {
    /// Create a new `CALL` instruction.
    pub const fn new(target: Operands) -> Self {
        Self { target }
    }
}

impl Display for Call {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "call{} {}",
            self.target.instruction_suffix(),
            self.target
        )
    }
}
