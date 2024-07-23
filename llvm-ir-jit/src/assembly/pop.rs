//! x86_64 `POP` instruction

use core::fmt::Display;

use crate::assembly::condition::Condition;
use crate::assembly::instruction::AssemblyInstruction;
use crate::assembly::instruction::Prefix;
use crate::assembly::operand::Operands;
use crate::assembly::status_flags::StatusFlags;

/// `POP` instruction
#[derive(Debug, Clone)]
pub struct Pop {
    operand: Operands,
    prefix: Option<Prefix>,
}

impl Pop {
    /// Create a new `POP` instruction.
    pub const fn new(operand: Operands) -> Self {
        Self {
            operand,
            prefix: None,
        }
    }

    /// Create a new `POP` instruction with [`Prefix].
    pub const fn new_with_prefix(operand: Operands, prefix: Prefix) -> Self {
        Self {
            operand,
            prefix: Some(prefix),
        }
    }
}

impl Display for Pop {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(prefix) = self.prefix {
            write!(f, "{} ", prefix)?;
        }
        write!(
            f,
            "pop{} {}",
            Operands::unary_instruction_suffix(&self.operand),
            self.operand
        )
    }
}

impl AssemblyInstruction for Pop {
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
