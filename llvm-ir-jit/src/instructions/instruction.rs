//! Abstraction of a single lowered instruction.

use crate::instructions::label::Label;
use crate::instructions::mov::Mov;

/// Abstraction of a single lowered instruction.
#[derive(Debug, Clone)]
pub enum Instruction {
    /// Label pseudo-instruction.
    Label(Label),
    /// `MOV` instruction.
    Mov(Mov),
}
