//! `MOV` instructions

use core::fmt::Display;

use crate::instructions::instruction::Terminator;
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

impl Terminator for Mov {
    fn is_terminator(&self) -> bool {
        false
    }
}

/// `MOVSX` instructions
#[derive(Debug, Clone)]
pub struct MovSx {
    /// Source operand.
    pub src: Operand,
    /// Destination operand.
    pub dst: Operand,
}

impl Display for MovSx {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "movsx {}, {}", self.src, self.dst)
    }
}

impl Terminator for MovSx {
    fn is_terminator(&self) -> bool {
        false
    }
}

/// `MOVZX` instructions
#[derive(Debug, Clone)]
pub struct MovZx {
    /// Source operand.
    pub src: Operand,
    /// Destination operand.
    pub dst: Operand,
}

impl Display for MovZx {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "movzx {}, {}", self.src, self.dst)
    }
}

impl Terminator for MovZx {
    fn is_terminator(&self) -> bool {
        false
    }
}
