//! Abstraction of a function.

use alloc::collections::BTreeMap;
use alloc::slice::Iter;
use alloc::slice::IterMut;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Display;
use core::hash::Hash;

use crate::debug::location::Location;
use crate::instructions::basic_block::BasicBlock;
use crate::instructions::basic_block::BasicBlockID;
use crate::instructions::instruction::Instruction;
use crate::instructions::instruction::InstructionIndex;
use crate::instructions::label::Label;
use crate::instructions::operand::LocalSymbol;
use crate::instructions::operand::PhysicalRegister;
use crate::instructions::operand::VirtualRegister;
use crate::instructions::position::Position;
use crate::instructions::predicate::Predicate;

use crate::instructions::instruction::LoweredInstruction;

/// Globally unique Function index.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct FunctionIndex(usize);

impl FunctionIndex {
    /// Minimal [`FunctionIndex`] possible.
    pub const MIN: Self = Self(usize::MIN);

    /// Maximal [`FunctionIndex`] possible.
    pub const MAX: Self = Self(usize::MAX);

    /// Create a new [`FunctionIndex`].
    pub const fn new(index: usize) -> Self {
        Self(index)
    }
}

impl Display for FunctionIndex {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Abstraction of a function.
#[derive(Debug, Clone)]
pub struct Function {
    identifier: String,
    index: FunctionIndex,
    global: bool,
    variadic: bool,
    external: bool,
    basic_blocks: Vec<BasicBlock>,
    symbols: Vec<LocalSymbol>,
    virt_regs: Vec<VirtualRegister>,
    parameter_virt_regs: Vec<Option<VirtualRegister>>,
    parameter_phys_regs: Vec<Option<PhysicalRegister>>,
    predicate_virt_regs: BTreeMap<VirtualRegister, Predicate>,
    labels: Vec<Label>,
    spill_slots: BTreeMap<PhysicalRegister, LocalSymbol>,

    debug_loc: Option<Location>,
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
        if let Some(debug_loc) = &self.debug_loc {
            write!(f, "{}; ", debug_loc)?;
        }
        writeln!(f, "{}:", self.identifier)?;
        for basic_block in self.regular_basic_blocks() {
            writeln!(f, "  {}:", basic_block.label())?;
            for phi in basic_block.phi() {
                writeln!(f, "  {}", phi)?;
            }
            for instruction in basic_block.instructions() {
                writeln!(f, "    {}", instruction)?;
            }
        }

        Ok(())
    }
}

impl Function {
    /// Create a new empty function
    pub fn new(identifier: String) -> Self {
        static INDEX_COUNTER: core::sync::atomic::AtomicUsize =
            core::sync::atomic::AtomicUsize::new(0);

        Self {
            identifier,
            index: FunctionIndex::new(
                INDEX_COUNTER.fetch_add(1, core::sync::atomic::Ordering::Relaxed),
            ),
            global: false,
            variadic: false,
            external: false,
            symbols: Vec::new(),
            virt_regs: Vec::new(),
            parameter_virt_regs: Vec::new(),
            parameter_phys_regs: Vec::new(),
            predicate_virt_regs: BTreeMap::new(),
            labels: Vec::new(),
            basic_blocks: alloc::vec![BasicBlock::ENTRY.clone(), BasicBlock::EXIT.clone()],
            spill_slots: BTreeMap::new(),
            debug_loc: None,
        }
    }

    /// Get function identifier.
    pub fn identifier(&self) -> &str {
        self.identifier.as_str()
    }

    /// Get [`Location`] (if available)
    pub fn get_debug_loc(&self) -> Option<&Location> {
        self.debug_loc.as_ref()
    }

    /// Set [`Location`].
    pub fn set_debug_loc(&mut self, debug_loc: Option<Location>) {
        self.debug_loc = debug_loc;
    }

