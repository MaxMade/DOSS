//! x86_64 `CMOVcc` instruction

use core::fmt::Display;

use crate::assembly::condition::Condition;
use crate::assembly::operand::Operand;
use crate::assembly::operand::Operands;

/// `CMOVcc` instruction
#[derive(Debug, Clone)]
pub struct CMov {
    condition: Condition,
    src: Operands,
    dst: Operands,
}

impl CMov {
    /// Create a new `MOV` instruction.
    pub const fn new(src: Operands, dst: Operands, condition: Condition) -> Self {
        Self {
            condition,
            src,
            dst,
        }
    }
}

impl Display for CMov {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "cmov{}{} {}, {}",
            self.condition,
            self.src.instruction_suffix(),
            self.src,
            self.dst
        )
    }
}
