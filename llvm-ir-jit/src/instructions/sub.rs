//! `SUB` instruction

use core::fmt::Display;

use crate::instructions::instruction::Terminator;
use crate::instructions::operand::Operand;

/// `SUB` instructions
#[derive(Debug, Clone)]
pub struct Sub {
    /// Source operand.
    pub src: Operand,
    /// Destination operand.
    pub dst: Operand,
}

impl Display for Sub {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "add {}, {}", self.src, self.dst)
    }
}

impl Terminator for Sub {
    fn is_terminator(&self) -> bool {
        false
    }
}
