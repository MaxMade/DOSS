//! Abstraction of a Basic Block

use alloc::vec::Vec;

use crate::instructions::instruction::Instruction;

/// Numeric basic block ID
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BasicBlockID(usize);

impl<T: Into<usize>> From<T> for BasicBlockID {
    fn from(value: T) -> Self {
        Self(value.into())
    }
}

/// Basic block containing lowered instructions.
#[derive(Debug)]
pub struct BasicBlock {
    /// Basic Block ID.
    pub id: BasicBlockID,
    /// Instructions associated with basic block.
    pub instructions: Vec<Instruction>,
}
