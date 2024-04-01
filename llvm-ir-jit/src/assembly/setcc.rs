//! x86_64 `SETCC` instructions

use core::fmt::Display;

use crate::assembly::condition::Condition;
use crate::assembly::instruction::AssemblyInstruction;
use crate::assembly::operand::Operands;
use crate::assembly::status_flags::StatusFlags;

/// `SETCC` instruction
#[derive(Debug, Clone)]
pub struct SetCC {
    dst: Operands,
    condition: Condition,
}

impl SetCC {
    /// Create a new `SETCC` instruction.
    pub const fn new(condition: Condition, dst: Operands) -> Self {
        Self { dst, condition }
    }
}

impl Display for SetCC {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "set{} {}", self.condition, self.dst)
    }
}

impl AssemblyInstruction for SetCC {
    fn modifies_flags(&self) -> StatusFlags {
        StatusFlags::empty()
    }

    fn requires_flags(&self) -> StatusFlags {
        StatusFlags::from(self.condition)
    }

    fn get_condition(&self) -> Option<Condition> {
        Some(self.condition)
    }

    fn get_dst(&self) -> Option<Operands> {
        Some(self.dst.clone())
    }

    fn get_src(&self) -> Option<Operands> {
        None
    }
}
