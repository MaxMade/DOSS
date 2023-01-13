use core::fmt::Display;
use std::collections::HashSet;

use crate::bitcode::instructions::instruction;
use crate::bitcode::reference;

/// Basic block ID.
pub type BasicBlockID = usize;

/// Basic Block.
///
/// Each basic block consists of a series of instruction which will be ended with an terminator
/// instruction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BasicBlock {
    /// Basic Block ID.
    pub(in crate::bitcode) id: BasicBlockID,
    /// List of instructions.
    pub instructions: Vec<instruction::InstructionRef>,
    /// List of (direct) preceding basic blocks.
    pub(in crate::bitcode) predecessors: HashSet<usize>,
    /// List of (direct) succeeding basic blocks.
    pub(in crate::bitcode) successors: HashSet<usize>,
}

impl Display for BasicBlock {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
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
    pub(in crate::bitcode) fn new(id: BasicBlockID) -> Self {
        BasicBlock {
            id,
            instructions: Vec::new(),
            predecessors: HashSet::new(),
            successors: HashSet::new(),
        }
    }

    /// Add a new predecessors.
    ///
    /// * `basic_block`: Predecessor.
    #[allow(dead_code)]
    pub(in crate::bitcode) fn add_predecessor(&mut self, basic_block: &BasicBlock) {
        self.predecessors.insert(basic_block.id);
    }

    /// Add a new successors.
    ///
    /// * `basic_block`: Successor.
    #[allow(dead_code)]
    pub(in crate::bitcode) fn add_successor(&mut self, basic_block: &BasicBlock) {
        self.successors.insert(basic_block.id);
    }

    pub fn get_id(&self) -> BasicBlockID {
        self.id
    }
}

pub type BasicBlockRef = reference::Reference<BasicBlock>;
