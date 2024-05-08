//! x86_64 `MFENCE` instruction

use core::fmt::Display;

use crate::assembly::condition::Condition;
use crate::assembly::instruction::AssemblyInstruction;
use crate::assembly::operand::Operands;
use crate::assembly::status_flags::StatusFlags;

/// `MFENCE` instruction
#[derive(Debug, Clone)]
pub struct MFence {}

impl MFence {
    /// Create a new `MFENCE` instruction.
    pub const fn new() -> Self {
        let ret = Self {};
        ret
    }
}

impl Display for MFence {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "mfence")
    }
}

impl AssemblyInstruction for MFence {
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
