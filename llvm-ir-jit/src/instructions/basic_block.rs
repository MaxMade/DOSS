//! Abstraction of a Basic Block

use alloc::vec::Vec;

use crate::instructions::instruction::Instruction;

/// Numeric basic block ID
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BasicBlockID(usize);

impl BasicBlockID {
    /// Check if basic block is entry node.
    pub const fn is_entry(&self) -> bool {
        self.0 == usize::MAX - 2
    }

    /// Check if basic block is exit node.
    pub const fn is_exit(&self) -> bool {
        self.0 == usize::MAX - 1
    }
}

impl<T: Into<usize>> From<T> for BasicBlockID {
    fn from(value: T) -> Self {
        Self(value.into())
    }
}

/// Entry basic block.
pub const ENTRY_BASIC_BLOCK: BasicBlock = BasicBlock {
    id: BasicBlockID(usize::MAX - 2),
    instructions: Vec::new(),
};

/// Entry basic block.
pub const EXIT_BASIC_BLOCK: BasicBlock = BasicBlock {
    id: BasicBlockID(usize::MAX - 1),
    instructions: Vec::new(),
};

/// Basic block containing lowered instructions.
#[derive(Debug, Clone)]
pub struct BasicBlock {
    /// Basic Block ID.
    pub id: BasicBlockID,
    /// Instructions associated with basic block.
    pub instructions: Vec<Instruction>,
}
