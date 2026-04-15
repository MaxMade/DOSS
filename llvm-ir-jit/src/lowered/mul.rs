//! `MUL` instruction

use core::fmt::Display;

use crate::debug::location::Location;
use crate::lowered::instruction::InstructionIndex;
use crate::lowered::instruction::LoweredInstruction;
use crate::lowered::operand::Operand;

/// `MUL` instructions
#[derive(Debug, Clone)]
pub struct Mul {
    idx: InstructionIndex,

    /// Left source operand.
    left_src: Operand,

    /// Right source operand.
    right_src: Operand,

    /// Destination operand.
    dst: Operand,

    debug_loc: Option<Location>,
}

impl Display for Mul {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(debug_loc) = &self.debug_loc {
            write!(f, "{}; ", debug_loc)?;
        }
        write!(
            f,
            "imul {}, {}, {}",
            self.left_src, self.right_src, self.dst
        )
    }
}

impl Mul {
    /// Create a new lowered `Mul` instruction.
    pub const fn new(left_src: Operand, right_src: Operand, dst: Operand) -> Self {
        Self {
            idx: InstructionIndex::new(0),
            left_src,
            right_src,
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

    /// Get left source [`Operand`].
    pub fn get_left_src(&self) -> &Operand {
        &self.left_src
    }

    /// Get right source [`Operand`].
    pub fn get_right_src(&self) -> &Operand {
        &self.right_src
    }

    /// Set left source [`Operand`].
    pub fn set_left_src(&mut self, left_src: Operand) {
        self.left_src = left_src;
    }

    /// Set right source [`Operand`].
    pub fn set_right_src(&mut self, right_src: Operand) {
        self.left_src = right_src;
    }
}

impl LoweredInstruction for Mul {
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
        f(&self.left_src);
        f(&self.right_src);
    }

    fn for_each_output_operand<F: FnMut(&Operand)>(&self, f: F) {
        let mut f = f;
        f(&self.dst);
    }

    fn for_each_input_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let mut f = f;
        f(&mut self.left_src);
        f(&mut self.right_src);
    }

    fn for_each_output_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let mut f = f;
        f(&mut self.dst);
    }
}
