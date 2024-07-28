//! `UNREACHABLE` (pseudo-)instructions

use core::fmt::Display;

use crate::instructions::instruction::InstructionIndex;
use crate::instructions::instruction::LoweredInstruction;
use crate::instructions::operand::Operand;

/// `UNREACHABLE` (pseudo-)instructions
#[derive(Debug, Clone)]
pub struct Unreachable {
    idx: InstructionIndex,
}

impl Display for Unreachable {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "unreachable")
    }
}

impl Unreachable {
    /// Create a new lowered `Unreachable` (pseudo-)instruction.
    pub const fn new() -> Self {
        Self {
            idx: InstructionIndex::new(0),
        }
    }
}

impl LoweredInstruction for Unreachable {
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
        let _ = f;
    }

    fn for_each_output_operand<F: FnMut(&Operand)>(&self, f: F) {
        let _ = f;
    }

    fn for_each_input_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let _ = f;
    }

    fn for_each_output_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let _ = f;
    }
}
