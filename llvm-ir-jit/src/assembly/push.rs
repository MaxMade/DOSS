//! x86_64 `PUSH` instruction

use core::fmt::Display;

use crate::assembly::condition::Condition;
use crate::assembly::instruction::AssemblyInstruction;
use crate::assembly::instruction::Prefix;
use crate::assembly::operand::Operands;
use crate::assembly::status_flags::StatusFlags;
use crate::debug::location::Location;

/// `PUSH` instruction
#[derive(Debug, Clone)]
pub struct Push {
    operand: Operands,
    prefix: Option<Prefix>,

    debug_loc: Option<Location>,
}

impl Push {
    /// Create a new `PUSH` instruction.
    pub const fn new(operand: Operands) -> Self {
        Self {
            operand,
            prefix: None,
            debug_loc: None,
        }
    }

    /// Create a new `PUSH` instruction with [`Prefix`].
    pub const fn new_with_prefix(operand: Operands, prefix: Prefix) -> Self {
        Self {
            operand,
            prefix: Some(prefix),
            debug_loc: None,
        }
    }
}

impl Display for Push {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(prefix) = self.prefix {
            write!(f, "{} ", prefix)?;
        }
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
    fn get_prefix(&self) -> Option<Prefix> {
        self.prefix.clone()
    }
    fn get_condition(&self) -> Option<Condition> {
        None
    }

    fn get_dst(&self) -> Option<&Operands> {
        None
    }

    fn get_src(&self) -> Option<&Operands> {
        Some(&self.operand)
    }

    fn get_debug_loc(&self) -> Option<&Location> {
        self.debug_loc.as_ref()
    }

    fn set_debug_loc(&mut self, debug_loc: Option<Location>) {
        self.debug_loc = debug_loc;
    }
}
