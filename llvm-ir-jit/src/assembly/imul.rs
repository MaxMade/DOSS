//! x86_64 `IMUL` instruction

use core::fmt::Display;

use crate::assembly::condition::Condition;
use crate::assembly::instruction::AssemblyInstruction;
use crate::assembly::instruction::Prefix;
use crate::assembly::operand::Operands;
use crate::assembly::status_flags::StatusFlag;
use crate::assembly::status_flags::StatusFlags;
use crate::debug::location::Location;

/// `IMUL` instruction
#[derive(Debug, Clone)]
pub struct IMul {
    src: Operands,
    dst: Operands,
    prefix: Option<Prefix>,

    debug_loc: Option<Location>,
}

impl IMul {
    /// Create a new unary `IMUL` instruction.
    pub const fn new(src: Operands, dst: Operands) -> Self {
        Self {
            src,
            dst,
            prefix: None,
            debug_loc: None,
        }
    }

    /// Create a new unary `IMUL` instruction with [`Prefix`].
    pub const fn new_with_prefix(src: Operands, dst: Operands, prefix: Prefix) -> Self {
        Self {
            src,
            dst,
            prefix: Some(prefix),
            debug_loc: None,
        }
    }
}

impl Display for IMul {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(prefix) = self.prefix {
            write!(f, "{} ", prefix)?;
        }
        if let Operands::Immediate(_) = self.src {
            write!(
                f,
                "imul{} {}, {}, {}",
                Operands::binary_instruction_suffix(&self.src, &self.dst),
                self.src,
                self.dst,
                self.dst
            )
        } else {
            write!(
                f,
                "imul{} {}, {}",
                Operands::binary_instruction_suffix(&self.src, &self.dst),
                self.src,
                self.dst
            )
        }
    }
}

impl AssemblyInstruction for IMul {
    fn modifies_flags(&self) -> StatusFlags {
        StatusFlag::Overflow
            | StatusFlag::Sign
            | StatusFlag::Zero
            | StatusFlag::Auxiliary
            | StatusFlag::Carry
            | StatusFlag::Parity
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
        Some(&self.dst)
    }

    fn get_src(&self) -> Option<&Operands> {
        Some(&self.src)
    }

    fn get_debug_loc(&self) -> Option<&Location> {
        self.debug_loc.as_ref()
    }

    fn set_debug_loc(&mut self, debug_loc: Option<Location>) {
        self.debug_loc = debug_loc;
    }
}
