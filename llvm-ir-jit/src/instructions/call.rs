//! `CALL` instruction

use core::fmt::Display;

use alloc::vec::Vec;

use crate::instructions::instruction::LoweredInstruction;
use crate::instructions::operand::Operand;

/// `CALL` instructions
#[derive(Debug, Clone)]
pub struct Call {
    pub idx: usize,

    /// Target function.
    pub target: Operand,
    /// Operands.
    pub parameters: Vec<Operand>,
}

impl Display for Call {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "call {}", self.target)?;
        write!(f, " (using ")?;
        for (i, parameter) in self.parameters.iter().enumerate() {
            if i != self.parameters.len() - 1 {
                write!(f, "{}, ", parameter)?;
            } else {
                write!(f, "{}", parameter)?;
            }
        }
        write!(f, ")")?;
        Ok(())
    }
}

impl LoweredInstruction for Call {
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
