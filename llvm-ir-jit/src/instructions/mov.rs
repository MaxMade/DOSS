//! `MOV` instructions

use core::fmt::Display;

use crate::instructions::instruction::LoweredInstruction;
use crate::instructions::operand::Operand;

/// `MOV` instructions
#[derive(Debug, Clone)]
pub struct Mov {
    idx: usize,

    /// Source operand.
    src: Operand,
    /// Destination operand.
    dst: Operand,
}

impl Display for Mov {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "mov {}, {}", self.src, self.dst)
    }
}

impl Mov {
    /// Create a new lowered `Mov` instruction.
    pub const fn new(src: Operand, dst: Operand) -> Self {
        Self { idx: 0, src, dst }
    }

    /// Set destination operand
    pub fn set_dst(&mut self, dst: Operand) {
        self.dst = dst;
    }

    /// Set source operand
    pub fn set_src(&mut self, src: Operand) {
        self.src = src;
    }
}

impl LoweredInstruction for Mov {
    fn is_terminator(&self) -> bool {
        false
    }

    fn get_idx(&self) -> usize {
        self.idx
    }

    fn set_idx(&mut self, idx: usize) {
        self.idx = idx;
    }

    fn get_dst(&self) -> Option<Operand> {
        Some(self.dst.clone())
    }

    fn get_left_src(&self) -> Option<Operand> {
        None
    }

    fn get_right_src(&self) -> Option<Operand> {
        None
    }

    fn get_src(&self) -> Option<Operand> {
        Some(self.src.clone())
    }
}

/// `MOVSX` instructions
#[derive(Debug, Clone)]
pub struct MovSx {
    idx: usize,

    /// Source operand.
    src: Operand,
    /// Destination operand.
    dst: Operand,
}

impl Display for MovSx {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "movsx {}, {}", self.src, self.dst)
    }
}

impl MovSx {
    /// Create a new lowered `MovSx` instruction.
    pub const fn new(src: Operand, dst: Operand) -> Self {
        Self { idx: 0, src, dst }
    }

    /// Set destination operand
    pub fn set_dst(&mut self, dst: Operand) {
        self.dst = dst;
    }

    /// Set source operand
    pub fn set_src(&mut self, src: Operand) {
        self.src = src;
    }
}

impl LoweredInstruction for MovSx {
    fn is_terminator(&self) -> bool {
        false
    }

    fn get_idx(&self) -> usize {
        self.idx
    }

    fn set_idx(&mut self, idx: usize) {
        self.idx = idx;
    }

    fn get_dst(&self) -> Option<Operand> {
        Some(self.dst.clone())
    }

    fn get_left_src(&self) -> Option<Operand> {
        None
    }

    fn get_right_src(&self) -> Option<Operand> {
        None
    }

    fn get_src(&self) -> Option<Operand> {
        Some(self.src.clone())
    }
}

/// `MOVZX` instructions
#[derive(Debug, Clone)]
pub struct MovZx {
    idx: usize,

    /// Source operand.
    src: Operand,
    /// Destination operand.
    dst: Operand,
}

impl Display for MovZx {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "movzx {}, {}", self.src, self.dst)
    }
}

impl MovZx {
    /// Create a new lowered `MovZx` instruction.
    pub const fn new(src: Operand, dst: Operand) -> Self {
        Self { idx: 0, src, dst }
    }

    /// Set destination operand
    pub fn set_dst(&mut self, dst: Operand) {
        self.dst = dst;
    }

    /// Set source operand
    pub fn set_src(&mut self, src: Operand) {
        self.src = src;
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

    fn get_dst(&self) -> Option<Operand> {
        Some(self.dst.clone())
    }

    fn get_left_src(&self) -> Option<Operand> {
        None
    }

    fn get_right_src(&self) -> Option<Operand> {
        None
    }

    fn get_src(&self) -> Option<Operand> {
        Some(self.src.clone())
    }
}
