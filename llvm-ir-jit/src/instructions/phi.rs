//! `Phi` pseudo-instructions

use alloc::string::ToString;
use alloc::vec::Vec;
use core::fmt::Display;
use core::slice::Iter;

use crate::instructions::instruction::InstructionIndex;
use crate::instructions::instruction::LoweredInstruction;
use crate::instructions::label::Label;
use crate::instructions::operand::Operand;

/// `PHI` instructions
#[derive(Debug, Clone)]
pub struct Phi {
    idx: InstructionIndex,

    /// Destination operand
    dst: Operand,
    /// Source operands
    srcs: Vec<(Label, Operand)>,
}

impl Display for Phi {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let srcs: Vec<_> = self
            .srcs
            .iter()
            .map(|(id, src)| id.to_string() + " " + &src.to_string())
            .collect();
        write!(f, "phi [{}], {}", srcs.join(", "), self.dst)
    }
}

impl Phi {
    /// Create a new lowered `Phi` instruction.
    pub fn new<Iter: Iterator<Item = (Label, Operand)>>(srcs: Iter, dst: Operand) -> Self {
        Self {
            idx: InstructionIndex::new(0),
            dst,
            srcs: Vec::from_iter(srcs),
        }
    }

    /// Set destination operand
    pub fn set_dst(&mut self, dst: Operand) {
        self.dst = dst;
    }

    /// Get sources.
    pub fn get_srcs(&self) -> Iter<'_, (Label, Operand)> {
        self.srcs.iter()
    }

    /// Set sources.
    pub fn set_srcs<Iter: Iterator<Item = (Label, Operand)>>(&mut self, srcs: Iter) {
        self.srcs.clear();
        self.srcs.extend(srcs);
    }
}

impl LoweredInstruction for Phi {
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
        Some(self.dst.clone())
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
