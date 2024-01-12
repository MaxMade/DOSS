//! x86_64 `SUB` instruction

use core::fmt::Display;

use crate::assembly::operand::Operand;

/// `SUB` instruction
#[derive(Debug, Clone)]
pub struct Sub {
    src: Operand,
    dst: Operand,
}

impl Sub {
    /// Create a new `SUB` instruction.
    pub const fn new(src: Operand, dst: Operand) -> Self {
        Self { src, dst }
    }
}

impl Display for Sub {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "sub {}, {}", self.src, self.dst)
    }
}
