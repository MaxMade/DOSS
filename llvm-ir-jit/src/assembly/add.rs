//! x86_64 `ADD` instruction

use core::fmt::Display;

use crate::assembly::operand::Operand;

/// `ADD` instruction
#[derive(Debug, Clone)]
pub struct Add {
    src: Operand,
    dst: Operand,
}

impl Add {
    /// Create a new `ADD` instruction.
    pub const fn new(src: Operand, dst: Operand) -> Self {
        Self { src, dst }
    }
}

impl Display for Add {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "add {}, {}", self.src, self.dst)
    }
}
