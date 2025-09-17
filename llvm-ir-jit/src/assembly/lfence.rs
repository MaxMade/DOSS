//! x86_64 `LFENCE` instruction

use core::fmt::Display;

use crate::assembly::condition::Condition;
use crate::assembly::instruction::AssemblyInstruction;
use crate::assembly::instruction::Prefix;
use crate::assembly::operand::Operand;
use crate::assembly::status_flags::StatusFlags;
use crate::debug::location::Location;

/// `LFENCE` instruction
#[derive(Debug, Clone)]
pub struct LFence {
    prefix: Option<Prefix>,

    debug_loc: Option<Location>,
}

impl LFence {
    /// Create a new `LFENCE` instruction.
    pub const fn new() -> Self {
        Self {
            prefix: None,
            debug_loc: None,
        }
    }

    /// Create a new `LFENCE` instruction with [`Prefix`].
    pub const fn new_with_prefix(prefix: Prefix) -> Self {
        Self {
            prefix: Some(prefix),
            debug_loc: None,
        }
    }
}

impl Display for LFence {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(prefix) = self.prefix {
            write!(f, "{} ", prefix)?;
        }
        write!(f, "lfence")
    }
}

impl AssemblyInstruction for LFence {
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

    fn get_dst(&self) -> Option<&Operand> {
        None
    }

    fn get_src(&self) -> Option<&Operand> {
        None
    }

    fn get_debug_loc(&self) -> Option<&Location> {
        self.debug_loc.as_ref()
    }

    fn set_debug_loc(&mut self, debug_loc: Option<Location>) {
        self.debug_loc = debug_loc;
    }
}
