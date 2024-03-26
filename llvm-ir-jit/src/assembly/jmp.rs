//! x86_64 `JMP`/`JMPcc` instruction

use core::fmt::Display;

use crate::assembly::condition::Condition;
use crate::assembly::instruction::AssemblyInstruction;
use crate::assembly::operand::Operands;
use crate::assembly::status_flags::StatusFlags;

/// `JMP`/`JMPcc` instruction
#[derive(Debug, Clone)]
pub struct Jmp {
    operand: Operands,
    condition: Option<Condition>,
}

impl Jmp {
    /// Create a new `JMP` instruction.
    pub const fn new(operand: Operands, condition: Option<Condition>) -> Self {
        Self { operand, condition }
    }
}

impl Display for Jmp {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(condition) = self.condition {
            write!(f, "j{} {}", condition, self.operand)
        } else {
            write!(f, "jmp {}", self.operand)
        }
    }
}

impl AssemblyInstruction for Jmp {
    fn modified_flags(&self) -> StatusFlags {
        StatusFlags::empty()
    }
}
