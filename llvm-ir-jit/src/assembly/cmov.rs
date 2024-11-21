//! x86_64 `CMOVcc` instruction

use core::fmt::Display;

use crate::assembly::condition::Condition;
use crate::assembly::instruction::AssemblyInstruction;
use crate::assembly::instruction::Prefix;
use crate::assembly::operand::Operand;
use crate::assembly::status_flags::StatusFlags;
use crate::debug::location::Location;

/// `CMOVcc` instruction
#[derive(Debug, Clone)]
pub struct CMov {
    condition: Condition,
    src: Operand,
    dst: Operand,
    prefix: Option<Prefix>,

    debug_loc: Option<Location>,
}

impl CMov {
    /// Create a new `MOV` instruction.
    pub const fn new(src: Operand, dst: Operand, condition: Condition) -> Self {
        Self {
            condition,
            src,
            dst,
            prefix: None,
            debug_loc: None,
        }
    }

    /// Create a new `MOV` instruction with [`Prefix`].
    pub const fn new_with_prefix(
        src: Operand,
        dst: Operand,
        condition: Condition,
        prefix: Prefix,
    ) -> Self {
        Self {
            condition,
            src,
            dst,
            prefix: Some(prefix),
            debug_loc: None,
        }
    }
}

impl Display for CMov {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(prefix) = self.prefix {
            write!(f, "{} ", prefix)?;
        }
        write!(
            f,
            "cmov{}{} {}, {}",
            self.condition,
            Operand::binary_instruction_suffix(&self.src, &self.dst),
            self.src,
            self.dst
        )
    }
}

impl AssemblyInstruction for CMov {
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

    fn get_dst(&self) -> Option<&Operand> {
        Some(&self.dst)
    }

    fn get_src(&self) -> Option<&Operand> {
        Some(&self.src)
    }

    fn get_debug_loc(&self) -> Option<&Location> {
        self.debug_loc.as_ref()
    }

    fn set_debug_loc(&mut self, debug_loc: Option<Location>) {
        self.debug_loc = debug_loc;
    }
}
