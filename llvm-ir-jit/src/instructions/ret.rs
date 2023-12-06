//! `RET` instructions

use core::fmt::Display;

use crate::instructions::instruction::LoweredInstruction;

/// `RET` instructions
#[derive(Debug, Clone)]
pub struct Ret {
    idx: usize
}

impl Display for Ret {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "ret")
    }
}

impl LoweredInstruction for Ret {
    fn is_terminator(&self) -> bool {
        true
    }

    fn get_idx(&self) -> usize {
        self.idx
    }

    fn set_idx(&mut self, idx: usize) {
        self.idx = idx;
    }
}
