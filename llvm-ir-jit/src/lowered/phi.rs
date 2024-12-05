//! `Phi` pseudo-instructions

use alloc::string::ToString;
use alloc::vec::Vec;
use core::fmt::Display;
use core::slice::Iter;
use core::slice::IterMut;

use crate::debug::location::Location;
use crate::lowered::instruction::InstructionIndex;
use crate::lowered::instruction::LoweredInstruction;
use crate::lowered::label::Label;
use crate::lowered::operand::Operand;

/// `PHI` instructions
#[derive(Debug, Clone)]
pub struct Phi {
    idx: InstructionIndex,

    /// Destination operand
    dst: Operand,
    /// Source operands
    srcs: Vec<(Label, Operand)>,

    debug_loc: Option<Location>,
}

impl Display for Phi {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(debug_loc) = &self.debug_loc {
            write!(f, "{}; ", debug_loc)?;
        }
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
            debug_loc: None,
        }
    }

    /// Get destination [`Operand`].
    pub fn get_dst(&self) -> &Operand {
        &self.dst
    }

    /// Set destination [`Operand`].
    pub fn set_dst(&mut self, dst: Operand) {
        self.dst = dst;
    }

    /// Get source [`Operand`]s.
    pub fn get_srcs(&self) -> Iter<'_, (Label, Operand)> {
        self.srcs.iter()
    }

    /// Get mutable source [`Operand`]s.
    pub fn get_srcs_mut(&mut self) -> IterMut<'_, (Label, Operand)> {
        self.srcs.iter_mut()
    }

    /// Set source [`Operand`]s.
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

    fn get_debug_loc(&self) -> Option<&Location> {
        self.debug_loc.as_ref()
    }

    fn set_debug_loc(&mut self, debug_loc: Option<Location>) {
        self.debug_loc = debug_loc;
    }

    fn for_each_input_operand<F: FnMut(&Operand)>(&self, f: F) {
        let mut f = f;
        for (_, src) in self.srcs.iter() {
            f(src);
        }
    }

    fn for_each_output_operand<F: FnMut(&Operand)>(&self, f: F) {
        let mut f = f;
        f(&self.dst);
    }

    fn for_each_input_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let mut f = f;
        for (_, src) in self.srcs.iter_mut() {
            f(src);
        }
    }

    fn for_each_output_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let mut f = f;
        f(&mut self.dst);
    }
}
