//! Abstraction of a function.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::fmt::Display;
use core::hash::Hash;
use core::slice::Iter;
use core::slice::IterMut;

use crate::instructions::basic_block::BasicBlock;
use crate::instructions::basic_block::BasicBlockID;
use crate::instructions::basic_block::ENTRY_BASIC_BLOCK;
use crate::instructions::basic_block::EXIT_BASIC_BLOCK;
use crate::instructions::instruction::Instruction;
use crate::instructions::instruction::LoweredInstruction;
use crate::instructions::label::Label;
use crate::instructions::operand::LocalSymbol;
use crate::instructions::operand::VirtualRegister;

/// Abstraction of a function.
#[derive(Debug, Clone)]
pub struct Function {
    /// Identifier of function (e.g. `main`)
    pub identifier: String,
    /// List of basic blocks
    pub basic_blocks: Vec<BasicBlock>,
    symbols: Vec<LocalSymbol>,
    virt_regs: Vec<VirtualRegister>,
    labels: Vec<Label>,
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

impl Display for Function {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        writeln!(f, "{}:", self.identifier)?;
        for basic_block in &self.basic_blocks {
            for instruction in &basic_block.instructions {
                if let Instruction::Label(_) = instruction {
                    writeln!(f, "  {}:", instruction)?;
                } else {
                    writeln!(f, "    {}", instruction)?;
                }
            }
        }

        Ok(())
    }
}

impl Function {
    /// Create a new empty function
    pub fn new(identifier: String) -> Self {
        Self {
            identifier,
            symbols: Vec::new(),
            virt_regs: Vec::new(),
            labels: Vec::new(),
            basic_blocks: alloc::vec![ENTRY_BASIC_BLOCK.clone(), EXIT_BASIC_BLOCK.clone()],
        }
    }

    /// Allocate a new `LocalSymbol` (aka. memory operand) in the scope of the current function.
    pub fn allocate_symbol(&mut self, size: u32, alignment: u32) -> LocalSymbol {
        let symbol = LocalSymbol {
            identifier: u32::try_from(self.symbols.len()).unwrap(),
            size,
            alignment,
        };

        self.symbols.push(symbol);
        self.symbols.last().unwrap().clone()
    }

    /// Allocate a new `VirtualRegister` in the scope of the current function.
    pub fn allocate_virtual_register(&mut self, size: u32) -> VirtualRegister {
        let virt_reg = VirtualRegister {
            identifier: u32::try_from(self.virt_regs.len()).unwrap(),
            size,
        };

        self.virt_regs.push(virt_reg);
        self.virt_regs.last().unwrap().clone()
    }

    /// Allocate a new `Label` in the scope of the current function.
    pub fn allocate_label(&mut self) -> Label {
        let label = Label {
            idx: 0,
            id: self.labels.len(),
        };
        self.labels.push(label.clone());
        label
    }

    /// Append a new instruction to function.
    pub fn append_instruction(&mut self, instruction: Instruction) {
        let mut instruction = instruction;

        // Special case: No blocks exists
        if self.basic_blocks.len() == 2 {
            instruction.set_idx(0);

            let basic_block = BasicBlock {
                id: BasicBlockID::from(1usize),
                instructions: vec![instruction],
            };

            self.basic_blocks.insert(1, basic_block);
            return;
        }

        // Special case: instruction is a label
        if let Instruction::Label(_) = instruction {
            instruction.set_idx(
                self.curr_basic_block()
                    .instructions
                    .last()
                    .unwrap()
                    .get_idx()
                    + 1,
            );

            let basic_block = BasicBlock {
                id: BasicBlockID::from(self.basic_blocks.len() - 1),
                instructions: vec![instruction],
            };

            self.basic_blocks
                .insert(self.basic_blocks.len() - 1, basic_block);
            return;
        }

        // Get current basic block
        let curr_basic_block = self.curr_basic_block_mut();

        // Update idx
        instruction.set_idx(curr_basic_block.instructions.last().unwrap().get_idx() + 1);

        // Check if current basic block is already terminated
        let terminated = curr_basic_block
            .instructions
            .last()
            .map_or(false, |instruction| instruction.is_terminator());

        // If basic block is already terminated, start a new one
        if terminated {
            let mut basic_block = BasicBlock {
                id: BasicBlockID::from(self.basic_blocks.len() - 1),
                instructions: Vec::new(),
            };

            let label = self.allocate_label();
            basic_block.instructions.push(Instruction::Label(label));
            basic_block.instructions.push(instruction);

            self.basic_blocks
                .insert(self.basic_blocks.len() - 1, basic_block);
            return;
        }

        // Otherwise append instruction to current one
        curr_basic_block.instructions.push(instruction);
    }

