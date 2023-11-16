//! Abstraction of a single lowered instruction.

use crate::instructions::label::Label;

/// Abstraction of a single lowered instruction.
#[derive(Debug, Clone)]
pub enum Instruction {
    /// Label pseudo-instruction.
    Label(Label),
}
