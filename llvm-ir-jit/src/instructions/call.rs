//! `CALL` instruction

use core::fmt::Display;
use core::slice::Iter;

use alloc::vec::Vec;

use crate::instructions::instruction::InstructionIndex;
use crate::instructions::instruction::LoweredInstruction;
use crate::instructions::operand::Operand;

/// `CALL` instructions
#[derive(Debug, Clone)]
pub struct Call {
    idx: InstructionIndex,

    /// Target function.
    target: Operand,

    /// Operands.
    parameters: Vec<Operand>,

    // (Optional) destination operand
    dst: Option<Operand>,
}

impl Display for Call {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "call {}", self.target)?;
        write!(f, " (using [")?;
        for (i, parameter) in self.parameters.iter().enumerate() {
            if i != self.parameters.len() - 1 {
                write!(f, "{}, ", parameter)?;
            } else {
                write!(f, "{}", parameter)?;
            }
        }
        write!(f, "])")?;
        Ok(())
    }
}

impl Call {
    /// Create a new lowered `Call` instruction.
    pub fn new<Iter: Iterator<Item = Operand>>(
        parameters: Iter,
        target: Operand,
        dst: Option<Operand>,
    ) -> Self {
        Self {
            idx: InstructionIndex::new(0),
            target,
            parameters: Vec::from_iter(parameters),
            dst,
        }
    }

    /// Get call target.
    pub fn get_target(&self) -> Operand {
        self.target.clone()
    }

    /// Set call target.
    pub fn set_target(&mut self, target: Operand) {
        self.target = target;
    }

    /// Get parameters.
    pub fn get_parameters(&self) -> Iter<'_, Operand> {
        self.parameters.iter()
    }

    /// Set parameters.
    pub fn set_parameters<Iter: Iterator<Item = Operand>>(&mut self, parameters: Iter) {
        self.parameters.clear();
        self.parameters.extend(parameters);
    }

    /// Get call dst.
    pub fn get_dst(&self) -> Option<Operand> {
        self.dst.clone()
    }

    /// Set call dst.
    pub fn set_dst(&mut self, dst: Option<Operand>) {
        self.dst = dst;
    }
}

impl LoweredInstruction for Call {
    fn is_terminator(&self) -> bool {
        false
    }

    fn get_idx(&self) -> InstructionIndex {
        self.idx
    }

    fn set_idx(&mut self, idx: InstructionIndex) {
        self.idx = idx;
    }

    fn get_dst(&self) -> Option<Operand> {
        self.dst.clone()
    }

    fn get_left_src(&self) -> Option<Operand> {
        None
    }

    fn get_right_src(&self) -> Option<Operand> {
        None
    }

    fn get_src(&self) -> Option<Operand> {
        None
    }
}
