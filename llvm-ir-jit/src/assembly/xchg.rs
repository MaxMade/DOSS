//! x86_64 `XCHG` instruction

use core::fmt::Display;

use crate::assembly::condition::Condition;
use crate::assembly::instruction::AssemblyInstruction;
use crate::assembly::operand::Operands;
use crate::assembly::status_flags::StatusFlags;

/// `XCHG` instruction
#[derive(Debug, Clone)]
pub struct XChg {
    src: Operands,
    dst: Operands,
}

impl XChg {
    /// Create a new `XCHG` instruction.
    pub const fn new(src: Operands, dst: Operands) -> Self {
        Self { src, dst }
    }
}

impl Display for XChg {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "xchg {}, {}", self.src, self.dst)
    }
}

impl AssemblyInstruction for XChg {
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
        Some(self.dst.clone())
    }

    fn get_src(&self) -> Option<Operands> {
        Some(self.src.clone())
    }
}
