//! x86_64 `LEA` instructions

use core::fmt::Display;

use crate::assembly::condition::Condition;
use crate::assembly::instruction::AssemblyInstruction;
use crate::assembly::instruction::Prefix;
use crate::assembly::operand::Operands;
use crate::assembly::status_flags::StatusFlags;

/// `LEA` instruction
#[derive(Debug, Clone)]
pub struct Lea {
    src: Operands,
    dst: Operands,
    prefix: Option<Prefix>,
}

impl Lea {
    /// Create a new `LEA` instruction.
    pub const fn new(src: Operands, dst: Operands) -> Self {
        Self {
            src,
            dst,
            prefix: None,
        }
    }

    /// Create a new `LEA` instruction with [`Prefix`].
    pub const fn new_with_prefix(src: Operands, dst: Operands, prefix: Prefix) -> Self {
        Self {
            src,
            dst,
            prefix: Some(prefix),
        }
    }
}

impl Display for Lea {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(prefix) = self.prefix {
            write!(f, "{} ", prefix)?;
        }
        write!(f, "lea {}, {}", self.src, self.dst)
    }
}

impl AssemblyInstruction for Lea {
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
