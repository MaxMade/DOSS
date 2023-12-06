//! `CMP` instruction

use core::fmt::Display;

use crate::instructions::instruction::LoweredInstruction;
use crate::instructions::operand::Operand;

/// `CMP` instructions
#[derive(Debug, Clone)]
pub struct Cmp {
    pub idx: usize,

    /// Left source operand.
    pub left_src: Operand,
    /// Right source operand.
    pub right_src: Operand,
    /// Destination operand.
    pub dst: Operand,
}

impl Display for Cmp {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "cmp {}, {} ({})",
            self.left_src, self.right_src, self.dst
        )
    }
}

impl LoweredInstruction for Cmp {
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
