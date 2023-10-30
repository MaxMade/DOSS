//! Basic block abstraction

use alloc::collections::BTreeSet;
use alloc::vec::Vec;
use core::fmt::Display;

use crate::internal_bitcode::instructions::instruction;
use crate::internal_bitcode::reference;

/// Basic block ID.
pub type BasicBlockID = usize;

/// Basic Block.
///
/// Each basic block consists of a series of instruction which will be ended with an terminator
/// instruction.
#[derive(Debug, Clone)]
pub struct BasicBlock {
    /// Basic Block ID.
    pub(crate) id: BasicBlockID,
    /// List of instructions.
    pub instructions: Vec<instruction::InstructionInternalRef>,
    /// List of (direct) preceding basic blocks.
    pub(crate) predecessors: BTreeSet<usize>,
    /// List of (direct) succeeding basic blocks.
    pub(crate) successors: BTreeSet<usize>,
}

impl Display for BasicBlock {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "BasicBlock{}:", self.id)?;
        for instruction in self.instructions.iter() {
            write!(f, "  {}", instruction)?;
        }
        Ok(())
    }
}

impl BasicBlock {
    /// Create a new basic block.
    ///
    /// * `id`: Unique Basic Block ID (in the scope of the current function)
    ///
    /// # Examples
    /// ```
    /// use llvm_ir_parser::bitcode::basic_block::BasicBlock;
    ///
    /// let basic_block = BasicBlock::new(42);
    /// assert!(basic_block.get_id() == 42);
    /// ```
    pub fn new(id: BasicBlockID) -> Self {
        BasicBlock {
            id,
            instructions: Vec::new(),
            predecessors: BTreeSet::new(),
            successors: BTreeSet::new(),
        }
    }
    /// Get associated basic block ID.
    ///
    /// # Examples
    /// ```
    /// use llvm_ir_parser::bitcode::basic_block::BasicBlock;
    ///
    /// let basic_block = BasicBlock::new(42);
    /// assert!(basic_block.get_id() == 42);
    /// ```
    pub fn get_id(&self) -> BasicBlockID {
        self.id
    }
}

impl PartialEq for BasicBlock {
    fn eq(&self, other: &Self) -> bool {
        self.id.eq(&other.id)
    }
}

impl Eq for BasicBlock {}

impl PartialOrd for BasicBlock {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        self.id.partial_cmp(&other.id)
    }
}

impl Ord for BasicBlock {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        self.id.cmp(&other.id)
    }
}

/// Type alias for shared (mutable) basic block references.
pub type BasicBlockInternalRef = reference::InternalReference<BasicBlock>;

/// Type alias for shared (mutable) basic block references.
pub type BasicBlockRef = reference::Reference<BasicBlock>;
