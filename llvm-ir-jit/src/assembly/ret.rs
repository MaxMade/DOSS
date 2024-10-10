//! x86_64 `RET` instruction

use core::fmt::Display;

use crate::assembly::condition::Condition;
use crate::assembly::instruction::AssemblyInstruction;
use crate::assembly::instruction::Prefix;
use crate::assembly::operand::Operands;
use crate::assembly::status_flags::StatusFlags;
use crate::debug::location::Location;

/// `RET` instruction
#[derive(Debug, Clone)]
pub struct Ret {
    prefix: Option<Prefix>,

    debug_loc: Option<Location>,
}

impl Ret {
    /// Create a new `RET` instruction.
    pub const fn new() -> Self {
        Self {
            prefix: None,
            debug_loc: None,
        }
    }

    /// Create a new `RET` instruction with [`Prefix`].
    pub const fn new_with_prefix(prefix: Prefix) -> Self {
        Self {
            prefix: Some(prefix),
            debug_loc: None,
        }
    }
}

impl Display for Ret {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(prefix) = self.prefix {
            write!(f, "{} ", prefix)?;
        }
        write!(f, "ret")
    }
}

impl AssemblyInstruction for Ret {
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
