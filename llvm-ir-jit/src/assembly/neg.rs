//! x86_64 `NEG` instruction

use core::fmt::Display;

use crate::assembly::condition::Condition;
use crate::assembly::instruction::AssemblyInstruction;
use crate::assembly::instruction::Prefix;
use crate::assembly::operand::Operands;
use crate::assembly::status_flags::StatusFlags;
use crate::debug::location::Location;

/// `NEG` instruction
#[derive(Debug, Clone)]
pub struct Neg {
    operand: Operands,
    prefix: Option<Prefix>,

    debug_loc: Option<Location>,
}

impl Neg {
    /// Create a new `NEG` instruction.
    pub const fn new(operand: Operands) -> Self {
        Self {
            operand,
            prefix: None,
            debug_loc: None,
        }
    }
    /// Create a new `NEG` instruction with [`Prefix`].
    pub const fn new_with_prefix(operand: Operands, prefix: Prefix) -> Self {
        Self {
            operand,
            prefix: Some(prefix),
            debug_loc: None,
        }
    }
}

impl Display for Neg {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(prefix) = self.prefix {
            write!(f, "{} ", prefix)?;
        }
        write!(
            f,
            "neg{} {}",
            Operands::unary_instruction_suffix(&self.operand),
            self.operand
        )
    }
}

impl AssemblyInstruction for Neg {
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
