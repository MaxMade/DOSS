//! x86_64 `SETCC` instructions

use core::fmt::Display;

use crate::assembly::condition::Condition;
use crate::assembly::instruction::AssemblyInstruction;
use crate::assembly::instruction::Prefix;
use crate::assembly::operand::Operands;
use crate::assembly::status_flags::StatusFlags;
use crate::debug::location::Location;

/// `SETCC` instruction
#[derive(Debug, Clone)]
pub struct SetCC {
    dst: Operands,
    condition: Condition,
    prefix: Option<Prefix>,

    debug_loc: Option<Location>,
}

impl SetCC {
    /// Create a new `SETCC` instruction.
    pub const fn new(condition: Condition, dst: Operands) -> Self {
        Self {
            dst,
            condition,
            prefix: None,
            debug_loc: None,
        }
    }

    /// Create a new `SETCC` instruction with [`Prefix`].
    pub const fn new_with_prefix(condition: Condition, dst: Operands, prefix: Prefix) -> Self {
        Self {
            dst,
            condition,
            prefix: Some(prefix),
            debug_loc: None,
        }
    }
}

impl Display for SetCC {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(prefix) = self.prefix {
            write!(f, "{} ", prefix)?;
        }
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

    fn get_prefix(&self) -> Option<Prefix> {
        self.prefix.clone()
    }
    fn get_condition(&self) -> Option<Condition> {
        Some(self.condition)
    }

    fn get_dst(&self) -> Option<&Operands> {
        Some(&self.dst)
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
