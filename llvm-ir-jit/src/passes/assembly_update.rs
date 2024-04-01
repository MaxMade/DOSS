//! Framework for updating assembly.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use crate::assembly::function::Function;
use crate::assembly::instruction::Instruction;

/// Zero-index line offset within a basic block.
pub type LineOffset = usize;

/// Zero-index basic block offset within a function.
pub type BasicBlockOffset = usize;

/// Common trait for all update operations.
pub trait UpdateOperation {
    /// Get [`BasicBlockOffset`]
    fn get_basic_block(&self) -> BasicBlockOffset;
    /// Get [`LineOffset`]
    fn get_line(&self) -> LineOffset;
}

impl Eq for dyn UpdateOperation {}

impl PartialEq for dyn UpdateOperation {
    fn eq(&self, other: &Self) -> bool {
        self.get_basic_block() == other.get_basic_block() && self.get_line() == other.get_line()
    }
}

impl Ord for dyn UpdateOperation {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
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
    basic_block: BasicBlockOffset,
    line: LineOffset,
}

impl Removal {
    /// Create a new [`Removal`] operation.
    pub fn new(basic_block: BasicBlockOffset, line: LineOffset) -> Self {
        Self { basic_block, line }
    }
}

impl UpdateOperation for Removal {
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
    basic_block: BasicBlockOffset,
    line: LineOffset,
    instruction: Instruction,
}

impl Insertion {
    /// Create a new [`Insertion`] operation.
    pub fn new(basic_block: BasicBlockOffset, line: LineOffset, instruction: Instruction) -> Self {
        Self {
            basic_block,
            line,
            instruction,
        }
    }
}

impl UpdateOperation for Insertion {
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
    basic_block: BasicBlockOffset,
    line: LineOffset,
    instruction: Instruction,
}

impl Replacement {
    /// Create a new [`Replacement`] operation.
    pub fn new(basic_block: BasicBlockOffset, line: LineOffset, instruction: Instruction) -> Self {
        Self {
            basic_block,
            line,
            instruction,
        }
    }
}

impl UpdateOperation for Replacement {
    fn get_basic_block(&self) -> BasicBlockOffset {
        self.basic_block
    }

    fn get_line(&self) -> LineOffset {
        self.line
    }
}

/// Abstraction of an Update
#[derive(Debug)]
pub enum Update {
    /// Removal operation.
    Removal(Removal),
    /// Insertion operation.
    Insertion(Insertion),
    /// Replacement operation.
    Replacement(Replacement),
}

impl Eq for Update {}

impl PartialEq for Update {
    fn eq(&self, other: &Self) -> bool {
        let a = match self {
            Update::Removal(operation) => operation as &dyn UpdateOperation,
            Update::Insertion(operation) => operation as &dyn UpdateOperation,
            Update::Replacement(operation) => operation as &dyn UpdateOperation,
        };

        let b = match other {
            Update::Removal(operation) => operation as &dyn UpdateOperation,
            Update::Insertion(operation) => operation as &dyn UpdateOperation,
            Update::Replacement(operation) => operation as &dyn UpdateOperation,
        };

        a.eq(b)
    }
}

impl PartialOrd for Update {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        let a = match self {
            Update::Removal(operation) => operation as &dyn UpdateOperation,
            Update::Insertion(operation) => operation as &dyn UpdateOperation,
            Update::Replacement(operation) => operation as &dyn UpdateOperation,
        };

        let b = match other {
            Update::Removal(operation) => operation as &dyn UpdateOperation,
            Update::Insertion(operation) => operation as &dyn UpdateOperation,
            Update::Replacement(operation) => operation as &dyn UpdateOperation,
        };

        a.partial_cmp(b)
    }
}

impl Ord for Update {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        let a = match self {
            Update::Removal(operation) => operation as &dyn UpdateOperation,
            Update::Insertion(operation) => operation as &dyn UpdateOperation,
            Update::Replacement(operation) => operation as &dyn UpdateOperation,
        };

        let b = match other {
            Update::Removal(operation) => operation as &dyn UpdateOperation,
            Update::Insertion(operation) => operation as &dyn UpdateOperation,
            Update::Replacement(operation) => operation as &dyn UpdateOperation,
        };

        a.cmp(b)
    }
}

impl UpdateOperation for Update {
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

/// Abstraction of appliable updates.
pub struct Updates<Information> {
    information: BTreeMap<(BasicBlockOffset, LineOffset), Information>,
    updates: Vec<Update>,
}

impl<Information> Updates<Information> {
    /// Create a new [`Updates`] instance.
    pub fn new() -> Self {
        Self {
            information: BTreeMap::new(),
            updates: Vec::new(),
        }
    }

    /// Store context specific information
    pub fn store_information(
        &mut self,
        basic_block: BasicBlockOffset,
        line: LineOffset,
        information: Information,
    ) -> Option<Information> {
        self.information.insert((basic_block, line), information)
    }

    /// Get stored context specific information
    pub fn get_information(
        &self,
        basic_block: BasicBlockOffset,
        line: LineOffset,
    ) -> Option<&Information> {
        self.information.get(&(basic_block, line))
    }

    /// Add update to be applied in future.
    pub fn add_update(&mut self, update: Update) {
        self.updates.push(update)
    }

    /// Apply updates
    pub fn apply_updates(&mut self, function: &mut Function) {
        // Sort updates stably
        self.updates.sort();

        let mut offset: isize = 0;
        let mut prior_basic_block = None;
        for update in self.updates.iter() {
            // Reset internal state if necessary
            if matches!(prior_basic_block, Some(prior_basic_block) if prior_basic_block != update.get_basic_block())
            {
                prior_basic_block = Some(update.get_basic_block());
                offset = 0;
            }

            // Apply update
            let basic_block = update.get_basic_block();
            let line = update.get_line();
            match update {
                Update::Removal(_removal) => {
                    function.basic_blocks_mut()[basic_block]
                        .remove_instruction(usize::try_from(line as isize + offset).unwrap());
                    offset -= 1;
                }
                Update::Insertion(insertion) => {
                    function.basic_blocks_mut()[basic_block].insert_instruction(
                        usize::try_from(line as isize + offset).unwrap(),
                        insertion.instruction.clone(),
                    );
                    offset += 1;
                }
                Update::Replacement(replacement) => {
                    function.basic_blocks_mut()[basic_block].replace_instruction(
                        usize::try_from(line as isize + offset).unwrap(),
                        replacement.instruction.clone(),
                    );
                }
            }
        }

        // Mark updates as processed
        self.updates.clear();
        self.information.clear();
    }
}
