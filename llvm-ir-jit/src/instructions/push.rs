//! `PUSH` instruction

use core::fmt::Display;

use crate::instructions::instruction::InstructionIndex;
use crate::instructions::instruction::LoweredInstruction;
use crate::instructions::operand::Operand;

/// `PUSH` instructions
#[derive(Debug, Clone)]
pub struct Push {
    idx: InstructionIndex,

    /// Source operand.
    src: Operand,
}

impl Display for Push {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "push {}", self.src)
    }
}

impl Push {
    /// Create a new lowered `Push` instruction.
    pub const fn new(src: Operand) -> Self {
        Self {
            idx: InstructionIndex::new(0),
            src,
        }
    }

    /// Get source [`Operand`].
    pub fn get_src(&self) -> &Operand {
        &self.src
    }

    /// Set source [`Operand`].
    pub fn set_src(&mut self, src: Operand) {
        self.src = src;
    }
}

impl LoweredInstruction for Push {
    fn is_terminator(&self) -> bool {
        false
    }

    fn get_idx(&self) -> InstructionIndex {
        self.idx
    }

    fn set_idx(&mut self, idx: InstructionIndex) {
        self.idx = idx;
    }

    fn for_each_input_operand<F: FnMut(&Operand)>(&self, f: F) {
        let mut f = f;
        f(&self.src);
    }

    fn for_each_output_operand<F: FnMut(&Operand)>(&self, f: F) {
        let _ = f;
    }

    fn for_each_input_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let mut f = f;
        f(&mut self.src);
    }

    fn for_each_output_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let _ = f;
    }
}