    /// Get [`FunctionIndex`].
    pub fn get_idx(&self) -> FunctionIndex {
        self.index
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

    /// Allocate spill slot ([`LocalSymbol`]) for given `phys_reg`.
    ///
    /// This function will reuse prior spill slots that were allocated for the same physical
    /// register.
    ///
    /// # Example
    /// ```rust,ignore
    /// let spill_slot_a = function.allocate_spill_slot(PhysicalRegister::AX);
    /// let spill_slot_b = function.allocate_spill_slot(PhysicalRegister::RAX);
    /// assert(spill_slot_a == spill_slot_b);
    /// ```
    pub fn allocate_spill_slot(&mut self, phys_reg: PhysicalRegister) -> LocalSymbol {
        let phys_reg = phys_reg.resize(8);
        match self.spill_slots.get_mut(&phys_reg) {
            Some(spill_slots) => spill_slots.clone(),
            None => {
                // Allocate spill slot
                let spill_slot = self.allocate_symbol(8, 8);

                // Add spill slot
                self.spill_slots.insert(phys_reg, spill_slot.clone());

                spill_slot
            }
        }
    }

    /// Try to get spill slot ([`LocalSymbol`]) for given `phys_reg`.
    ///
    /// This function will reuse prior spill slots that were allocated for the same physical
    /// register.
    ///
    /// # Example
    /// ```rust,ignore
    /// let spill_slot_a = function.try_get_spill_slot(PhysicalRegister::AX);
    /// let spill_slot_b = function.try_get_spill_slot(PhysicalRegister::RAX);
    /// assert(spill_slot_a == spill_slot_b);
    /// ```
    pub fn try_get_spill_slot(&self, phys_reg: PhysicalRegister) -> Option<LocalSymbol> {
        let phys_reg = phys_reg.resize(8);
        self.spill_slots.get(&phys_reg).cloned()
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
        let label = Label::new(self.labels.len());
        self.labels.push(label.clone());
        label
    }

    /// Create a new empty basic block and append it to the function.
    pub fn create_basic_block(&mut self, label: Label) {
        let basic_block = BasicBlock::new(
            self.get_idx(),
            BasicBlockID::new(self.basic_blocks.len() - 2),
            label,
        );
        self.basic_blocks
            .insert(self.basic_blocks.len() - 1, basic_block);
    }

    /// Append a new instruction to last (non-exit) basic_block of function.
    ///
    /// # Caution
    ///
    /// This function will **not** update the position numbering. An explicit call of
    /// `update_position_numbers` is necessary.
    pub fn append_instruction(&mut self, instruction: Instruction) {
        if let Some(_) = self.curr_basic_block().terminator() {
            // Create a new basic block
            let label = self.allocate_label();
            self.create_basic_block(label);
        }
        self.curr_basic_block_mut().append_instruction(instruction);
    }

    /// Get [`Instruction`] by index.
    // pub fn instruction(&self, idx: usize) -> &Instruction {
    //     for basic_block in self.basic_blocks() {
    //         for instruction in basic_block.instructions() {
    //             if instruction.get_idx() == idx {
    //                 return instruction;
    //             }
    //         }
    //     }
    //
    //     panic!("Out of bounds instruction");
    // }

    /// Insert instruction into function by its position number (`idx`).
    // pub fn insert_instruction_before(&mut self, idx: usize, instruction: Instruction) {
    //     for bb in self.basic_blocks_mut() {
    //         for instr in bb.instructions() {
    //             if instr.get_idx() == idx {
    //                 bb.insert_instruction(idx, instruction);
    //                 return;
    //             }
    //         }
    //     }
    //     panic!();
    // }

    /// Insert instruction into function by its position number (`idx`).
    // pub fn insert_instruction_after(&mut self, idx: usize, instruction: Instruction) {
    //     for bb in self.basic_blocks_mut() {
    //         for instr in bb.instructions() {
    //             if instr.get_idx() == idx {
    //                 bb.insert_instruction(idx + 1, instruction);
    //                 return;
    //             }
    //         }
    //     }
    //     panic!();
    // }

    /// Get an iterator over all virtual registers associated with the function.
    pub fn virtual_registers(&self) -> Iter<'_, VirtualRegister> {
        self.virt_regs.iter()
    }

