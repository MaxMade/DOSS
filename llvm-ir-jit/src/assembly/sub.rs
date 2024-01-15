//! x86_64 `SUB` instruction

use core::fmt::Display;

use crate::assembly::operand::Operand;
use crate::assembly::operand::Operands;

/// `SUB` instruction
#[derive(Debug, Clone)]
pub struct Sub {
    src: Operands,
    dst: Operands,
}

impl Sub {
    /// Create a new `SUB` instruction.
    pub const fn new(src: Operands, dst: Operands) -> Self {
        Self { src, dst }
    }
}

impl Display for Sub {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "sub{} {}, {}",
            self.src.instruction_suffix(),
            self.src,
            self.dst
        )
    }
}
