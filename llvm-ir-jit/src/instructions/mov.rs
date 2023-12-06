//! `MOV` instructions

use core::fmt::Display;

use crate::instructions::instruction::LoweredInstruction;
use crate::instructions::operand::Operand;

/// `MOV` instructions
#[derive(Debug, Clone)]
pub struct Mov {
    pub idx: usize,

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

impl LoweredInstruction for Mov {
    fn is_terminator(&self) -> bool {
        false
    }
}

/// `MOVSX` instructions
#[derive(Debug, Clone)]
pub struct MovSx {
    pub idx: usize,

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

impl LoweredInstruction for MovSx {
    fn is_terminator(&self) -> bool {
        false
    }
}

/// `MOVZX` instructions
#[derive(Debug, Clone)]
pub struct MovZx {
    pub idx: usize,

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

impl LoweredInstruction for MovZx {
    fn is_terminator(&self) -> bool {
        false
    }

    fn get_idx(&self) -> usize {
        self.idx
    }

    fn set_idx(&mut self, idx: usize) {
        self.idx = idx;
    }
}
