//! x86_64 `CWD`/`CDQ`/`CQO` instruction

use core::fmt::Display;

use crate::assembly::condition::Condition;
use crate::assembly::instruction::AssemblyInstruction;
use crate::assembly::operand::Operands;
use crate::assembly::status_flags::StatusFlags;

/// `CWD` instruction
#[derive(Debug, Clone)]
pub struct CWD {}

impl CWD {
    /// Create a new `CWD` instruction.
    pub const fn new() -> Self {
        let cltd = Self {};
        cltd
    }
}

impl Display for CWD {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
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

/// `CDQ` instruction
#[derive(Debug, Clone)]
pub struct CDQ {}

impl CDQ {
    /// Create a new `CDQ` instruction.
    pub const fn new() -> Self {
        let cltd = Self {};
        cltd
    }
}

impl Display for CDQ {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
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

/// `CQO` instruction
#[derive(Debug, Clone)]
pub struct CQO {}

impl CQO {
    /// Create a new `CQO` instruction.
    pub const fn new() -> Self {
        let cltd = Self {};
        cltd
    }
}

impl Display for CQO {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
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
