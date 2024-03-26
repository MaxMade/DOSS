//! x86_64 `RET` instruction

use core::fmt::Display;

use crate::assembly::instruction::AssemblyInstruction;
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
    fn modified_flags(&self) -> StatusFlags {
        StatusFlags::empty()
    }
}
