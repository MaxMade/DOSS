//! x86_64 `TEST` instruction

use core::fmt::Display;

use crate::assembly::condition::Condition;
use crate::assembly::instruction::AssemblyInstruction;
use crate::assembly::instruction::Prefix;
use crate::assembly::operand::Operand;
use crate::assembly::status_flags::StatusFlag;
use crate::assembly::status_flags::StatusFlags;
use crate::debug::location::Location;

/// `TEST` instruction
#[derive(Debug, Clone)]
pub struct Test {
    left_src: Operand,
    right_src: Operand,
    prefix: Option<Prefix>,

    debug_loc: Option<Location>,
}

impl Test {
    /// Create a new `TEST` instruction.
    pub const fn new(left_src: Operand, right_src: Operand) -> Self {
        Self {
            left_src,
            right_src,
            prefix: None,
            debug_loc: None,
        }
    }
    /// Create a new `TEST` instruction with [`Prefix`].
    pub const fn new_with_prefix(left_src: Operand, right_src: Operand) -> Self {
        Self {
            left_src,
            right_src,
            prefix: None,
            debug_loc: None,
        }
    }

    /// Get left [`Operand`].
    pub fn get_left_src(&self) -> &Operand {
        &self.left_src
    }

    /// Get right [`Operand`].
    pub fn get_right_src(&self) -> &Operand {
        &self.right_src
    }
}

impl Display for Test {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(prefix) = self.prefix {
            write!(f, "{} ", prefix)?;
        }
        write!(
            f,
            "test{} {}, {}",
            Operand::binary_instruction_suffix(&self.right_src, &self.left_src),
            self.right_src,
            self.left_src,
        )
    }
}

impl AssemblyInstruction for Test {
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

    fn get_dst(&self) -> Option<&Operand> {
        None
    }

    fn get_src(&self) -> Option<&Operand> {
        None
    }

    fn get_debug_loc(&self) -> Option<&Location> {
        self.debug_loc.as_ref()
    }

    fn set_debug_loc(&mut self, debug_loc: Option<Location>) {
        self.debug_loc = debug_loc;
    }
}
