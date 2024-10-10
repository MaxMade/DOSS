//! x86_64 `CMP` instruction

use core::fmt::Display;

use crate::assembly::condition::Condition;
use crate::assembly::instruction::AssemblyInstruction;
use crate::assembly::instruction::Prefix;
use crate::assembly::operand::Operands;
use crate::assembly::status_flags::StatusFlag;
use crate::assembly::status_flags::StatusFlags;
use crate::debug::location::Location;

/// `CMP` instruction
#[derive(Debug, Clone)]
pub struct Cmp {
    left_src: Operands,
    right_src: Operands,
    prefix: Option<Prefix>,

    debug_loc: Option<Location>,
}

impl Cmp {
    /// Create a new `CMP` instruction.
    pub const fn new(left_src: Operands, right_src: Operands) -> Self {
        Self {
            left_src,
            right_src,
            prefix: None,
            debug_loc: None,
        }
    }
    /// Create a new `CMP` instruction with [`Prefix`].
    pub const fn new_with_prefix(left_src: Operands, right_src: Operands) -> Self {
        Self {
            left_src,
            right_src,
            prefix: None,
            debug_loc: None,
        }
    }

    /// Get left [`Operand`](Operands).
    pub fn get_left_src(&self) -> &Operands {
        &self.left_src
    }

    /// Get right [`Operand`](Operands).
    pub fn get_right_src(&self) -> &Operands {
        &self.right_src
    }
}

impl Display for Cmp {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(prefix) = self.prefix {
            write!(f, "{} ", prefix)?;
        }
        write!(
            f,
            "cmp{} {}, {}",
            Operands::binary_instruction_suffix(&self.left_src, &self.left_src),
            self.right_src,
            self.left_src,
        )
    }
}

impl AssemblyInstruction for Cmp {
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
