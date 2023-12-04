//! `Phi` pseudo-instructions

use alloc::string::ToString;
use alloc::vec::Vec;
use core::fmt::Display;

use crate::instructions::instruction::Terminator;
use crate::instructions::label::Label;
use crate::instructions::operand::Operand;

/// `PHI` instructions
#[derive(Debug, Clone)]
pub struct Phi {
    /// Destination operand
    pub dst: Operand,

    /// Source operands
    pub srcs: Vec<(Label, Operand)>,
}

impl Display for Phi {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let srcs: Vec<_> = self
            .srcs
            .iter()
            .map(|(id, src)| id.to_string() + " " + &src.to_string())
            .collect();
        write!(f, "phi [{}], {}", srcs.join(", "), self.dst)
    }
}

impl Terminator for Phi {
    fn is_terminator(&self) -> bool {
        false
    }
}