    /// Get an (mutable) iterator over all virtual registers associated with the function.
    pub fn virtual_registers_mut(&mut self) -> IterMut<'_, VirtualRegister> {
        self.virt_regs.iter_mut()
    }

    /// Get an iterator over all basic_blocks in programm order (including [`BasicBlock::ENTRY`] and
    /// [`BasicBlock::EXIT`]).
    pub fn basic_blocks(&self) -> Iter<'_, BasicBlock> {
        self.basic_blocks.iter()
    }

    /// Remove all basic blocks with a matching [`BasicBlockID`].
    pub fn remove_basic_block(&mut self, id: BasicBlockID) {
        self.basic_blocks
            .retain(|basic_block| basic_block.get_id() != id);
    }

    /// Set (zero-based) `pos`ition of `virt_reg`.
    pub fn mark_as_virt_parameter_register(&mut self, virt_reg: VirtualRegister, pos: usize) {
        if pos > self.parameter_virt_regs.len() {
            self.parameter_virt_regs.resize(pos, None);
        }
        self.parameter_virt_regs.insert(pos, Some(virt_reg));
    }

    /// Set (zero-based) `pos`ition of `phys_reg` corresponding to the associated `virt_reg` (even
    /// if the actual value is passed via the stack and later loaded into a register).
    pub fn mark_as_phys_parameter_register(&mut self, phys_reg: PhysicalRegister, pos: usize) {
        if pos > self.parameter_phys_regs.len() {
            self.parameter_phys_regs.resize(pos, None);
        }
        self.parameter_phys_regs.insert(pos, Some(phys_reg));
    }

    /// Get position `virt_reg` if it is a parameter.
    pub fn get_pos_of_virt_parameter(&self, virt_reg: VirtualRegister) -> Option<usize> {
        self.parameter_virt_regs
            .iter()
            .enumerate()
            .find(|(_, drag)| (**drag).as_ref() == Some(&virt_reg))
            .map(|(i, _)| i)
    }

    /// Iterate over every virtual register used to store a parameter (even if the actual value is
    /// passed via the stack and later loaded into a register).
    pub fn virt_parameter_iter(&self) -> Iter<'_, Option<VirtualRegister>> {
        self.parameter_virt_regs.iter()
    }

    /// Iterate over every physical register used to store a parameter.
    pub fn phys_parameter_iter(&self) -> Iter<'_, Option<PhysicalRegister>> {
        self.parameter_phys_regs.iter()
    }

    /// Mark `virt_reg` als flags register for `predicate`.
    pub fn mark_as_flag(&mut self, virt_reg: VirtualRegister, predicate: Predicate) {
        if let Some(_) = self.predicate_virt_regs.insert(virt_reg, predicate) {
            panic!("Same virtual register must not be associated with two different predicates");
        }
    }

    /// Get [`Predicate`] for `virt_reg` (if it is a flags register).
    pub fn get_flag(&mut self, virt_reg: &VirtualRegister) -> Option<Predicate> {
        self.predicate_virt_regs.get(&virt_reg).cloned()
    }

    /// Get an (mutable) iterator over all basic_blocks in programm order (including
    /// [`BasicBlock::ENTRY`] and [`BasicBlock::EXIT`]).
    pub fn basic_blocks_mut(&mut self) -> IterMut<'_, BasicBlock> {
        self.basic_blocks.iter_mut()
    }

    /// Get an iterator over regular basic_blocks in programm order (without [`BasicBlock::ENTRY`] and
    /// [`BasicBlock::EXIT`]).
    pub fn regular_basic_blocks(&self) -> Iter<'_, BasicBlock> {
        let range = 1..self.basic_blocks.len() - 1;
        self.basic_blocks[range].iter()
    }

    /// Get an (mutable) iterator over regular basic_blocks in programm order (without
    /// [`BasicBlock::ENTRY`] and [`BasicBlock::EXIT`]).
    pub fn regular_basic_blocks_mut(&mut self) -> IterMut<'_, BasicBlock> {
        let range = 1..self.basic_blocks.len() - 1;
        self.basic_blocks[range].iter_mut()
    }

    /// Get an iterator over each [`LocalSymbol`] (aka. memory operands).
    pub fn local_symbols(&self) -> Iter<'_, LocalSymbol> {
        self.symbols.iter()
    }

    /// Find [`BasicBlock`] by its [`BasicBlockID`].
    ///
    /// # Panics
    /// This function will `panic`, if no such basic block exits.
    pub fn basic_block_by_id(&self, id: BasicBlockID) -> &BasicBlock {
        self.basic_blocks
            .iter()
            .find(|bb| bb.get_id() == id)
            .unwrap()
    }

    /// Find [`BasicBlock`] by its [`BasicBlockID`].
    ///
    /// # Panics
    /// This function will `panic`, if no such basic block exits.
    pub fn basic_block_by_id_mut(&mut self, id: BasicBlockID) -> &mut BasicBlock {
        self.basic_blocks
            .iter_mut()
            .find(|bb| bb.get_id() == id)
            .unwrap()
    }

    /// Find [`BasicBlock`] by its [`Position`].
    ///
    /// # Panics
    /// This function will `panic`, if no such basic block exits.
    pub fn basic_block_by_position(&self, position: Position) -> &BasicBlock {
        self.basic_blocks
            .iter()
            .find(|bb| bb.get_id() <= position.basic_block())
            .unwrap()
    }

    /// Find [`BasicBlock`] by its [`Position`].
    ///
    /// # Panics
    /// This function will `panic`, if no such basic block exits.
    pub fn basic_block_by_position_mut(&mut self, position: Position) -> &mut BasicBlock {
        self.basic_blocks
            .iter_mut()
            .find(|bb| bb.get_id() <= position.basic_block())
            .unwrap()
    }

    /// Find [`BasicBlock`] by its [`Label`].
    ///
    /// # Panics
    /// This function will `panic`, if no such basic block exits.
    pub fn basic_block_by_label(&self, label: &Label) -> &BasicBlock {
        self.basic_blocks
            .iter()
            .find(|bb| bb.label() == label)
            .unwrap()
    }

    /// Find [`BasicBlock`] by its [`Label`].
    ///
    /// # Panics
    /// This function will `panic`, if no such basic block exits.
    pub fn basic_block_by_label_mut(&mut self, label: &Label) -> &mut BasicBlock {
        self.basic_blocks
            .iter_mut()
            .find(|bb| bb.label() == label)
            .unwrap()
    }

    /// Get a shared reference to the latest basic block of the function.
    ///
    /// # Panics
    /// This function will `panic`, if no such basic block exits.
    pub fn curr_basic_block(&self) -> &BasicBlock {
        assert!(self.basic_blocks.len() > 2);
        let idx = self.basic_blocks.len() - 2;
        &self.basic_blocks[idx]
    }

    /// Get a mutable reference to the latest basic block of the function.
    ///
    /// # Panics
    /// This function will `panic`, if no such basic block exits.
    pub fn curr_basic_block_mut(&mut self) -> &mut BasicBlock {
        assert!(self.basic_blocks.len() > 2);
        let idx = self.basic_blocks.len() - 2;
        &mut self.basic_blocks[idx]
    }

    /// Explicitly update position numbering after insertion/deletion.
    pub fn update_position_numbers(&mut self) {
        for basic_block in self.basic_blocks_mut() {
            let mut position = 0;
            for phi in basic_block.phi_mut() {
                phi.set_idx(InstructionIndex::new(position));
            }

            basic_block
                .label_mut()
                .set_idx(InstructionIndex::new(position));
            position += 1;

            for instruction in basic_block.instructions_mut() {
                instruction.set_idx(InstructionIndex::new(position));
                position += 1;
            }
        }
    }

    /// Make function globally visible.
    pub fn mark_as_global(&mut self, global: bool) {
        self.global = global;
    }

    /// Check if function is globally visible
    pub fn is_global(&self) -> bool {
        self.global
    }

    /// Make function as variadic.
    pub fn mark_as_variadic(&mut self, variadic: bool) {
        self.variadic = variadic;
    }

    /// Check if function is variadic.
    pub fn is_variadic(&self) -> bool {
        self.variadic
    }

    /// Make function as external.
    pub fn mark_as_external(&mut self, variadic: bool) {
        self.external = variadic;
    }

    /// Check if function is external defined.
    pub fn is_external(&self) -> bool {
        self.external
    }
}

/// Identifier of a function.
pub type FunctionIdentifer = String;
