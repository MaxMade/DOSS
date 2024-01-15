//! x86_64 `MOV` instruction

use core::fmt::Display;

use crate::assembly::operand::Operand;
use crate::assembly::operand::Operands;

/// `MOV` instruction
#[derive(Debug, Clone)]
pub struct Mov {
    src: Operands,
    dst: Operands,
}

impl Mov {
    /// Create a new `MOV` instruction.
    pub const fn new(src: Operands, dst: Operands) -> Self {
        Self { src, dst }
    }
}

impl Display for Mov {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "mov{} {}, {}",
            self.src.instruction_suffix(),
            self.src,
            self.dst
        )
    }
}
