//! `PUSH` instruction

use core::fmt::Display;

use crate::instructions::instruction::LoweredInstruction;
use crate::instructions::operand::Operand;

/// `PUSH` instructions
#[derive(Debug, Clone)]
pub struct Push {
    idx: usize,

    /// Source operand.
    src: Operand,
}

impl Display for Push {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "push {}", self.src)
    }
}

impl Push {
    /// Create a new lowered `Push` instruction.
    pub const fn new(src: Operand) -> Self {
        Self { idx: 0, src }
    }

    /// Set source operand
    pub fn set_src(&mut self, src: Operand) {
        self.src = src;
    }
}

impl LoweredInstruction for Push {
    fn is_terminator(&self) -> bool {
        false
    }

    fn get_idx(&self) -> usize {
        self.idx
    }

    fn set_idx(&mut self, idx: usize) {
        self.idx = idx;
    }

    fn get_dst(&self) -> Option<Operand> {
        None
    }

    fn get_left_src(&self) -> Option<Operand> {
        None
    }

    fn get_right_src(&self) -> Option<Operand> {
        None
    }

    fn get_src(&self) -> Option<Operand> {
        Some(self.src.clone())
    }
}
