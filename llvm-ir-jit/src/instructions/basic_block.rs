//! Abstraction of a Basic Block

use core::fmt::Display;
use core::slice::Iter;
use core::slice::IterMut;

use alloc::vec::Vec;

use crate::instructions::instruction::Instruction;
use crate::instructions::instruction::LoweredInstruction;
use crate::instructions::label::Label;
use crate::instructions::phi::Phi;

use crate::passes::analysis::lifetime::Line;

/// Numeric basic block ID
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BasicBlockID(usize);

impl BasicBlockID {
    /// Check if basic block is entry node.
    pub const fn is_entry(&self) -> bool {
        self.0 == usize::MAX - 2
    }

    /// Check if basic block is exit node.
    pub const fn is_exit(&self) -> bool {
        self.0 == usize::MAX - 1
    }
}

impl<T: Into<usize>> From<T> for BasicBlockID {
    fn from(value: T) -> Self {
        Self(value.into())
    }
}

impl Display for BasicBlockID {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if self.0 == usize::MAX - 2 {
            return write!(f, "ENTRY");
        }

        if self.0 == usize::MAX - 1 {
            return write!(f, "EXIT");
        }

        write!(f, "BasicBlock{}", self.0)
    }
}

/// Entry basic block ID.
pub const ENTRY_BASIC_BLOCK_ID: BasicBlockID = BasicBlockID(RAW_ENTRY_BASIC_BLOCK_ID);
const RAW_ENTRY_BASIC_BLOCK_ID: usize = usize::MAX - 2;

/// Exit basic block ID.
pub const EXIT_BASIC_BLOCK_ID: BasicBlockID = BasicBlockID(RAW_EXIT_BASIC_BLOCK_ID);
const RAW_EXIT_BASIC_BLOCK_ID: usize = usize::MAX - 1;

/// Entry basic block.
pub const ENTRY_BASIC_BLOCK: BasicBlock = BasicBlock {
    id: ENTRY_BASIC_BLOCK_ID,
    label: Label::new(RAW_ENTRY_BASIC_BLOCK_ID),
    instructions: Vec::new(),
    phi_functions: Vec::new(),
};

/// Entry basic block.
pub const EXIT_BASIC_BLOCK: BasicBlock = BasicBlock {
    id: EXIT_BASIC_BLOCK_ID,
    label: Label::new(RAW_EXIT_BASIC_BLOCK_ID),
    instructions: Vec::new(),
    phi_functions: Vec::new(),
};

/// Basic block containing lowered instructions.
#[derive(Debug, Clone)]
pub struct BasicBlock {
    /// Basic Block ID.
    pub id: BasicBlockID,

    /// Instructions associated with basic block.
    instructions: Vec<Instruction>,

    /// Label associated with basic block
    label: Label,

    /// List of Phi functions.
    phi_functions: Vec<Phi>,
}

impl BasicBlock {
    /// Create a new  basic block
    pub fn new(id: BasicBlockID, label: Label) -> Self {
        Self {
            id,
            label,
            instructions: Vec::new(),
            phi_functions: Vec::new(),
        }
    }

    /// Get ID of basic block.
    pub const fn get_id(&self) -> BasicBlockID {
        self.id
    }

    /// Check if basic block is entry node.
    pub const fn is_entry(&self) -> bool {
        self.id.is_entry()
    }

    /// Check if basic block is exit node.
    pub const fn is_exit(&self) -> bool {
        self.id.is_exit()
    }

    /// Remove instruction from basic block
    ///
    /// # Safety
    /// This functions allows to remove last instruction of the basic block which
    /// typically refer to its terminator instruction. Some passes rely on the
    /// existance of a terminator Instruction at the end of each basic block.
    ///
    /// # Caution
    /// This function will **not** update the line nubmering. An explicit call of
    /// [`Function::update_line_numbers`](crate::instructions::function::Function::update_line_numbers)
    /// is necessary.
    ///
    /// # Panics
    /// If a line outside of `[self.first_line() + 1, self.first_line()] is specified, `panic!`
    /// will be triggered.
    pub fn remove_instruction(&mut self, line: Line) -> Instruction {
        let first_line = self.first_line();
        let last_line = self.last_line();

        if line <= first_line || line > last_line {
            panic!(
                "Unable to remove line {} from basic block containg lines {} - {}",
                line, first_line, last_line
            );
        }

        self.instructions.remove(line - first_line - 1)
    }

