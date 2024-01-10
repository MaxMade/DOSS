//! x86_64 `MOV` instruction

use core::fmt::Display;

use crate::assembly::operand::Operand;

/// `MOV` instruction
#[derive(Debug, Clone)]
pub struct Mov {
    src: Operand,
    dst: Operand,
}

impl Mov {
    /// Create a new `MOV` instruction.
    pub const fn new(src: Operand, dst: Operand) -> Self {
        Self { src, dst }
    }
}

impl Display for Mov {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "mov {}, {}", self.src, self.dst)
    }
}
