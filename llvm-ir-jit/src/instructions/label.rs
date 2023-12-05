//! Label pseudo-instruction/-operand

use core::fmt::Display;
use core::hash::Hash;

use crate::instructions::instruction::LoweredInstruction;
use crate::instructions::operand::Operand;

/// Label pseudo-instruction/-operand
#[derive(Debug, Clone, Copy)]
pub struct Label {
    pub(crate) idx: usize,

    /// Unique label identifier (within the scope of the function).
    pub(crate) id: usize,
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
    fn is_terminator(&self) -> bool {
        false
    }

    fn get_idx(&self) -> usize {
        self.idx
    }

    fn set_idx(&mut self, idx: usize) {
        self.idx = idx;
    }

    fn get_dst(&self) -> Option<Operand> {
        None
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
