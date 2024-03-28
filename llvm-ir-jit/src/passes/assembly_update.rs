//! Framework for updating assembly.

use alloc::string::String;

/// Basic block offset within a function.
pub type BasicBlockOffset = usize;

/// Line offset within basic block.
pub type LineOffset = usize;

/// Function identifier.
pub type FunctionIdentifier = String;

/// Common trait for all update operations.
pub trait UpdateOperation {
    /// Get [`FunctionIdentifier`]
    fn get_identifier(&self) -> FunctionIdentifier;
    /// Get [`BasicBlockOffset`]
    fn get_basic_block(&self) -> BasicBlockOffset;
    /// Get [`LineOffset`]
    fn get_line(&self) -> LineOffset;
}

impl Eq for dyn UpdateOperation {}

impl PartialEq for dyn UpdateOperation {
    fn eq(&self, other: &Self) -> bool {
        self.get_identifier() == other.get_identifier()
            && self.get_basic_block() == other.get_basic_block()
            && self.get_line() == other.get_line()
    }
}

impl Ord for dyn UpdateOperation {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        match self.get_identifier().cmp(&other.get_identifier()) {
            core::cmp::Ordering::Less => return core::cmp::Ordering::Less,
            core::cmp::Ordering::Equal => return core::cmp::Ordering::Equal,
            core::cmp::Ordering::Greater => { /* Check next member */ }
        }

        match self.get_basic_block().cmp(&other.get_basic_block()) {
            core::cmp::Ordering::Less => return core::cmp::Ordering::Less,
            core::cmp::Ordering::Equal => return core::cmp::Ordering::Equal,
            core::cmp::Ordering::Greater => { /* Check next member */ }
        }

        self.get_line().cmp(&other.get_line())
    }
}

impl PartialOrd for dyn UpdateOperation {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        match self.get_identifier().partial_cmp(&other.get_identifier()) {
            Some(core::cmp::Ordering::Less) => return Some(core::cmp::Ordering::Less),
            Some(core::cmp::Ordering::Equal) => return Some(core::cmp::Ordering::Equal),
            _ => { /* Check next member */ }
        }

        match self.get_basic_block().partial_cmp(&other.get_basic_block()) {
            Some(core::cmp::Ordering::Less) => return Some(core::cmp::Ordering::Less),
            Some(core::cmp::Ordering::Equal) => return Some(core::cmp::Ordering::Equal),
            _ => { /* Check next member */ }
        }

        self.get_line().partial_cmp(&other.get_line())
    }
}

/// Abstraction of a removed instruction
#[derive(Debug)]
pub struct Removal {
    identifier: FunctionIdentifier,
    basic_block: BasicBlockOffset,
    line: LineOffset,
}


impl Removal {
    pub fn new(
        identifier: FunctionIdentifier,
        basic_block: BasicBlockOffset,
        line: LineOffset,
    ) -> Self {
        Self {
            identifier,
            basic_block,
            line,
        }
    }
}
