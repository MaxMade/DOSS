//! x86_64 `MOV`/`MOVSX` instructions

use core::fmt::Display;

use crate::assembly::operand::Operands;

/// `MOV` instruction
#[derive(Debug, Clone)]
pub struct Mov {
    src: Operands,
    dst: Operands,
}

impl Mov {
    /// Create a new `MOV` instruction.
    pub const fn new(src: Operands, dst: Operands) -> Self {
        Self { src, dst }
    }
}

impl Display for Mov {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self.src {
            Operands::Register(_) => {
                write!(f, "mov {}, {}", self.src, self.dst)
            }
            _ => {
                write!(
                    f,
                    "mov{} {}, {}",
                    Operands::binary_instruction_suffix(&self.src, &self.dst),
                    self.src,
                    self.dst
                )
            }
        }
    }
}

/// `MOVSX` instruction
#[derive(Debug, Clone)]
pub struct MovSX {
    src: Operands,
    dst: Operands,
}

impl MovSX {
    /// Create a new `MOVSX` instruction.
    pub const fn new(src: Operands, dst: Operands) -> Self {
        Self { src, dst }
    }
}

impl Display for MovSX {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "movsx{} {}, {}",
            Operands::binary_instruction_suffix(&self.src, &self.dst),
            self.src,
            self.dst
        )
    }
}

/// `MOVZX` instruction
#[derive(Debug, Clone)]
pub struct MovZX {
    src: Operands,
    dst: Operands,
}

impl MovZX {
    /// Create a new `MOVZX` instruction.
    pub const fn new(src: Operands, dst: Operands) -> Self {
        Self { src, dst }
    }
}

impl Display for MovZX {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "movzx{} {}, {}",
            Operands::binary_instruction_suffix(&self.src, &self.dst),
            self.src,
            self.dst
        )
    }
}
