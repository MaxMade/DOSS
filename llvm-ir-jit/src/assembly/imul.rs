//! x86_64 `IMUL` instruction

use core::fmt::Display;

use crate::assembly::instruction::AssemblyInstruction;
use crate::assembly::operand::Operands;
use crate::assembly::status_flags::StatusFlag;
use crate::assembly::status_flags::StatusFlags;

/// `IMUL` instruction
#[derive(Debug, Clone)]
pub struct IMul {
    src: Operands,
    dst: Operands,
}

impl IMul {
    /// Create a new unary `IMUL` instruction.
    pub const fn new(src: Operands, dst: Operands) -> Self {
        Self { src, dst }
    }
}

impl Display for IMul {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Operands::Immediate(_) = self.src {
            write!(
                f,
                "imul{} {}, {}, {}",
                Operands::binary_instruction_suffix(&self.src, &self.dst),
                self.src,
                self.dst,
                self.dst
            )
        } else {
            write!(
                f,
                "imul{} {}, {}",
                Operands::binary_instruction_suffix(&self.src, &self.dst),
                self.src,
                self.dst
            )
        }
    }
}

impl AssemblyInstruction for IMul {
    fn modified_flags(&self) -> StatusFlags {
        let flags = [
            StatusFlag::Overflow,
            StatusFlag::Sign,
            StatusFlag::Zero,
            StatusFlag::Auxiliary,
            StatusFlag::Carry,
            StatusFlag::Parity,
        ];
        StatusFlags::new(flags.into_iter())
    }
}
