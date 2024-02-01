//! x86_64 `XOR` instruction

use core::fmt::Display;

use crate::assembly::operand::Operand;
use crate::assembly::operand::Operands;

/// `XOR` instruction
#[derive(Debug, Clone)]
pub struct Xor {
    src: Operands,
    dst: Operands,
}

impl Xor {
    /// Create a new `XOR` instruction.
    pub const fn new(src: Operands, dst: Operands) -> Self {
        Self { src, dst }
    }
}

impl Display for Xor {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "xor{} {}, {}",
            self.src.instruction_suffix(),
            self.src,
            self.dst
        )
    }
}
