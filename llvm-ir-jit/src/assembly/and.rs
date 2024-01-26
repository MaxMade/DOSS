//! x86_64 `AND` instruction

use core::fmt::Display;

use crate::assembly::operand::Operand;
use crate::assembly::operand::Operands;

/// `AND` instruction
#[derive(Debug, Clone)]
pub struct And {
    src: Operands,
    dst: Operands,
}

impl And {
    /// Create a new `AND` instruction.
    pub const fn new(src: Operands, dst: Operands) -> Self {
        Self { src, dst }
    }
}

impl Display for And {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "and{} {}, {}",
            self.src.instruction_suffix(),
            self.src,
            self.dst
        )
    }
}
