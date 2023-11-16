//! Abstraction of a function.

use alloc::string::String;
use alloc::vec::Vec;
use core::hash::Hash;

use crate::instructions::basic_block::BasicBlock;
use crate::instructions::basic_block::ENTRY_BASIC_BLOCK;
use crate::instructions::basic_block::EXIT_BASIC_BLOCK;
use crate::instructions::instruction::Instruction;
use crate::instructions::operand::LocalSymbol;
use crate::instructions::operand::VirtualRegister;

/// Abstraction of a function.
#[derive(Debug, Clone)]
pub struct Function {
    identifier: String,
    symbols: Vec<LocalSymbol>,
    virt_regs: Vec<VirtualRegister>,
    basic_blocks: Vec<BasicBlock>,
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

impl Function {
    /// Create a new empty function
    pub fn new(identifier: String) -> Self {
        Self {
            identifier,
            symbols: Vec::new(),
            virt_regs: Vec::new(),
            basic_blocks: alloc::vec![ENTRY_BASIC_BLOCK.clone(), EXIT_BASIC_BLOCK.clone()],
        }
    }

    /// Allocate a new `LocalSymbol` (aka. memory operand) in the scope of the current function.
    pub fn allocate_symbol(&mut self, size: u32, alignment: u32) -> LocalSymbol {
        let symbol = LocalSymbol {
            identifier: u32::try_from(self.symbols.len() + self.virt_regs.len()).unwrap(),
            size,
            alignment,
        };

        self.symbols.push(symbol);
        self.symbols.last().unwrap().clone()
    }

    /// Allocate a new `VirtualRegister` in the scope of the current function.
    pub fn allocate_virtual_register(&mut self, size: u32) -> VirtualRegister {
        let virt_reg = VirtualRegister {
            identifier: u32::try_from(self.symbols.len() + self.virt_regs.len()).unwrap(),
            size,
        };

        self.virt_regs.push(virt_reg);
        self.virt_regs.last().unwrap().clone()
    }

    /// Append a new instruction to function.
    pub fn append_instruction(&mut self, instruction: Instruction) {
        todo!();
    }
}