    /// Insert instruction into basic block
    ///
    /// # Safety
    /// This functions allows to upate the last instruction of the basic block which typically
    /// refer to its terminator instruction. Some passes rely on the existance of a terminator
    /// Instruction at the end of each basic block.
    ///
    /// # Caution
    /// This function will **not** update the line nubmering. An explicit call of
    /// [`Function::update_line_numbers`](crate::instructions::function::Function::update_line_numbers) or
    /// [`Self::update_line_numbers`] is necessary.
    ///
    /// # Panics
    /// If a line outside of `[1, self.instructions.last().unwrap().get_idx()] is specified,
    /// `panic!` will be triggered. `0` is reserved for the label associated with the basic block.
    pub fn insert_instruction(&mut self, line: Line, instruction: Instruction) {
        let first_line = self.first_line();
        let last_line = self.last_line();

        if line <= first_line || line > last_line {
            panic!(
                "Unable to insert line {} from basic block containg lines {} - {}",
                line, first_line, last_line
            );
        }

        self.instructions.insert(line - first_line - 1, instruction)
    }

    /// Append instruction to basic block
    ///
    /// # Caution
    /// This function will **not** update the line nubmering. An explicit call of
    /// [`Function::update_line_numbers`](crate::instructions::function::Function::update_line_numbers) or
    /// [`Self::update_line_numbers`] is necessary.
    ///
    /// # Safety
    /// This functions allows to update last instruction of the basic block which
    /// typically refer to its terminator instruction. Some passes rely on the
    /// existance of a terminator Instruction at the end of each basic block.
    pub fn append_instruction(&mut self, instruction: Instruction) {
        self.instructions.push(instruction)
    }

    /// Get an iterator over all instructions.
    pub fn instructions(&self) -> Iter<'_, Instruction> {
        self.instructions.iter()
    }

    /// Get a mutable iterator over all instructions.
    pub fn instructions_mut(&mut self) -> IterMut<'_, Instruction> {
        self.instructions.iter_mut()
    }

    /// Get [`Line`] number of first instruction
    pub fn first_line(&self) -> Line {
        self.label.get_idx()
    }

    /// Get [`Line`] number of last instruction
    pub fn last_line(&self) -> Line {
        if self.instructions.len() == 0 {
            return self.label.get_idx();
        }
        self.instructions.last().unwrap().get_idx()
    }

    /// Get number of instructions.
    pub fn num_instructions(&self) -> usize {
        self.instructions.len()
    }

    /// Get reference to label of basic block
    pub fn label(&self) -> &Label {
        &self.label
    }

    /// Get mutable reference to label of basic block
    pub fn label_mut(&mut self) -> &mut Label {
        &mut self.label
    }

    /// Return terminator (if any).
    pub fn terminator(&self) -> Option<Instruction> {
        if let Some(instruction) = self.instructions.last() {
            if instruction.is_terminator() {
                return Some(instruction.clone());
            }
        }
        None
    }

    /// Add a new `Phi` function to basic block.
    pub fn add_phi(&mut self, phi: Phi) {
        self.phi_functions.push(phi);
    }

    /// Get an iterator over all phi functions
    pub fn phi(&self) -> Iter<'_, Phi> {
        self.phi_functions.iter()
    }

    /// Get a mutable iterator over all phi functions
    pub fn phi_mut(&mut self) -> IterMut<'_, Phi> {
        self.phi_functions.iter_mut()
    }

    /// Mark all phi functions as resolved.
    pub fn resolve_phi(&mut self) {
        self.phi_functions.clear();
    }

    /// Explicitly update line numbering after insertion/deletion.
    pub fn update_line_numbers(&mut self) {
        let mut line = self.label.get_idx();
        for phi in self.phi_functions.iter_mut() {
            phi.set_idx(line);
        }
        line += 1;

        for instruction in self.instructions.iter_mut() {
            instruction.set_idx(line);
            line += 1;
        }
    }
}
