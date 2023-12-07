//! Label pseudo-instruction/-operand

use core::fmt::Display;

use crate::instructions::instruction::LoweredInstruction;
use crate::instructions::operand::Operand;

/// Label pseudo-instruction/-operand
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Label {
    pub(crate) idx: usize,

    /// Unique label identifier (within the scope of the function).
    pub(crate) id: usize,
}

impl Display for Label {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, ".label_{}", self.id)
    }
}

impl LoweredInstruction for Label {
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
        None
    }
}
