//! `ADD` instruction

use core::fmt::Display;

use crate::instructions::instruction::LoweredInstruction;
use crate::instructions::operand::Operand;

/// `ADD` instructions
#[derive(Debug, Clone)]
pub struct Add {
    pub idx: usize,

    /// Source operand.
    pub src: Operand,
    /// Destination operand.
    pub dst: Operand,
}

impl Display for Add {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "add {}, {}", self.src, self.dst)
    }
}

impl LoweredInstruction for Add {
    fn is_terminator(&self) -> bool {
        false
    }

    fn get_idx(&self) -> usize {
        self.idx
    }

    fn set_idx(&mut self, idx: usize) {
        self.idx = idx;
    }
}
