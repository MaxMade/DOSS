//! x86_64 `LEA` instructions

use core::fmt::Display;

use crate::assembly::operand::Operands;

/// `LEA` instruction
#[derive(Debug, Clone)]
pub struct Lea {
    src: Operands,
    dst: Operands,
}

impl Lea {
    /// Create a new `LEA` instruction.
    pub const fn new(src: Operands, dst: Operands) -> Self {
        Self { src, dst }
    }
}

impl Display for Lea {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "lea {}, {}", self.src, self.dst)
    }
}
