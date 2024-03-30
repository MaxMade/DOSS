//! Framework for updating assembly.

use alloc::string::String;

use crate::assembly::instruction::Instruction;

/// Basic block offset within a function.
pub type BasicBlockOffset = usize;

/// Line offset within basic block.
pub type LineOffset = usize;

/// Function identifier.
pub type FunctionIdentifier = String;

/// Common trait for all update operations.
pub trait UpdateOperation {
    /// Get [`FunctionIdentifier`]
    fn get_identifier(&self) -> &FunctionIdentifier;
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
    /// Create a new [`Removal`] operation.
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

impl UpdateOperation for Removal {
    fn get_identifier(&self) -> &FunctionIdentifier {
        &self.identifier
    }

    fn get_basic_block(&self) -> BasicBlockOffset {
        self.basic_block
    }

    fn get_line(&self) -> LineOffset {
        self.line
    }
}

/// Abstraction of an inserted instruction
#[derive(Debug)]
pub struct Insertion {
    identifier: FunctionIdentifier,
    basic_block: BasicBlockOffset,
    line: LineOffset,
    instruction: Instruction,
}

impl Insertion {
    /// Create a new [`Insertion`] operation.
    pub fn new(
        identifier: FunctionIdentifier,
        basic_block: BasicBlockOffset,
        line: LineOffset,
        instruction: Instruction,
    ) -> Self {
        Self {
            identifier,
            basic_block,
            line,
            instruction,
        }
    }
}

impl UpdateOperation for Insertion {
    fn get_identifier(&self) -> &FunctionIdentifier {
        &self.identifier
    }

    fn get_basic_block(&self) -> BasicBlockOffset {
        self.basic_block
    }

    fn get_line(&self) -> LineOffset {
        self.line
    }
}

/// Abstraction of an updated instruction
#[derive(Debug)]
pub struct Replacement {
    identifier: FunctionIdentifier,
    basic_block: BasicBlockOffset,
    line: LineOffset,
    instruction: Instruction,
}

impl Replacement {
    /// Create a new [`Replacement`] operation.
    pub fn new(
        identifier: FunctionIdentifier,
        basic_block: BasicBlockOffset,
        line: LineOffset,
        instruction: Instruction,
    ) -> Self {
        Self {
            identifier,
            basic_block,
            line,
            instruction,
        }
    }
}

impl UpdateOperation for Replacement {
    fn get_identifier(&self) -> &FunctionIdentifier {
        &self.identifier
    }

    fn get_basic_block(&self) -> BasicBlockOffset {
        self.basic_block
    }

    fn get_line(&self) -> LineOffset {
        self.line
    }
}

#[derive(Debug)]
pub enum Update {
    Removal(Removal),
    Insertion(Insertion),
    Replacement(Replacement),
}

impl UpdateOperation for Update {
    fn get_identifier(&self) -> &FunctionIdentifier {
        match self {
            Update::Removal(operation) => operation.get_identifier(),
            Update::Insertion(operation) => operation.get_identifier(),
            Update::Replacement(operation) => operation.get_identifier(),
        }
    }

    fn get_basic_block(&self) -> BasicBlockOffset {
        match self {
            Update::Removal(operation) => operation.get_basic_block(),
            Update::Insertion(operation) => operation.get_basic_block(),
            Update::Replacement(operation) => operation.get_basic_block(),
        }
    }

    fn get_line(&self) -> LineOffset {
        match self {
            Update::Removal(operation) => operation.get_line(),
            Update::Insertion(operation) => operation.get_line(),
            Update::Replacement(operation) => operation.get_line(),
        }
    }
}
