//! Abstraction of a function.

use core::borrow::{Borrow, BorrowMut};

use alloc::string::String;
use alloc::vec::Vec;

use crate::assembly::basic_block::BasicBlock;

/// Function containing assembly instructions.
#[derive(Debug, Clone)]
pub struct Function {
    identifier: String,
    global: bool,
    basic_blocks: Vec<BasicBlock>,
}

impl Borrow<String> for Function {
    fn borrow(&self) -> &String {
        self.identifier.borrow()
    }
}

impl BorrowMut<String> for Function {
    fn borrow_mut(&mut self) -> &mut String {
        self.identifier.borrow_mut()
    }
}

impl Eq for Function {}

impl PartialEq for Function {
    fn eq(&self, other: &Self) -> bool {
        self.identifier.eq(&other.identifier)
    }
}

impl Ord for Function {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        self.identifier.cmp(&other.identifier)
    }
}

impl PartialOrd for Function {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        self.identifier.partial_cmp(&other.identifier)
    }
}

impl Function {
    /// Create a new function.
    pub fn new(identifier: String, global: bool) -> Self {
        Self {
            identifier,
            global,
            basic_blocks: Vec::new(),
        }
    }

    /// Get function identifier.
    pub fn identifier(&self) -> &str {
        self.identifier.as_str()
    }

    /// Check if function is globally visible.
    pub fn is_global(&self) -> bool {
        self.global
    }

    /// Get an interator over all [`BasicBlock`]
    pub fn basic_blocks(&self) -> &[BasicBlock] {
        &self.basic_blocks[..]
    }

    /// Get a mutable interator over all [`BasicBlock`]
    pub fn basic_blocks_mut(&mut self) -> &mut [BasicBlock] {
        &mut self.basic_blocks[..]
    }

    /// Append a new `basic_block`.
    pub fn append_basic_block(&mut self, basic_block: BasicBlock) {
        self.basic_blocks.push(basic_block);
    }
}
