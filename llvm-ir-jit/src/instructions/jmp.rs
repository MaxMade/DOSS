//! `JMPcc` instructions

use core::fmt::Display;

use crate::instructions::instruction::Terminator;
use crate::instructions::operand::Operand;

/// `JMPcc` instructions
#[derive(Debug, Clone)]
pub struct Jmp {
    /// Jump target
    pub target: Operand,
    /// Optiona condition.
    pub condition: Option<Operand>,
}

impl Display for Jmp {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(condition) = &self.condition {
            write!(f, "jmp {} (using {})", self.target, condition)
        } else {
            write!(f, "jmp {}", self.target)
        }
    }
}

impl Terminator for Jmp {
    fn is_terminator(&self) -> bool {
        true
    }
}
