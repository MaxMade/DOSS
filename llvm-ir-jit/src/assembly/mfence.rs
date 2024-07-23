//! x86_64 `MFENCE` instruction

use core::fmt::Display;

use crate::assembly::condition::Condition;
use crate::assembly::instruction::AssemblyInstruction;
use crate::assembly::instruction::Prefix;
use crate::assembly::operand::Operands;
use crate::assembly::status_flags::StatusFlags;

/// `MFENCE` instruction
#[derive(Debug, Clone)]
pub struct MFence {
    prefix: Option<Prefix>,
}

impl MFence {
    /// Create a new `MFENCE` instruction.
    pub const fn new() -> Self {
        Self { prefix: None }
    }

    /// Create a new `MFENCE` instruction with [`Prefix`].
    pub const fn new_with_prefix(prefix: Prefix) -> Self {
        Self {
            prefix: Some(prefix),
        }
    }
}

impl Display for MFence {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(prefix) = self.prefix {
            write!(f, "{} ", prefix)?;
        }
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
