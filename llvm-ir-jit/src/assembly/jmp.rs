//! x86_64 `JMP`/`JMPcc` instruction

use core::fmt::Display;

use crate::assembly::condition::Condition;
use crate::assembly::instruction::AssemblyInstruction;
use crate::assembly::instruction::Prefix;
use crate::assembly::operand::Operands;
use crate::assembly::status_flags::StatusFlags;
use crate::debug::location::Location;

/// `JMP`/`JMPcc` instruction
#[derive(Debug, Clone)]
pub struct Jmp {
    operand: Operands,
    condition: Option<Condition>,
    prefix: Option<Prefix>,

    debug_loc: Option<Location>,
}

impl Jmp {
    /// Create a new `JMP` instruction.
    pub const fn new(operand: Operands, condition: Option<Condition>) -> Self {
        Self {
            operand,
            condition,
            prefix: None,
            debug_loc: None,
        }
    }

    /// Create a new `JMP` instruction with [`Prefix`].
    pub const fn new_with_prefix(
        operand: Operands,
        condition: Option<Condition>,
        prefix: Prefix,
    ) -> Self {
        Self {
            operand,
            condition,
            prefix: Some(prefix),
            debug_loc: None,
        }
    }
}

impl Display for Jmp {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(prefix) = self.prefix {
            write!(f, "{} ", prefix)?;
        }
        if let Some(condition) = self.condition {
            write!(f, "j{} {}", condition, self.operand)
        } else {
            write!(f, "jmp {}", self.operand)
        }
    }
}

impl AssemblyInstruction for Jmp {
    fn modifies_flags(&self) -> StatusFlags {
        StatusFlags::empty()
    }

    fn requires_flags(&self) -> StatusFlags {
        if let Some(condition) = self.condition {
            return StatusFlags::from(condition);
        }

        StatusFlags::empty()
    }

    fn get_prefix(&self) -> Option<Prefix> {
        self.prefix.clone()
    }
    fn get_condition(&self) -> Option<Condition> {
        self.condition
    }

    fn get_dst(&self) -> Option<&Operands> {
        None
    }

    fn get_src(&self) -> Option<&Operands> {
        Some(&self.operand)
    }

    fn get_debug_loc(&self) -> Option<&Location> {
        self.debug_loc.as_ref()
    }

    fn set_debug_loc(&mut self, debug_loc: Option<Location>) {
        self.debug_loc = debug_loc;
    }
}
