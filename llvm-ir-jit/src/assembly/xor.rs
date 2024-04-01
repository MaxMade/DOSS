//! x86_64 `XOR` instruction

use core::fmt::Display;

use crate::assembly::condition::Condition;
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
    fn modifies_flags(&self) -> StatusFlags {
        StatusFlag::Overflow
            | StatusFlag::Sign
            | StatusFlag::Zero
            | StatusFlag::Auxiliary
            | StatusFlag::Carry
            | StatusFlag::Parity
    }

    fn requires_flags(&self) -> StatusFlags {
        StatusFlags::empty()
    }

    fn get_condition(&self) -> Option<Condition> {
        None
    }

    fn get_dst(&self) -> Option<Operands> {
        Some(self.dst.clone())
    }

    fn get_src(&self) -> Option<Operands> {
        Some(self.src.clone())
    }
}
