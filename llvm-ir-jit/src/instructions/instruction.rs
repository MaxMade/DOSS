//! Abstraction of a single lowered instruction.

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
