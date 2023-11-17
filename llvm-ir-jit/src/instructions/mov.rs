//! `MOV` instructions

use core::fmt::Display;

use crate::instructions::operand::Operand;

/// `MOV` instructions
#[derive(Debug, Clone)]
pub struct Mov {
    /// Source operand.
    pub src: Operand,
    /// Destination operand.
    pub dst: Operand,
}

impl Display for Mov {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "mov {}, {}", self.src, self.dst)
    }
}
