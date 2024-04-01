//! x86_64 `RET` instruction

use core::fmt::Display;

use crate::assembly::condition::Condition;
use crate::assembly::instruction::AssemblyInstruction;
use crate::assembly::operand::Operands;
use crate::assembly::status_flags::StatusFlags;

/// `RET` instruction
#[derive(Debug, Clone)]
pub struct Ret {}

impl Ret {
    /// Create a new `RET` instruction.
    pub const fn new() -> Self {
        let ret = Self {};
        ret
    }
}

impl Display for Ret {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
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
