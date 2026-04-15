//! Abstraction of a Basic Block

use core::fmt::Display;
use core::slice::Iter;
use core::slice::IterMut;

use alloc::collections::btree_map::BTreeMap;
use alloc::collections::btree_map::Keys;
use alloc::collections::btree_set;
use alloc::collections::btree_set::BTreeSet;
use alloc::vec::Vec;

use crate::compiler::symbol::SymbolID;
use crate::lowered::instruction::Instruction;
use crate::lowered::instruction::LoweredInstruction;
use crate::lowered::label::Label;
use crate::lowered::operand::Operand;
use crate::lowered::operand::PhysicalRegister;
use crate::lowered::operand::VirtualRegister;
use crate::lowered::phi::Phi;
use crate::lowered::position::Position;

/// Numeric basic block ID
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BasicBlockID(isize);

impl BasicBlockID {
    const RAW_ENTRY_BASIC_BLOCK_ID: isize = -1;
    const RAW_EXIT_BASIC_BLOCK_ID: isize = isize::MAX;

    /// Entry basic block ID.
    pub const ENTRY: Self = BasicBlockID(Self::RAW_ENTRY_BASIC_BLOCK_ID);

    /// Exit basic block ID.
    pub const EXIT: Self = BasicBlockID(Self::RAW_EXIT_BASIC_BLOCK_ID);

    /// Minimal (regular) [`BasicBlockID`]
    pub const MIN: Self = BasicBlockID(0);

    /// Maximal (regular) [`BasicBlockID`]
    pub const MAX: Self = BasicBlockID(isize::MAX - 1);

    /// Create a new (regular) [`BasicBlockID`]
    pub fn new(id: usize) -> Self {
        Self(isize::try_from(id).unwrap())
    }

    /// Check if basic block is entry node.
    pub const fn is_entry(&self) -> bool {
        self.0 == Self::RAW_ENTRY_BASIC_BLOCK_ID
    }

    /// Check if basic block is exit node.
    pub const fn is_exit(&self) -> bool {
        self.0 == Self::RAW_EXIT_BASIC_BLOCK_ID
    }
}

impl Display for BasicBlockID {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if self.is_entry() {
            return write!(f, "ENTRY");
        }

        if self.is_exit() {
            return write!(f, "EXIT");
        }

        write!(f, "BasicBlockID({})", self.0)
    }
}

/// Basic block containing lowered instructions.
#[derive(Debug, Clone)]
pub struct BasicBlock {
    /// Basic Block ID.
    id: BasicBlockID,

    /// Associated function.
    function: SymbolID,

    /// Instructions associated with basic block.
    instructions: Vec<Instruction>,

    /// Label associated with basic block
    label: Label,

    /// List of Phi functions.
    phi_functions: Vec<Phi>,
}

impl BasicBlock {
    /// Create `ENTRY` [`BasicBlock`].
    pub const fn entry(function: SymbolID, label: Label) -> BasicBlock {
        BasicBlock {
            id: BasicBlockID::ENTRY,
            function,
            label,
            instructions: Vec::new(),
            phi_functions: Vec::new(),
        }
    }

    /// Create `EXIT` [`BasicBlock`].
    pub const fn exit(function: SymbolID, label: Label) -> BasicBlock {
        BasicBlock {
            id: BasicBlockID::EXIT,
            function,
            label,
            instructions: Vec::new(),
            phi_functions: Vec::new(),
        }
    }