    /// Get an iterator over all virtual registers associated with the function.
    pub fn virtual_registers(&self) -> Iter<'_, VirtualRegister> {
        self.virt_regs.iter()
    }

    /// Get an (mutable) iterator over all virtual registers associated with the function.
    pub fn virtual_registers_mut(&mut self) -> IterMut<'_, VirtualRegister> {
        self.virt_regs.iter_mut()
    }

    /// Get an iterator over all basic_blocks in programm order (including [`ENTRY_BASIC_BLOCK`] and
    /// [`EXIT_BASIC_BLOCK`]).
    pub fn basic_blocks(&self) -> Iter<'_, BasicBlock> {
        self.basic_blocks.iter()
    }

    /// Get an (mutable) iterator over all basic_blocks in programm order (including
    /// [`ENTRY_BASIC_BLOCK`] and [`EXIT_BASIC_BLOCK`]).
    pub fn basic_blocks_mut(&mut self) -> IterMut<'_, BasicBlock> {
        self.basic_blocks.iter_mut()
    }

    /// Get an iterator over regular basic_blocks in programm order (without [`ENTRY_BASIC_BLOCK`] and
    /// [`EXIT_BASIC_BLOCK`]).
    pub fn regular_basic_blocks(&self) -> Iter<'_, BasicBlock> {
        let range = 1..self.basic_blocks.len() - 1;
        self.basic_blocks[range].iter()
    }

    /// Get an (mutable) iterator over regular basic_blocks in programm order (without
    /// [`ENTRY_BASIC_BLOCK`] and [`EXIT_BASIC_BLOCK`]).
    pub fn regular_basic_blocks_mut(&mut self) -> IterMut<'_, BasicBlock> {
        let range = 1..self.basic_blocks.len() - 1;
        self.basic_blocks[range].iter_mut()
    }

    /// Find [`BasicBlock`] by its [`BasicBlockID`].
    ///
    /// # Panics
    /// This function will `panic`, if no such basic block exits.
    pub fn basic_block_by_id(&self, id: BasicBlockID) -> &BasicBlock {
        self.basic_blocks.iter().find(|bb| bb.id == id).unwrap()
    }

    /// Find [`BasicBlock`] by its [`BasicBlockID`].
    ///
    /// # Panics
    /// This function will `panic`, if no such basic block exits.
    pub fn basic_block_by_id_mut(&mut self, id: BasicBlockID) -> &mut BasicBlock {
        self.basic_blocks.iter_mut().find(|bb| bb.id == id).unwrap()
    }

    fn curr_basic_block(&self) -> &BasicBlock {
        assert!(self.basic_blocks.len() > 2);
        let idx = self.basic_blocks.len() - 2;
        &self.basic_blocks[idx]
    }

    fn curr_basic_block_mut(&mut self) -> &mut BasicBlock {
        assert!(self.basic_blocks.len() > 2);
        let idx = self.basic_blocks.len() - 2;
        &mut self.basic_blocks[idx]
    }
}

/// Identifier of a function.
pub type FunctionIdentifer = String;
