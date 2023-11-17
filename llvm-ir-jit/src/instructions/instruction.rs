//! Abstraction of a single lowered instruction.

use core::fmt::Display;

use crate::instructions::label::Label;
use crate::instructions::mov::Mov;
use crate::instructions::ret::Ret;

/// Abstraction of a single lowered instruction.
#[derive(Debug, Clone)]
pub enum Instruction {
    /// Label pseudo-instruction.
    Label(Label),
    /// `MOV` instruction.
    Mov(Mov),
    /// `MOV` instruction.
    Ret(Ret),
}

impl Display for Instruction {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Instruction::Label(instruction) => write!(f, "{}", instruction),
            Instruction::Mov(instruction) => write!(f, "{}", instruction),
            Instruction::Ret(instruction) => write!(f, "{}", instruction),
        }
    }
}
