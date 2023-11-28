//! `CALL` instruction

use core::fmt::Display;

use alloc::vec::Vec;

use crate::instructions::instruction::Terminator;
use crate::instructions::operand::Operand;

/// `CALL` instructions
#[derive(Debug, Clone)]
pub struct Call {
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

impl Terminator for Call {
    fn is_terminator(&self) -> bool {
        false
    }
}
