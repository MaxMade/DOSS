//! Abstraction of a Basic Block

use core::mem;

use alloc::vec::Vec;

use crate::assembly::instruction::Instruction;

/// Basic block containing assembly instructions.
#[derive(Debug, Clone)]
pub struct BasicBlock {
    /// Instructions associated with basic block.
    instructions: Vec<Instruction>,
}

impl BasicBlock {
    /// Create a new  basic block
    pub fn new() -> Self {
        Self {
            instructions: Vec::new(),
        }
    }

    /// Get an interator over all [`Instruction`]
    pub fn instructions(&self) -> &[Instruction] {
        &self.instructions[..]
    }

    /// Get a mutable interator over all [`Instruction`]
    pub fn instructions_mut(&mut self) -> &mut [Instruction] {
        &mut self.instructions[..]
    }

    /// Append a new `instruction`
    pub fn append_instruction(&mut self, instruction: Instruction) {
        self.instructions.push(instruction);
    }

    /// Insert a new `instruction` at zero-index `pos`.
    pub fn insert_instruction(&mut self, pos: usize, instruction: Instruction) {
        self.instructions.insert(pos, instruction);
    }

    /// Remove an `instruction` at zero-index `pos`.
    pub fn remove_instruction(&mut self, pos: usize) {
        self.instructions.remove(pos);
    }

    /// Replace an `instruction` at zero-index `pos`.
    pub fn replace_instruction(&mut self, pos: usize, instruction: Instruction) -> Instruction {
        let mut instruction = instruction;
        mem::swap(&mut self.instructions[pos], &mut instruction);
        instruction
    }
}
