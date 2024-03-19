//! x86_64 `SAL`/`SAR`/`SHL`/`SHR` instructions.

use core::fmt::Display;

use crate::assembly::operand::Operands;

/// `SAL` instruction
#[derive(Debug, Clone)]
pub struct SAL {
    src: Operands,
    dst: Operands,
}

impl SAL {
    /// Create a new `SAL` instruction.
    pub const fn new(src: Operands, dst: Operands) -> Self {
        Self { src, dst }
    }
}

impl Display for SAL {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "sal{} {}, {}",
            Operands::binary_instruction_suffix(&self.src, &self.dst),
            self.src,
            self.dst
        )
    }
}

/// `SAR` instruction
#[derive(Debug, Clone)]
pub struct SAR {
    src: Operands,
    dst: Operands,
}

impl SAR {
    /// Create a new `SAR` instruction.
    pub const fn new(src: Operands, dst: Operands) -> Self {
        Self { src, dst }
    }
}

impl Display for SAR {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "sar{} {}, {}",
            Operands::binary_instruction_suffix(&self.src, &self.dst),
            self.src,
            self.dst
        )
    }
}

/// `SHL` instruction
#[derive(Debug, Clone)]
pub struct SHL {
    src: Operands,
    dst: Operands,
}

impl SHL {
    /// Create a new `SHL` instruction.
    pub const fn new(src: Operands, dst: Operands) -> Self {
        Self { src, dst }
    }
}

impl Display for SHL {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "shl{} {}, {}",
            Operands::binary_instruction_suffix(&self.src, &self.dst),
            self.src,
            self.dst
        )
    }
}

/// `SHR` instruction
#[derive(Debug, Clone)]
pub struct SHR {
    src: Operands,
    dst: Operands,
}

impl SHR {
    /// Create a new `SHR` instruction.
    pub const fn new(src: Operands, dst: Operands) -> Self {
        Self { src, dst }
    }
}

impl Display for SHR {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "shr{} {}, {}",
            Operands::binary_instruction_suffix(&self.src, &self.dst),
            self.src,
            self.dst
        )
    }
}
