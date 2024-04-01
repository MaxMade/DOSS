//! x86_64 `CALL` instruction

use core::fmt::Display;

use crate::assembly::condition::Condition;
use crate::assembly::instruction::AssemblyInstruction;
use crate::assembly::operand::Operands;
use crate::assembly::status_flags::StatusFlags;

/// `CALL` instruction
#[derive(Debug, Clone)]
pub struct Call {
    target: Operands,
}

impl Call {
    /// Create a new `CALL` instruction.
    pub const fn new(target: Operands) -> Self {
        Self { target }
    }
}

impl Display for Call {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Operands::Register(phys_reg) = self.target {
            write!(f, "call *{}", phys_reg)
        } else {
            write!(f, "call {}", self.target)
        }
    }
}

impl AssemblyInstruction for Call {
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
