//! x86_64 `CALL` instruction

use core::fmt::Display;

use crate::assembly::condition::Condition;
use crate::assembly::instruction::AssemblyInstruction;
use crate::assembly::instruction::Prefix;
use crate::assembly::operand::Operands;
use crate::assembly::status_flags::StatusFlags;
use crate::debug::location::Location;

/// `CALL` instruction
#[derive(Debug, Clone)]
pub struct Call {
    target: Operands,
    prefix: Option<Prefix>,

    debug_loc: Option<Location>,
}

impl Call {
    /// Create a new `CALL` instruction.
    pub const fn new(target: Operands) -> Self {
        Self {
            target,
            prefix: None,
            debug_loc: None,
        }
    }

    /// Create a new `Call` instruction with [`Prefix`].
    pub const fn new_with_prefix(target: Operands, prefix: Prefix) -> Self {
        Self {
            target,
            prefix: Some(prefix),
            debug_loc: None,
        }
    }

    /// Get target [`Operand`](Operands).
    pub fn get_target(&self) -> &Operands {
        &self.target
    }

    /// Set target [`Operand`](Operands).
    pub fn set_target(&mut self, target: Operands) {
        self.target = target;
    }
}

impl Display for Call {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(prefix) = self.prefix {
            write!(f, "{} ", prefix)?;
        }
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
        None
    }

    fn get_debug_loc(&self) -> Option<&Location> {
        self.debug_loc.as_ref()
    }

    fn set_debug_loc(&mut self, debug_loc: Option<Location>) {
        self.debug_loc = debug_loc;
    }
}
