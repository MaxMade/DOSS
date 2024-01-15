//! x86_64 `ADD` instruction

use core::fmt::Display;

use crate::assembly::operand::Operand;
use crate::assembly::operand::Operands;

/// `ADD` instruction
#[derive(Debug, Clone)]
pub struct Add {
    src: Operands,
    dst: Operands,
}

impl Add {
    /// Create a new `ADD` instruction.
    pub const fn new(src: Operands, dst: Operands) -> Self {
        Self { src, dst }
    }
}

impl Display for Add {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "add{} {}, {}",
            self.src.instruction_suffix(),
            self.src,
            self.dst
        )
    }
}