    /// Create a new  basic block
    pub fn new(function: SymbolID, id: BasicBlockID, label: Label) -> Self {
        Self {
            id,
            label,
            function,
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
    /// This function will **not** update the position nubmering. An explicit call of
    /// [`Function::update_position_numbers`](crate::lowered::function::Function::update_position_numbers)
    /// is necessary.
    ///
    /// # Panics
    /// - If the associated function index (`[Symbol`]) of `self` does not match
    /// `position.function()`, `panic!` will be triggered.
    /// - If the associated basic block ID (`[BasicBlockID`]) of `self` does not match
    /// `position.basic_block()`, `panic!` will be triggered.
    /// - If `position.get_instruction()` equals `self.label.get_idx()` or the
    /// [`InstructionIndex`](crate::lowered::instruction::InstructionIndex)
    /// is out of bounds, `panic!` will be triggered.
    pub fn remove_instruction(&mut self, position: Position) -> Instruction {
        if self.function != position.function() {
            panic!(
                "Position does not target correct function (Expected: {}, Got: {})!",
                self.function,
                position.function()
            );
        }

        if self.id != position.basic_block() {
            panic!(
                "Position does not target correct basic block (Expected: {}, Got: {})!",
                self.id,
                position.basic_block()
            );
        }

        let offset = usize::from(position.instruction());
        if offset == 0 || offset > self.instructions.len() {
            panic!(
                "Instruction index of position is out of bounds (Expected: [1 - {}], Got: {})!",
                self.instructions.len(),
                offset
            );
        }

        self.instructions.remove(offset - 1)
    }

    /// Insert instruction into basic block
    ///
    /// # Safety
    /// This functions allows to upate the last instruction of the basic block which typically
    /// refer to its terminator instruction. Some passes rely on the existance of a terminator
    /// Instruction at the end of each basic block.
    ///
    /// # Caution
    /// This function will **not** update the position numbering. An explicit call of
    /// [`Function::update_position_numbers`](crate::lowered::function::Function::update_position_numbers) or
    /// [`Self::update_position_numbers`] is necessary.
    ///
    /// # Panics
    /// - If the associated function index (`[Symbol`]) of `self` does not match
    /// `position.function()`, `panic!` will be triggered.
    /// - If the associated basic block ID (`[BasicBlockID`]) of `self` does not match
    /// `position.basic_block()`, `panic!` will be triggered.
    /// - If `position.get_instruction()` equals `self.label.get_idx()` or the
    /// [`InstructionIndex`](crate::lowered::instruction::InstructionIndex)
    /// is out of bounds, `panic!` will be triggered.
    pub fn insert_instruction(&mut self, position: Position, instruction: Instruction) {
        if self.function != position.function() {
            panic!(
                "Position does not target correct function (Expected: {}, Got: {})!",
                self.function,
                position.function()
            );
        }

        if self.id != position.basic_block() {
            panic!(
                "Position does not target correct basic block (Expected: {}, Got: {})!",
                self.id,
                position.basic_block()
            );
        }

        let offset = usize::from(position.instruction());
        if offset == 0 || offset > self.instructions.len() {
            panic!(
                "Instruction index of position is out of bounds (Expected: [1 - {}], Got: {})!",
                self.instructions.len(),
                offset
            );
        }

        self.instructions.insert(offset - 1, instruction)
    }

    /// Replace instruction of basic block
    ///
    /// # Safety
    /// This functions allows to upate the last instruction of the basic block which typically
    /// refer to its terminator instruction. Some passes rely on the existance of a terminator
    /// Instruction at the end of each basic block.
    ///
    /// # Caution
    /// This function will **not** update the position numbering. An explicit call of
    /// [`Function::update_position_numbers`](crate::lowered::function::Function::update_position_numbers) or
    /// [`Self::update_position_numbers`] is necessary.
    ///
    /// # Panics
    /// - If the associated function index (`[Symbol`]) of `self` does not match
    /// `position.function()`, `panic!` will be triggered.
    /// - If the associated basic block ID (`[BasicBlockID`]) of `self` does not match
    /// `position.basic_block()`, `panic!` will be triggered.
    /// - If `position.get_instruction()` equals `self.label.get_idx()` or the
    /// [`InstructionIndex`](crate::lowered::instruction::InstructionIndex)
    /// is out of bounds, `panic!` will be triggered.
    pub fn replace_instruction(&mut self, position: Position, instruction: Instruction) {
        if self.function != position.function() {
            panic!(
                "Position does not target correct function (Expected: {}, Got: {})!",
                self.function,
                position.function()
            );
        }

        if self.id != position.basic_block() {
            panic!(
                "Position does not target correct basic block (Expected: {}, Got: {})!",
                self.id,
                position.basic_block()
            );
        }

        let offset = usize::from(position.instruction());
        if offset == 0 || offset > self.instructions.len() {
            panic!(
                "Instruction index of position is out of bounds (Expected: [1 - {}], Got: {})!",
                self.instructions.len(),
                offset
            );
        }

        self.instructions[offset - 1] = instruction;
    }

    /// Prepend instruction to basic block
    ///
    /// # Caution
    /// This function will **not** update the position nubmering. An explicit call of
    /// [`Function::update_position_numbers`](crate::lowered::function::Function::update_position_numbers) or
    /// [`Self::update_position_numbers`] is necessary.
    pub fn prepend_instruction(&mut self, instruction: Instruction) {
        self.instructions.insert(0, instruction);
    }

    /// Append instruction to basic block
    ///
    /// # Caution
    /// This function will **not** update the position nubmering. An explicit call of
    /// [`Function::update_position_numbers`](crate::lowered::function::Function::update_position_numbers) or
    /// [`Self::update_position_numbers`] is necessary.
    ///
    /// # Safety
    /// This functions allows to update last instruction of the basic block which
    /// typically refer to its terminator instruction. Some passes rely on the
    /// existance of a terminator Instruction at the end of each basic block.
    pub fn append_instruction(&mut self, instruction: Instruction) {
        self.instructions.push(instruction)
    }

    /// Append non-terminator instruction to basic block
    ///
    /// If last instruction of basic block refers to terminator instruction,
    /// insert it before. Otherwise, append it.
    ///
    /// # Caution
    /// This function will **not** update the position nubmering. An explicit call of
    /// [`Function::update_position_numbers`](crate::lowered::function::Function::update_position_numbers) or
    /// [`Self::update_position_numbers`] is necessary.
    pub fn append_non_terminator_instruction(&mut self, instruction: Instruction) {
        if let Some(last) = self.instructions.last() {
            if last.is_terminator() {
                self.instructions
                    .insert(self.instructions.len() - 1, instruction);
                return;
            }
        }

        self.append_instruction(instruction);
    }

    /// Get an iterator over all instructions.
    pub fn instructions(&self) -> Iter<'_, Instruction> {
        self.instructions.iter()
    }

    /// Get a mutable iterator over all instructions.
    pub fn instructions_mut(&mut self) -> IterMut<'_, Instruction> {
        self.instructions.iter_mut()
    }

    /// Get [`Position`] number of first instruction
    pub fn first_position(&self) -> Position {
        Position::new(self.function, self.get_id(), self.label.get_idx())
    }

    /// Get [`Position`] number of last instruction
    pub fn last_position(&self) -> Position {
        match self.instructions.last() {
            Some(instruction) => Position::new(self.function, self.get_id(), instruction.get_idx()),
            None => Position::new(self.function, self.get_id(), self.label.get_idx()),
        }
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

    /// Explicitly update position numbering after insertion/deletion.
    pub fn update_position_numbers(&mut self) {
        let mut position = self.label.get_idx();
        for phi in self.phi_functions.iter_mut() {
            phi.set_idx(position);
        }

        for instruction in self.instructions.iter_mut() {
            position += 1usize;
            instruction.set_idx(position);
        }
    }
}
