//! `CMP` instruction

use core::fmt::Display;

use crate::debug::location::Location;
use crate::instructions::instruction::InstructionIndex;
use crate::instructions::instruction::LoweredInstruction;
use crate::instructions::operand::Operand;
use crate::instructions::predicate::Predicate;

/// `CMP` instructions
#[derive(Debug, Clone)]
pub struct Cmp {
    idx: InstructionIndex,

    /// Left source operand.
    left_src: Operand,
    /// Right source operand.
    right_src: Operand,
    /// Optional destination operand.
    dst: Option<Operand>,
    /// Predicate
    predicate: Predicate,

    debug_loc: Option<Location>,
}

impl Display for Cmp {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(debug_loc) = &self.debug_loc {
            write!(f, "{}; ", debug_loc)?;
        }

        write!(f, "cmp {}, {}", self.left_src, self.right_src,)?;

        if let Some(dst) = &self.dst {
            write!(f, " (using {})", dst)?;
        }

        Ok(())
    }
}

impl Cmp {
    /// Create a new lowered `Cmp` instruction.
    pub const fn new(
        left_src: Operand,
        right_src: Operand,
        dst: Option<Operand>,
        predicate: Predicate,
    ) -> Self {
        if let Operand::Immediate(_) = left_src {
            let predicate = match predicate {
                Predicate::True => Predicate::True,
                Predicate::False => Predicate::False,
                Predicate::Eq => Predicate::Eq,
                Predicate::Ne => Predicate::Ne,
                Predicate::SGt => Predicate::SLt,
                Predicate::SGe => Predicate::SLe,
                Predicate::SLt => Predicate::SGt,
                Predicate::SLe => Predicate::SGe,
                Predicate::UGt => Predicate::ULt,
                Predicate::UGe => Predicate::ULe,
                Predicate::ULt => Predicate::UGt,
                Predicate::ULe => Predicate::UGe,
            };

            return Self {
                idx: InstructionIndex::new(0),
                left_src: right_src,
                right_src: left_src,
                dst,
                predicate,
                debug_loc: None,
            };
        }

        Self {
            idx: InstructionIndex::new(0),
            left_src,
            right_src,
            dst,
            predicate,
            debug_loc: None,
        }
    }

    /// Get requested [`Predicate`].
    pub fn get_predicate(&self) -> &Predicate {
        &self.predicate
    }

    /// Set requested [`Predicate`].
    pub fn set_predicate(&mut self, predicate: Predicate) {
        self.predicate = predicate
    }

    /// Get destination [`Operand`].
    pub fn get_dst(&self) -> Option<&Operand> {
        self.dst.as_ref()
    }

    /// Set destination [`Operand`].
    pub fn set_dst(&mut self, dst: Option<Operand>) {
        self.dst = dst;
    }

    /// Get left source [`Operand`].
    pub fn get_left_src(&self) -> &Operand {
        &self.left_src
    }

    /// Set source [`Operand`].
    pub fn set_left_src(&mut self, src: Operand) {
        self.left_src = src;
    }

    /// Get right source [`Operand`].
    pub fn get_right_src(&self) -> &Operand {
        &self.right_src
    }

    /// Set source [`Operand`].
    pub fn set_right_src(&mut self, src: Operand) {
        self.right_src = src;
    }
}

impl LoweredInstruction for Cmp {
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
        if let Some(dst) = &self.dst {
            f(dst);
        }
    }

    fn for_each_input_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let mut f = f;
        f(&mut self.left_src);
        f(&mut self.right_src);
    }

    fn for_each_output_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let mut f = f;
        if let Some(dst) = &mut self.dst {
            f(dst);
        }
    }
}
