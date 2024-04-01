//! x86_64 `PUSH` instruction

use core::fmt::Display;

use crate::assembly::condition::Condition;
use crate::assembly::instruction::AssemblyInstruction;
use crate::assembly::operand::Operands;
use crate::assembly::status_flags::StatusFlags;

/// `PUSH` instruction
#[derive(Debug, Clone)]
pub struct Push {
    operand: Operands,
}

impl Push {
    /// Create a new `PUSH` instruction.
    pub const fn new(operand: Operands) -> Self {
        Self { operand }
    }
}

impl Display for Push {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "push{} {}",
            Operands::unary_instruction_suffix(&self.operand),
            self.operand
        )
    }
}

impl AssemblyInstruction for Push {
    fn modifies_flags(&self) -> StatusFlags {
        StatusFlags::empty()
    }

    fn requires_flags(&self) -> StatusFlags {
        StatusFlags::empty()
    }
    fn get_condition(&self) -> Option<Condition> {
        None
    }

    fn get_dst(&self) -> Option<Operands> {
        None
    }

    fn get_src(&self) -> Option<Operands> {
        None
    }
}
