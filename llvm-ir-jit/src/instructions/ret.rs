//! `RET` instructions

use core::fmt::Display;

use crate::instructions::instruction::InstructionIndex;
use crate::instructions::instruction::LoweredInstruction;
use crate::instructions::operand::Operand;

/// `RET` instructions
#[derive(Debug, Clone)]
pub struct Ret {
    idx: InstructionIndex,
    operand: Option<Operand>,
}

impl Display for Ret {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "ret")
    }
}

impl Ret {
    /// Create a new lowered `Ret` instruction.
    pub const fn new(operand: Option<Operand>) -> Self {
        Self {
            idx: InstructionIndex::new(0),
            operand,
        }
    }

    /// Get source [`Operand`].
    pub fn get_src(&self) -> Option<&Operand> {
        self.operand.as_ref()
    }

    /// Set source [`Operand`].
    pub fn set_src(&mut self, src: Option<Operand>) {
        self.operand = src;
    }
}

impl LoweredInstruction for Ret {
    fn is_terminator(&self) -> bool {
        true
    }

    fn get_idx(&self) -> InstructionIndex {
        self.idx
    }

    fn set_idx(&mut self, idx: InstructionIndex) {
        self.idx = idx;
    }

    fn for_each_input_operand<F: FnMut(&Operand)>(&self, f: F) {
        let mut f = f;
        if let Some(operand) = &self.operand {
            f(operand);
        }
    }

    fn for_each_output_operand<F: FnMut(&Operand)>(&self, f: F) {
        let _ = f;
    }

    fn for_each_input_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let mut f = f;
        if let Some(operand) = &mut self.operand {
            f(operand);
        }
    }

    fn for_each_output_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let _ = f;
    }
}
