//! `LEA` instructions

use core::fmt::Display;

use crate::instructions::instruction::LoweredInstruction;
use crate::instructions::operand::Operand;

/// `LEA` instructions
#[derive(Debug, Clone)]
pub struct Lea {
    idx: usize,

    /// Source operand.
    src: Operand,
    /// Destination operand.
    dst: Operand,
}

impl Display for Lea {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "lea {}, {}", self.src, self.dst)
    }
}

impl Lea {
    /// Create a new lowered `Lea` instruction.
    pub const fn new(src: Operand, dst: Operand) -> Self {
        Self { idx: 0, src, dst }
    }

    /// Set destination operand
    pub fn set_dst(&mut self, dst: Operand) {
        self.dst = dst;
    }

    /// Set source operand
    pub fn set_src(&mut self, src: Operand) {
        self.src = src;
    }
}

impl LoweredInstruction for Lea {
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
        Some(self.dst.clone())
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
