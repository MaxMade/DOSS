use alloc::collections::BTreeSet;
use alloc::vec::Vec;
use core::fmt::Display;

use crate::bitcode::instructions::instruction;
use crate::bitcode::reference;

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
    pub instructions: Vec<instruction::InstructionRef>,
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
    /// * `id`: Basic Block ID.
    pub(crate) fn new(id: BasicBlockID) -> Self {
        BasicBlock {
            id,
            instructions: Vec::new(),
            predecessors: BTreeSet::new(),
            successors: BTreeSet::new(),
        }
    }

    /// Add a new predecessors.
    ///
    /// * `basic_block`: Predecessor.
    #[allow(dead_code)]
    pub(crate) fn add_predecessor(&mut self, basic_block: &BasicBlock) {
        self.predecessors.insert(basic_block.id);
    }

    /// Add a new successors.
    ///
    /// * `basic_block`: Successor.
    #[allow(dead_code)]
    pub(crate) fn add_successor(&mut self, basic_block: &BasicBlock) {
        self.successors.insert(basic_block.id);
    }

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

pub type BasicBlockRef = reference::Reference<BasicBlock>;
