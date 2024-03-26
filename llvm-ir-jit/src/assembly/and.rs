//! x86_64 `AND` instruction

use core::fmt::Display;

use crate::assembly::instruction::AssemblyInstruction;
use crate::assembly::operand::Operands;
use crate::assembly::status_flags::StatusFlag;
use crate::assembly::status_flags::StatusFlags;

/// `AND` instruction
#[derive(Debug, Clone)]
pub struct And {
    src: Operands,
    dst: Operands,
}

impl And {
    /// Create a new `AND` instruction.
    pub const fn new(src: Operands, dst: Operands) -> Self {
        Self { src, dst }
    }
}

impl Display for And {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "and{} {}, {}",
            Operands::binary_instruction_suffix(&self.src, &self.dst),
            self.src,
            self.dst
        )
    }
}

impl AssemblyInstruction for And {
    fn modified_flags(&self) -> StatusFlags {
        let flags = [
            StatusFlag::Overflow,
            StatusFlag::Carry,
            StatusFlag::Sign,
            StatusFlag::Zero,
            StatusFlag::Auxiliary,
            StatusFlag::Parity,
        ];
        StatusFlags::new(flags.into_iter())
    }
}
