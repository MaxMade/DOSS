//! x86_64 `XOR` instruction

use core::fmt::Display;

use crate::assembly::instruction::AssemblyInstruction;
use crate::assembly::operand::Operands;
use crate::assembly::status_flags::StatusFlag;
use crate::assembly::status_flags::StatusFlags;

/// `XOR` instruction
#[derive(Debug, Clone)]
pub struct Xor {
    src: Operands,
    dst: Operands,
}

impl Xor {
    /// Create a new `XOR` instruction.
    pub const fn new(src: Operands, dst: Operands) -> Self {
        Self { src, dst }
    }
}

impl Display for Xor {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "xor{} {}, {}",
            Operands::binary_instruction_suffix(&self.src, &self.dst),
            self.src,
            self.dst
        )
    }
}

impl AssemblyInstruction for Xor {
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
