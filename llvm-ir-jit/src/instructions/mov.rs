//! `MOV` instructions

use crate::instructions::operand::Operand;

/// `MOV` instructions
#[derive(Debug, Clone)]
pub struct Mov {
    /// Source operand.
    pub src: Operand,
    /// Destination operand.
    pub dst: Operand,
}
