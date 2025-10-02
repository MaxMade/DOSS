//! Framework for updating assembly.

use core::fmt::Display;

use alloc::collections::VecDeque;

use crate::lowered::function::Function;
use crate::lowered::instruction::Instruction;
use crate::lowered::position::Position;

/// Common trait for all update operations.
pub trait UpdateOperation {
    /// Get position of update.
    fn get_position(&self) -> Position;
}

/// Abstraction of a removed instruction
#[derive(Debug)]
pub struct Removal {
    position: Position,
}

impl Removal {
    /// Create a new [`Removal`] operation.
    pub fn new(position: Position) -> Self {
        Self { position }
    }
}

impl Display for Removal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "Remove@{}", self.position)
    }
}

impl UpdateOperation for Removal {
    fn get_position(&self) -> Position {
        self.position
    }
}

/// Abstraction of an inserted instruction
#[derive(Debug)]
pub struct Insertion {
    position: Position,
    instruction: Instruction,
}
impl Insertion {
    /// Create a new [`Insertion`] operation.
    pub fn new(position: Position, instruction: Instruction) -> Self {
        Self {
            position,
            instruction,
        }
    }
}

impl Display for Insertion {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "Insertion({})@{}", self.instruction, self.position)
    }
}

impl UpdateOperation for Insertion {
    fn get_position(&self) -> Position {
        self.position
    }
}

/// Abstraction of an updated instruction
#[derive(Debug)]
pub struct Replacement {
    position: Position,
    instruction: Instruction,
}

impl Replacement {
    /// Create a new [`Replacement`] operation.
    pub fn new(position: Position, instruction: Instruction) -> Self {
        Self {
            position,
            instruction,
        }
    }
}

impl Display for Replacement {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "Replacement({})@{}", self.instruction, self.position)
    }
}

impl UpdateOperation for Replacement {
    fn get_position(&self) -> Position {
        self.position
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

impl Display for Update {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Update::Removal(removal) => write!(f, "{}", removal),
            Update::Insertion(insertion) => write!(f, "{}", insertion),
            Update::Replacement(replacement) => write!(f, "{}", replacement),
        }
    }
}

impl UpdateOperation for Update {
    fn get_position(&self) -> Position {
        match self {
            Update::Removal(operation) => operation.get_position(),
            Update::Insertion(operation) => operation.get_position(),
            Update::Replacement(operation) => operation.get_position(),
        }
    }
}

/// Abstraction of appliable updates.
#[derive(Debug)]
pub struct Patching {
    updates: VecDeque<Update>,
}

impl Patching {
    /// Create a new [`Update`] instance.
    pub const fn new() -> Self {
        Self {
            updates: VecDeque::new(),
        }
    }

    /// Add update to be applied in future.
    pub fn add_update(&mut self, update: Update) {
        self.updates.push_back(update)
    }

    /// Apply updates.
    ///
    /// This function applies the previously added [`Update`]s. Hereby, all prior analysis results
    /// will be updated as well (e.g. the information of the
    /// [`LifetimePass`](crate::passes::analysis::lifetime::LifetimePass) will be updated and,
    /// thus, will remain valid).
    pub fn apply_updates(&mut self, function: &mut Function) {
        // Sort updates stably
        self.updates
            .make_contiguous()
            .sort_by(|a, b| a.get_position().cmp(&b.get_position()));

        //
        // Apply update
        //

        let symbol_id = function.get_symbol().id();
        let mut offset = 0isize;
        let mut prior_position: Option<Position> = None;
        while let Some(update) = self.updates.pop_front() {
            let position = update.get_position();

            // Sanity Check: address must match the given function
            if position.function() != symbol_id {
                panic!();
            }

            // Reset offset if another basic block is updated
            match prior_position {
                Some(prior_position) => {
                    if position.basic_block() != prior_position.basic_block() {
                        // Reset offset
                        offset = 0;
                    }
                }
                None => {
                    // Reset offset
                    offset = 0;
                }
            }

            // Apply update
            let basic_block = function.basic_block_by_id_mut(position.basic_block());
            match &update {
                Update::Removal(_) => {
                    let position = position + offset;
                    log::trace!(
                        "Remove instruction at {} (offset: {})",
                        position,
                        offset
                    );
                    basic_block.remove_instruction(position);
                    offset -= 1;
                }
                Update::Insertion(insertion) => {
                    let position = position + offset;
                    log::trace!(
                        "Inserted '{}' at {} (offset: {})",
                        insertion.instruction,
                        position,
                        offset
                    );
                    basic_block.insert_instruction(position, insertion.instruction.clone());
                    offset += 1;
                }
                Update::Replacement(replacement) => {
                    let position = position + offset;
                    log::trace!(
                        "Replacing using '{}' at {} (offset: {})",
                        replacement.instruction,
                        position,
                        offset
                    );
                    basic_block.replace_instruction(position, replacement.instruction.clone());
                }
            };

            // Update prior position
            prior_position = Some(position);
        }

        // Update position
        function.update_position_numbers();

        // Reset internal state
        self.updates.clear();
    }
}
