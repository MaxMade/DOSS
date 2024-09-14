//! Label pseudo-instruction/-operand

use core::fmt::Display;
use core::hash::Hash;

use crate::debug::location::Location;
use crate::instructions::instruction::InstructionIndex;
use crate::instructions::instruction::LoweredInstruction;

use crate::instructions::operand::Operand;

/// Label pseudo-instruction/-operand
#[derive(Debug, Clone, Copy)]
pub struct Label {
    idx: InstructionIndex,

    /// Unique label identifier (within the scope of the function).
    pub id: usize,
}

impl Label {
    /// Create an unique label (within the scope of the function).
    pub const fn new(id: usize) -> Self {
        Self {
            idx: InstructionIndex::new(0),
            id,
        }
    }

    /// Get label identifier
    pub const fn get_id(&self) -> usize {
        self.id
    }
}

impl PartialEq for Label {
    fn eq(&self, other: &Self) -> bool {
        self.id.eq(&other.id)
    }
}

impl Eq for Label {}

impl PartialOrd for Label {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        self.id.partial_cmp(&other.id)
    }
}

impl Ord for Label {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        self.id.cmp(&other.id)
    }
}

impl Display for Label {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, ".label_{}", self.id)
    }
}

impl Hash for Label {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.id.hash(state)
    }
}

impl LoweredInstruction for Label {
    fn get_idx(&self) -> InstructionIndex {
        self.idx
    }

    fn set_idx(&mut self, idx: InstructionIndex) {
        self.idx = idx;
    }

    fn get_debug_loc(&self) -> Option<&Location> {
        panic!();
    }

    fn set_debug_loc(&mut self, debug_loc: Option<Location>) {
        let _ = debug_loc;
        panic!();
    }

    fn is_terminator(&self) -> bool {
        false
    }

    fn for_each_input_operand<F: FnMut(&Operand)>(&self, f: F) {
        let _ = f;
    }

    /// Call `f` on each destination [`Operand`].
    fn for_each_output_operand<F: FnMut(&Operand)>(&self, f: F) {
        let _ = f;
    }

    /// Call `f` on each mutable source [`Operand`].
    fn for_each_input_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let _ = f;
    }

    /// Call `f` on each mutable destination [`Operand`].
    fn for_each_output_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let _ = f;
    }
}
