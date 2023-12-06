//! Label pseudo-instruction/-operand

use core::fmt::Display;

use crate::instructions::instruction::LoweredInstruction;

/// Label pseudo-instruction/-operand
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Label {
    /// Unique label identifier (within the scope of the function).
    pub id: usize,
}

impl Display for Label {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, ".label_{}", self.id)
    }
}

impl LoweredInstruction for Label {
    fn is_terminator(&self) -> bool {
        false
    }
}
