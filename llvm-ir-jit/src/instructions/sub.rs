//! `SUB` instruction

use core::fmt::Display;

use crate::debug::location::Location;
use crate::instructions::instruction::InstructionIndex;
use crate::instructions::instruction::LoweredInstruction;
use crate::instructions::operand::Operand;

/// `SUB` instructions
#[derive(Debug, Clone)]
pub struct Sub {
    idx: InstructionIndex,

    /// Source operand.
    src: Operand,

    /// Destination operand.
    dst: Operand,

    debug_loc: Option<Location>,
}

impl Display for Sub {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(debug_loc) = &self.debug_loc {
            write!(f, "{}; ", debug_loc)?;
        }
        write!(f, "add {}, {}", self.src, self.dst)
    }
}

impl Sub {
    /// Create a new lowered `Sub` instruction.
    pub const fn new(src: Operand, dst: Operand) -> Self {
        Self {
            idx: InstructionIndex::new(0),
            src,
            dst,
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

    /// Get source [`Operand`].
    pub fn get_src(&self) -> &Operand {
        &self.src
    }

    /// Set source [`Operand`].
    pub fn set_src(&mut self, src: Operand) {
        self.src = src;
    }
}

impl LoweredInstruction for Sub {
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
        f(&self.src);
    }

    fn for_each_output_operand<F: FnMut(&Operand)>(&self, f: F) {
        let mut f = f;
        f(&self.dst);
    }

    fn for_each_input_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let mut f = f;
        f(&mut self.src);
    }

    fn for_each_output_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let mut f = f;
        f(&mut self.dst);
    }
}
