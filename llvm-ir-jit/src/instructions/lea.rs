//! `LEA` instructions

use core::fmt::Display;

use crate::instructions::instruction::Terminator;
use crate::instructions::operand::Operand;

/// `LEA` instructions
#[derive(Debug, Clone)]
pub struct Lea {
    /// Source operand.
    pub src: Operand,
    /// Destination operand.
    pub dst: Operand,
}

impl Display for Lea {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "lea {}, {}", self.src, self.dst)
    }
}

impl Terminator for Lea {
    fn is_terminator(&self) -> bool {
        false
    }
}
