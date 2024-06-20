//! x86_64 `INTx` instructions

use core::fmt::Display;

use crate::assembly::condition::Condition;
use crate::assembly::instruction::AssemblyInstruction;
use crate::assembly::operand::Immediate;
use crate::assembly::operand::Operands;
use crate::assembly::status_flags::StatusFlags;

/// `INT` instruction
#[derive(Debug, Clone)]
pub struct Int {
    src: Immediate,
}

impl Int {
    /// Create a new `INT0` instruction.
    pub const fn new(vector: Immediate) -> Self {
        Self { src: vector }
    }
}

impl Display for Int {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "int {}", self.src)
    }
}

impl AssemblyInstruction for Int {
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
        Some(Operands::Immediate(self.src))
    }
}

/// `INT0` instruction
#[derive(Debug, Clone)]
pub struct Int0 {}

impl Int0 {
    /// Create a new `INT0` instruction.
    pub const fn new() -> Self {
        Self {}
    }
}

impl Display for Int0 {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "int0")
    }
}

impl AssemblyInstruction for Int0 {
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

/// `INT1` instruction
#[derive(Debug, Clone)]
pub struct Int1 {}

impl Int1 {
    /// Create a new `INT1` instruction.
    pub const fn new() -> Self {
        Self {}
    }
}

impl Display for Int1 {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "int1")
    }
}

impl AssemblyInstruction for Int1 {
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

/// `INT3` instruction
#[derive(Debug, Clone)]
pub struct Int3 {}

impl Int3 {
    /// Create a new `INT3` instruction.
    pub const fn new() -> Self {
        Self {}
    }
}

impl Display for Int3 {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "int3")
    }
}

impl AssemblyInstruction for Int3 {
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
