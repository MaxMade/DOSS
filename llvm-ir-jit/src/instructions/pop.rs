//! `POP` instruction

use core::fmt::Display;

use crate::instructions::instruction::InstructionIndex;
use crate::instructions::instruction::LoweredInstruction;
use crate::instructions::operand::Operand;

/// `POP` instructions
#[derive(Debug, Clone)]
pub struct Pop {
    idx: InstructionIndex,

    /// Source operand.
    dst: Operand,
}

impl Display for Pop {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "pop {}", self.dst)
    }
}

impl Pop {
    /// Create a new lowered `Pop` instruction.
    pub const fn new(dst: Operand) -> Self {
        Self {
            idx: InstructionIndex::new(0),
            dst,
        }
    }

    /// Set destination operand
    pub fn set_dst(&mut self, dst: Operand) {
        self.dst = dst;
    }
}

impl LoweredInstruction for Pop {
    fn is_terminator(&self) -> bool {
        false
    }

    fn get_idx(&self) -> InstructionIndex {
        self.idx
    }

    fn set_idx(&mut self, idx: InstructionIndex) {
        self.idx = idx;
    }

    fn get_dst(&self) -> Option<Operand> {
        Some(self.dst.clone())
    }

    fn get_left_src(&self) -> Option<Operand> {
        None
    }

    fn get_right_src(&self) -> Option<Operand> {
        None
    }

    fn get_src(&self) -> Option<Operand> {
        None
    }
}
