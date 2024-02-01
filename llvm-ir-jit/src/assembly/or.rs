//! x86_64 `OR` instruction

use core::fmt::Display;

use crate::assembly::operand::Operand;
use crate::assembly::operand::Operands;

/// `OR` instruction
#[derive(Debug, Clone)]
pub struct Or {
    src: Operands,
    dst: Operands,
}

impl Or {
    /// Create a new `OR` instruction.
    pub const fn new(src: Operands, dst: Operands) -> Self {
        Self { src, dst }
    }
}

impl Display for Or {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "or{} {}, {}",
            self.src.instruction_suffix(),
            self.src,
            self.dst
        )
    }
}
