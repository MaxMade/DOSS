//! x86_64 `CMP` instruction

use core::fmt::Display;

use crate::assembly::condition::Condition;
use crate::assembly::instruction::AssemblyInstruction;
use crate::assembly::operand::Operands;
use crate::assembly::status_flags::StatusFlag;
use crate::assembly::status_flags::StatusFlags;

/// `CMP` instruction
#[derive(Debug, Clone)]
pub struct Cmp {
    left_src: Operands,
    right_src: Operands,
}

impl Cmp {
    /// Create a new `CMP` instruction.
    pub const fn new(left_src: Operands, right_src: Operands) -> Self {
        Self {
            left_src,
            right_src,
        }
    }
}

impl Display for Cmp {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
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
