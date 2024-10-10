//! x86_64 `CWD`/`CDQ`/`CQO` instruction

use core::fmt::Display;

use crate::assembly::condition::Condition;
use crate::assembly::instruction::AssemblyInstruction;
use crate::assembly::instruction::Prefix;
use crate::assembly::operand::Operands;
use crate::assembly::status_flags::StatusFlags;
use crate::debug::location::Location;

/// `CWD` instruction
#[derive(Debug, Clone)]
pub struct CWD {
    prefix: Option<Prefix>,

    debug_loc: Option<Location>,
}

impl CWD {
    /// Create a new `CWD` instruction.
    pub const fn new() -> Self {
        Self {
            prefix: None,
            debug_loc: None,
        }
    }

    /// Create a new `CWD` instruction with [`Prefix`].
    pub const fn new_with_prefix(prefix: Prefix) -> Self {
        Self {
            prefix: Some(prefix),
            debug_loc: None,
        }
    }
}

impl Display for CWD {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(prefix) = self.prefix {
            write!(f, "{} ", prefix)?;
        }
        write!(f, "cwd")
    }
}

impl AssemblyInstruction for CWD {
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

/// `CDQ` instruction
#[derive(Debug, Clone)]
pub struct CDQ {
    prefix: Option<Prefix>,
    debug_loc: Option<Location>,
}

impl CDQ {
    /// Create a new `CDQ` instruction.
    pub const fn new() -> Self {
        Self {
            prefix: None,
            debug_loc: None,
        }
    }

    /// Create a new `CDQ` instruction with [`Prefix`].
    pub const fn new_with_prefix(prefix: Prefix) -> Self {
        Self {
            prefix: Some(prefix),
            debug_loc: None,
        }
    }
}

impl Display for CDQ {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(prefix) = self.prefix {
            write!(f, "{} ", prefix)?;
        }
        write!(f, "cdq")
    }
}

impl AssemblyInstruction for CDQ {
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

/// `CQO` instruction
#[derive(Debug, Clone)]
pub struct CQO {
    prefix: Option<Prefix>,

    debug_loc: Option<Location>,
}

impl CQO {
    /// Create a new `CQO` instruction.
    pub const fn new() -> Self {
        Self {
            prefix: None,
            debug_loc: None,
        }
    }

    /// Create a new `CQO` instruction with [`Prefix`].
    pub const fn new_with_prefix(prefix: Prefix) -> Self {
        Self {
            prefix: Some(prefix),
            debug_loc: None,
        }
    }
}

impl Display for CQO {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(prefix) = self.prefix {
            write!(f, "{} ", prefix)?;
        }
        write!(f, "cqo")
    }
}

impl AssemblyInstruction for CQO {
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
