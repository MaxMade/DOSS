//! Abstraction of a function.

use alloc::string::String;
use alloc::vec::Vec;
use core::hash::Hash;

use crate::instructions::basic_block::BasicBlock;
use crate::instructions::basic_block::ENTRY_BASIC_BLOCK;
use crate::instructions::basic_block::EXIT_BASIC_BLOCK;

/// Abstraction of a function.
#[derive(Debug, Clone)]
pub struct Function {
    identifier: String,
    basic_blocks: Vec<BasicBlock>,
}

impl PartialEq for Function {
    fn eq(&self, other: &Self) -> bool {
        self.identifier.eq(&other.identifier)
    }
}

impl Eq for Function {}

impl PartialOrd for Function {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        self.identifier.partial_cmp(&other.identifier)
    }
}

impl Ord for Function {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        self.identifier.cmp(&other.identifier)
    }
}

impl Hash for Function {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.identifier.hash(state)
    }
}

impl Function {
    /// Create a new empty function
    pub fn new(identifier: String) -> Self {
        Self {
            identifier,
            basic_blocks: alloc::vec![ENTRY_BASIC_BLOCK.clone(), EXIT_BASIC_BLOCK.clone()],
        }
    }
}
