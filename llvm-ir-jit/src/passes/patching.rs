//! Framework for updating assembly.

use core::fmt::Display;

use alloc::collections::btree_set::BTreeSet;
use alloc::collections::VecDeque;
use alloc::vec::Vec;

use crate::assembler::allocator::Allocator;
use crate::assembler::assembler::Assembler;
use crate::instructions::instruction::Instruction;
use crate::instructions::position::Position;
use crate::jit::JITCompiler;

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
    pub fn new() -> Self {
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
    pub fn apply_updates<Alloc: Allocator, Asm: Assembler<Alloc>>(
        &mut self,
        jit: &mut JITCompiler<Alloc, Asm>,
    ) {
        // Sort updates stably
        self.updates
            .make_contiguous()
            .sort_by(|a, b| a.get_position().cmp(&b.get_position()));

        // Apply updates
        let mut applied_updates = Vec::new();

        // Examine all functions (to get a mutable reference)
        let mut updated_functions = BTreeSet::new();
        while let Some(mut function) = jit.lowered_functions.pop_first() {
            let function_idx = function.get_idx();

            // Iterate over all updates
            let mut offset = 0isize;
            let mut prior_position: Option<Position> = None;
            let mut remaining_updates = Vec::new();
            while let Some(update) = self.updates.pop_front() {
                let position = update.get_position();

                // Skip every update which does not address the current function
                if position.function() != function_idx {
                    remaining_updates.push(update);
                    continue;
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
                    Update::Removal(_) => todo!(),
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

                // Mark update as applied
                applied_updates.push(update);
            }

            // Re-add all remaining updates
            assert!(self.updates.is_empty());
            self.updates = VecDeque::from(remaining_updates);

            // Step 4: Mark function as processed
            updated_functions.insert(function);
        }
        jit.lowered_functions = updated_functions;

        // Re-add updates
        assert!(
            self.updates.is_empty(),
            "Expected empty set, got {:?}",
            self.updates
        );
        self.updates = VecDeque::from(applied_updates);

        // Sort updates stably (again)
        self.updates
            .make_contiguous()
            .sort_by(|a, b| a.get_position().cmp(&b.get_position()));

        // Try to update lifetime analysis results
        for function in jit.lowered_functions.iter() {
            // Check if lifetime analysis is available
            let lifetimes = match jit.lifetimes.get_mut(&function.get_idx()) {
                Some(lifetimes) => lifetimes,
                None => {
                    continue;
                }
            };

            // Iterate over all lifetimes
            let mut updated_lifetimes = Vec::new();
            while let Some(mut lifetime) = lifetimes.remove_lifetime() {
                // Iterate over ranges
                for range in lifetime.ranges_mut() {
                    // Check if ranges correlates with update
                    for update in self.updates.iter() {
                        let shift = match update {
                            Update::Removal(_) => -1isize,
                            Update::Insertion(_) => 1isize,
                            Update::Replacement(_) => 0isize,
                        };

                        let from_position = range.get_from();
                        let update_position = update.get_position();
                        if from_position.basic_block() == update_position.basic_block() {
                            if update_position.instruction() <= from_position.instruction() {
                                let new_from_position = from_position + shift;
                                log::trace!(
                                    "Updates 'from' lifetime analysis result: {} => {} (due to {})",
                                    from_position,
                                    new_from_position,
                                    update
                                );
                                range.set_from(new_from_position);
                            }
                        }

                        let to_position = range.get_to();
                        let update_position = update.get_position();
                        if to_position.basic_block() == update_position.basic_block() {
                            if update_position.instruction() <= to_position.instruction() {
                                let new_to_position = to_position + shift;
                                log::trace!(
                                    "Updates 'to' lifetime analysis result: {} => {} (due to {})",
                                    to_position,
                                    new_to_position,
                                    update
                                );
                                range.set_to(new_to_position);
                            }
                        }
                    }
                }

                updated_lifetimes.push(lifetime);
            }

            // Re-add lifetime information
            for updated_lifetime in updated_lifetimes.into_iter() {
                lifetimes.add_lifetime(updated_lifetime);
            }
        }

        // Update position
        let mut updated_functions = BTreeSet::new();
        while let Some(mut function) = jit.lowered_functions.pop_first() {
            function.update_position_numbers();
            updated_functions.insert(function);
        }
        jit.lowered_functions = updated_functions;
    }
}
