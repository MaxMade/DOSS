//! `CMP` instruction

use core::fmt::Display;

use crate::instructions::instruction::LoweredInstruction;
use crate::instructions::operand::Operand;

/// `CMP` instructions
#[derive(Debug, Clone)]
pub struct Cmp {
    idx: usize,

    /// Left source operand.
    left_src: Operand,
    /// Right source operand.
    right_src: Operand,
    /// Destination operand.
    dst: Operand,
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

impl Cmp {
    /// Create a new lowered `Add` instruction.
    pub const fn new(left_src: Operand, right_src: Operand, dst: Operand) -> Self {
        Self {
            idx: 0,
            left_src,
            right_src,
            dst,
        }
    }

    /// Set destination operand
    pub fn set_dst(&mut self, dst: Operand) {
        self.dst = dst;
    }

    /// Set left source operand
    pub fn set_left_src(&mut self, left_src: Operand) {
        self.left_src = left_src;
    }

    /// Set right source operand
    pub fn set_right_src(&mut self, right_src: Operand) {
        self.right_src = right_src;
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

    fn get_dst(&self) -> Option<Operand> {
        Some(self.dst.clone())
    }

    fn get_left_src(&self) -> Option<Operand> {
        Some(self.left_src.clone())
    }

    fn get_right_src(&self) -> Option<Operand> {
        Some(self.right_src.clone())
    }

    fn get_src(&self) -> Option<Operand> {
        None
    }
}
