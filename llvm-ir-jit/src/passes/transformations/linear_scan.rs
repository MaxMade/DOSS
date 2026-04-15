//! Perform register allocation and SSA deconstruct using Linear Scan Algorithm.
//!
//! For more information, see:
//! - Wimmer et al. "Optimized Interval Splitting in a Linear Scan Register Allocator"
//! - Wimmer et al. "Linear Scan Register Allocation on SSA Form"
//! - Traub et al. "Quality and Speed in Linear-scan Register Allocation"
//! - [stackoverflow - How to eliminate phi instructions in transformed SSA?](https://stackoverflow.com/questions/75703913/how-to-eliminate-phi-instructions-in-transformed-ssa)

use alloc::collections::btree_map::BTreeMap;
use alloc::collections::btree_set::BTreeSet;
use alloc::collections::vec_deque::VecDeque;
use alloc::vec::Vec;

use crate::arch::arch;
use crate::arch::arch::LIR_REGISTER_ALLOCATION_PRECEDENCE;
use crate::compiler::compiler::Compiler;
use crate::compiler::compiler::CompilerState;
use crate::compiler::symbol::SymbolID;

use crate::lowered::add::Add;
use crate::lowered::basic_block::BasicBlockID;
use crate::lowered::function::Function;
use crate::lowered::instruction::Instruction;
use crate::lowered::instruction::LoweredInstruction as _;
use crate::lowered::mov::Mov;
use crate::lowered::operand::Immediate;
use crate::lowered::operand::Operand;
use crate::lowered::operand::PhysicalRegister;
use crate::lowered::operand::PhysicalRegisterIndirect;
use crate::lowered::operand::VirtualRegister;
use crate::lowered::operand::VirtualRegisterIndirect;
use crate::lowered::position::Position;
use crate::lowered::push::Push;
use crate::lowered::sub::Sub;
use crate::passes::analysis::cfg::CFG;
use crate::passes::pass::Pass;
use crate::passes::pass::PassError;
use crate::passes::pass::PassIdentifier;
use crate::passes::patching::Insertion;
use crate::passes::patching::Patching;
use crate::passes::patching::Update;
use crate::passes::spill_slots::SpillSlots;
use crate::utils::ranges::Ranges;

pub struct State {
    available_registers: BTreeSet<PhysicalRegister>,
    used_registers: BTreeMap<VirtualRegister, PhysicalRegister>,

    total_used_register: BTreeSet<PhysicalRegister>,

    local_lifetimes: BTreeMap<VirtualRegister, Ranges<usize>>,

    spill_index: usize,
    spill_slots: SpillSlots,
    patching: Patching,
}

/// Register Assignment
pub type RegisterAssignment = State;

impl State {
    pub fn new(function: &Function) -> Self {
        Self {
            available_registers: arch::LIR_REGISTER_ALLOCATION_PRECEDENCE
                .iter()
                .cloned()
                .collect(),
            used_registers: BTreeMap::new(),
            total_used_register: BTreeSet::new(),
            spill_index: 0,
            spill_slots: SpillSlots::new(function),
            patching: Patching::new(),
            local_lifetimes: BTreeMap::new(),
        }
    }

    fn reset_allocation_assignment(&mut self) {
        self.available_registers
            .extend(LIR_REGISTER_ALLOCATION_PRECEDENCE.iter().cloned());

        self.used_registers.clear();
    }

    fn assign_register(
        &mut self,
        virt_reg: VirtualRegister,
        phys_reg: PhysicalRegister,
    ) -> Option<PhysicalRegister> {
        self.used_registers.insert(virt_reg, phys_reg)
    }

    fn unassign_register(&mut self, virt_reg: &VirtualRegister) {
        let success = self.used_registers.remove(virt_reg);
        assert!(success.is_some());
    }

    fn allocate_avail_register(&mut self) -> Option<PhysicalRegister> {
        for phys_reg in arch::LIR_REGISTER_ALLOCATION_PRECEDENCE {
            if self.available_registers.remove(&phys_reg) {
                self.total_used_register.insert(phys_reg);
                return Some(phys_reg);
            }
        }

        return None;
    }

    fn allocate_register(&mut self, phys_reg: PhysicalRegister) -> Option<PhysicalRegister> {
        assert!(arch::LIR_REGISTER_ALLOCATION_PRECEDENCE.contains(&phys_reg));

        if self.available_registers.remove(&phys_reg) {
            self.total_used_register.insert(phys_reg);
            return Some(phys_reg);
        }

        return None;
    }

    fn free_used_register(&mut self, phys_reg: PhysicalRegister) {
        let unique = self.available_registers.insert(phys_reg);
        assert!(unique);
    }

    /// Get currently assigned [`PhysicalRegister`] for [`VirtualRegister`].
    pub fn current(&self, virt_reg: &VirtualRegister) -> Option<PhysicalRegister> {
        match self.used_registers.get(virt_reg) {
            Some(phys_reg) => Some(*phys_reg),
            None => None,
        }
    }

    fn select_spill_phys_reg(&mut self) -> PhysicalRegister {
        let phys_reg = arch::LIR_REGS[self.spill_index];
        self.spill_index = (self.spill_index + 1) % arch::LIR_REGS.len();
        phys_reg
    }

    fn spill_virt_reg_by_phys_reg(
        &mut self,
        position: Position,
        phys_reg: PhysicalRegister,
    ) -> PhysicalRegister {
        let (virt_reg, _) = self
            .used_registers
            .iter()
            .find(|(_, curr)| **curr == phys_reg)
            .unwrap()
            .clone();
        let virt_reg = virt_reg.clone();

        // Un-assign physical register
        self.unassign_register(&virt_reg);

        let spill_slot = self.spill_slots.get_or_create_for_virt_reg(&virt_reg);

        let update = Update::Insertion(Insertion::new(
            position.clone(),
            Instruction::Mov(Mov::new(
                Operand::PhysicalRegister(phys_reg.resize(virt_reg.size())),
                Operand::LocalVariable(spill_slot),
            )),
        ));
        self.patching.add_update(update);

        phys_reg
    }

    fn free_unused_registers(&mut self, idx: usize) {
        for (virt_reg, ranges) in self.local_lifetimes.iter() {
            if !ranges.covers(&idx) {
                if let Some(phys_reg) = self.used_registers.get(virt_reg) {
                    self.available_registers.insert(*phys_reg);
                    self.used_registers.remove(virt_reg);
                }
            }
        }
    }
}

pub struct Lifetimes {
    live_in_regs: BTreeMap<BasicBlockID, BTreeMap<VirtualRegister, Option<PhysicalRegister>>>,
    live_out_regs: BTreeMap<BasicBlockID, BTreeMap<VirtualRegister, Option<PhysicalRegister>>>,
}

impl Lifetimes {
    pub fn new(function: &Function) -> Self {
        let mut lifetime = Self {
            live_in_regs: BTreeMap::new(),
            live_out_regs: BTreeMap::new(),
        };

        for basic_block in function.basic_blocks() {
            let basic_block_id = basic_block.get_id();

            lifetime
                .live_in_regs
                .insert(basic_block_id, BTreeMap::new());
            lifetime
                .live_out_regs
                .insert(basic_block_id, BTreeMap::new());
        }

        lifetime
    }

    /// Get an [`Iterator`] over all live-in [`VirtualRegisters`].
    pub fn live_in_virt_regs(
        &self,
        basic_block_id: BasicBlockID,
    ) -> alloc::collections::btree_map::Keys<'_, VirtualRegister, Option<PhysicalRegister>> {
        self.live_in_regs.get(&basic_block_id).unwrap().keys()
    }

    /// Get an [`Iterator`] over all live-in [`VirtualRegisters`].
    pub fn live_out_virt_regs(
        &self,
        basic_block_id: BasicBlockID,
    ) -> alloc::collections::btree_map::Keys<'_, VirtualRegister, Option<PhysicalRegister>> {
        self.live_out_regs.get(&basic_block_id).unwrap().keys()
    }

    /// Add a live-in [`VirtualRegisters`].
    ///
    /// Return `true` if set did not previously contain [`VirtualRegister`]; otherwise, `false` is returned.
    pub fn add_live_in_virt_reg(
        &mut self,
        basic_block_id: BasicBlockID,
        virt_reg: VirtualRegister,
    ) -> bool {
        if self
            .live_in_regs
            .get_mut(&basic_block_id)
            .unwrap()
            .contains_key(&virt_reg)
        {
            false
        } else {
            self.live_in_regs
                .get_mut(&basic_block_id)
                .unwrap()
                .insert(virt_reg, None);
            true
        }
    }

    /// Add a live-out [`VirtualRegisters`].
    ///
    /// Return `true` if set did not previously contain [`VirtualRegister`]; otherwise, `false` is returned.
    pub fn add_live_out_virt_reg(
        &mut self,
        basic_block_id: BasicBlockID,
        virt_reg: VirtualRegister,
    ) -> bool {
        if self
            .live_out_regs
            .get(&basic_block_id)
            .unwrap()
            .contains_key(&virt_reg)
        {
            false
        } else {
            self.live_out_regs
                .get_mut(&basic_block_id)
                .unwrap()
                .insert(virt_reg, None);
            true
        }
    }

    /// Set [`PhysicalRegister`] for [`VirtualRegister`] in live-in set.
    pub fn set_live_in_virt_reg(
        &mut self,
        basic_block_id: BasicBlockID,
        virt_reg: &VirtualRegister,
        phys_reg: PhysicalRegister,
    ) {
        *self
            .live_in_regs
            .get_mut(&basic_block_id)
            .unwrap()
            .get_mut(virt_reg)
            .unwrap() = Some(phys_reg);
    }

    /// Set [`PhysicalRegister`] for [`VirtualRegister`] in live-out set.
    pub fn set_live_out_virt_reg(
        &mut self,
        basic_block_id: BasicBlockID,
        virt_reg: &VirtualRegister,
        phys_reg: PhysicalRegister,
    ) {
        *self
            .live_out_regs
            .get_mut(&basic_block_id)
            .unwrap()
            .get_mut(virt_reg)
            .unwrap() = Some(phys_reg);
    }

    /// Execute callback `f` for each `(&`[`VirtualRegister`]`,&`[`PhysicalRegister`]`)` pair.
    pub fn for_each_live_in_pair<F: FnMut(&VirtualRegister, &Option<PhysicalRegister>)>(
        &self,
        basic_block_id: BasicBlockID,
        f: F,
    ) {
        let mut f = f;

        for (virt_reg, phys_reg) in self.live_in_regs.get(&basic_block_id).unwrap().iter() {
            f(virt_reg, phys_reg);
        }
    }

    /// Execute callback `f` for each `(&`[`VirtualRegister`]`,&`[`PhysicalRegister`]`)` pair.
    pub fn for_each_live_out_pair<F: FnMut(&VirtualRegister, &Option<PhysicalRegister>)>(
        &self,
        basic_block_id: BasicBlockID,
        f: F,
    ) {
        let mut f = f;

        for (virt_reg, phys_reg) in self.live_out_regs.get(&basic_block_id).unwrap().iter() {
            f(virt_reg, phys_reg);
        }
    }

    /// Execute callback `f` for each `(&`[`VirtualRegister`]`,&mut `[`PhysicalRegister`]`)` pair.
    pub fn for_each_live_in_pair_mut<F: FnMut(&VirtualRegister, &mut Option<PhysicalRegister>)>(
        &mut self,
        basic_block_id: BasicBlockID,
        f: F,
    ) {
        let mut f = f;

        for (virt_reg, phys_reg) in self
            .live_in_regs
            .get_mut(&basic_block_id)
            .unwrap()
            .iter_mut()
        {
            f(virt_reg, phys_reg);
        }
    }

    /// Execute callback `f` for each `(&`[`VirtualRegister`]`,&mut `[`PhysicalRegister`]`)` pair.
    pub fn for_each_live_out_pair_mut<F: FnMut(&VirtualRegister, &mut Option<PhysicalRegister>)>(
        &mut self,
        basic_block_id: BasicBlockID,
        f: F,
    ) {
        let mut f = f;

        for (virt_reg, phys_reg) in self
            .live_out_regs
            .get_mut(&basic_block_id)
            .unwrap()
            .iter_mut()
        {
            f(virt_reg, phys_reg);
        }
    }
}

/// Perform register allocation and SSA deconstruct using Linear Scan Algorithm.
#[derive(Debug)]
pub struct LinearScanPass {}

impl LinearScanPass {
    /// Create a new instance of the linear scan pass.
    pub fn new() -> Self {
        Self {}
    }

    fn lifetime(lifetimes: &mut Lifetimes, function: &mut Function, cfg: &CFG) {
        let mut label_to_id = BTreeMap::new();
        let mut id_to_label = BTreeMap::new();
        for basic_block in function.basic_blocks() {
            label_to_id.insert(*basic_block.label(), basic_block.get_id());
            id_to_label.insert(basic_block.get_id(), *basic_block.label());
        }

        let mut working_queue: VecDeque<BasicBlockID> = function
            .basic_blocks()
            .rev()
            .map(|basic_block| basic_block.get_id())
            .collect();
        while let Some(basic_block_id) = working_queue.pop_front() {
            let mut changed = false;

            let basic_block_label = *id_to_label.get(&basic_block_id).unwrap();

            let mut live = BTreeSet::new();

            // Process predecessors
            for successor_basic_id in cfg.get_successors(basic_block_id) {
                let successor = function.basic_block_by_id(*successor_basic_id);
                let successor_id = successor.get_id();

                // Add live-in set of successors
                for virt_reg in lifetimes.live_in_virt_regs(successor_id) {
                    live.insert(virt_reg.clone());
                }

                // Add used registers of PHI functions
                for phi in successor.phi() {
                    for (label, operand) in phi.get_srcs() {
                        if *label != basic_block_label {
                            continue;
                        }

                        match operand {
                            Operand::VirtualRegister(virtual_register) => {
                                live.insert(virtual_register.clone());
                            }
                            Operand::VirtualRegisterPair(
                                virtual_register_a,
                                virtual_register_b,
                            ) => {
                                live.insert(virtual_register_a.clone());
                                live.insert(virtual_register_b.clone());
                            }
                            Operand::VirtualRegisterIndirect(virtual_register_indirect) => {
                                live.insert(virtual_register_indirect.virt_reg.clone());
                            }
                            _ => { /* Nothing to do here! */ }
                        };
                    }
                }
            }

            // Update live-out of basic block
            let basic_block = function.basic_block_by_id_mut(basic_block_id);
            let basic_block_id = basic_block.get_id();
            for virt_reg in live.iter() {
                lifetimes.add_live_out_virt_reg(basic_block_id, virt_reg.clone());
            }

            // Add defined/used virtual registers
            for instruction in basic_block.instructions().rev() {
                // Remove defined registers
                instruction.for_each_output_operand(|operand| {
                    match operand {
                        Operand::VirtualRegister(virtual_register) => {
                            live.remove(virtual_register);
                        }
                        Operand::VirtualRegisterPair(virtual_register_a, virtual_register_b) => {
                            live.remove(virtual_register_a);
                            live.remove(virtual_register_b);
                        }
                        Operand::VirtualRegisterIndirect(_) => {
                            // Ignore me!!!!
                        }
                        _ => { /* Nothing to do here! */ }
                    };
                });

                // (Re-)add used registers
                instruction.for_each_input_operand(|operand| {
                    match operand {
                        Operand::VirtualRegister(virtual_register) => {
                            live.insert(virtual_register.clone());
                        }
                        Operand::VirtualRegisterPair(virtual_register_a, virtual_register_b) => {
                            live.insert(virtual_register_a.clone());
                            live.insert(virtual_register_b.clone());
                        }
                        Operand::VirtualRegisterIndirect(virtual_register_indirect) => {
                            live.insert(virtual_register_indirect.virt_reg.clone());
                        }
                        _ => { /* Nothing to do here! */ }
                    };
                });
                instruction.for_each_output_operand(|operand| {
                    if let Operand::VirtualRegisterIndirect(VirtualRegisterIndirect {
                        virt_reg,
                        ..
                    }) = operand
                    {
                        live.insert(virt_reg.clone());
                    };
                });
            }

            // Remove defined registers of PHI functions
            for phi in basic_block.phi() {
                phi.for_each_output_operand(|operand| {
                    match operand {
                        Operand::VirtualRegister(virtual_register) => {
                            live.remove(virtual_register);
                        }
                        Operand::VirtualRegisterPair(virtual_register_a, virtual_register_b) => {
                            live.remove(virtual_register_a);
                            live.remove(virtual_register_b);
                        }
                        Operand::VirtualRegisterIndirect(_) => {
                            // Ignore me!!!
                        }
                        _ => { /* Nothing to do here! */ }
                    };
                });
            }

            for virt_reg in live.iter() {
                changed |= lifetimes.add_live_in_virt_reg(basic_block_id, virt_reg.clone());
            }

            if changed {
                for predecessor in cfg.get_predecessors(basic_block_id) {
                    if !working_queue.contains(predecessor) {
                        working_queue.push_back(*predecessor);
                    }
                }
            }
        }
    }

    fn linear_scan(
        state: &mut State,
        lifetimes: &mut Lifetimes,
        function: &mut Function,
        cfg: &CFG,
    ) {
        let symbol_id = function.get_symbol().id();

        // Process parameters and add them to initial live-in set
        if let Some(basic_block) = function.basic_blocks().next() {
            let basic_block_id = basic_block.get_id();
            lifetimes.for_each_live_in_pair_mut(basic_block_id, |virt_reg, phys_reg| {
                if let Some(idx) = function.get_pos_of_virt_parameter(virt_reg) {
                    let allocated = match arch::LIR_PARAM_REGS.get(idx) {
                        Some(allocated) => {
                            let allocated = state.allocate_register(*allocated).unwrap();
                            *phys_reg = Some(allocated);
                            allocated
                        }
                        None => {
                            let allocated = state.allocate_avail_register().unwrap();
                            *phys_reg = Some(allocated);
                            allocated
                        }
                    };
                    function.add_phys_parameter_register(virt_reg.clone(), allocated);

                } else {
                    panic!("No non-parameter virtual register ({}) should be part of live-in set of first basic block", virt_reg);
                }

            });
        }

        for basic_block in function.basic_blocks_mut() {
            let basic_block_id = basic_block.get_id();

            // Calculate basic-block--local lifetimes
            state.local_lifetimes.clear();
            let mut live = BTreeSet::new();
            for live_out in lifetimes.live_out_regs.get(&basic_block_id).unwrap().keys() {
                live.insert(live_out.clone());
            }

            for (idx, instruction) in basic_block.instructions().enumerate().rev() {
                let mut update_local_lifetimes = |live| match state.local_lifetimes.get_mut(&live) {
                    Some(ranges) => {
                        ranges.add(idx);
                    }
                    None => {
                        let mut ranges = Ranges::new();
                        ranges.add(idx);
                        state.local_lifetimes.insert(live, ranges);
                    }
                };

                for live in &live {
                    update_local_lifetimes(live.clone());
                }

                // Remove defined registers
                instruction.for_each_output_operand(|operand| {
                    match operand {
                        Operand::VirtualRegister(virtual_register) => {
                            live.remove(virtual_register);
                            update_local_lifetimes(virtual_register.clone());
                        }
                        Operand::VirtualRegisterPair(virtual_register_a, virtual_register_b) => {
                            live.remove(virtual_register_a);
                            update_local_lifetimes(virtual_register_a.clone());

                            live.remove(virtual_register_b);
                            update_local_lifetimes(virtual_register_b.clone());
                        }
                        Operand::VirtualRegisterIndirect(_) => {
                            // Ignore me!!!
                        }
                        _ => { /* Nothing to do here! */ }
                    };
                });

                // (Re-)add used registers
                instruction.for_each_input_operand(|operand| {
                    match operand {
                        Operand::VirtualRegister(virtual_register) => {
                            live.insert(virtual_register.clone());
                            update_local_lifetimes(virtual_register.clone());
                        }
                        Operand::VirtualRegisterPair(virtual_register_a, virtual_register_b) => {
                            live.insert(virtual_register_a.clone());
                            update_local_lifetimes(virtual_register_a.clone());
                            live.insert(virtual_register_b.clone());
                            update_local_lifetimes(virtual_register_b.clone());
                        }
                        Operand::VirtualRegisterIndirect(virtual_register_indirect) => {
                            live.insert(virtual_register_indirect.virt_reg.clone());
                            update_local_lifetimes(virtual_register_indirect.virt_reg.clone());
                        }
                        _ => { /* Nothing to do here! */ }
                    };
                });
                instruction.for_each_output_operand(|operand| {
                    if let Operand::VirtualRegisterIndirect(VirtualRegisterIndirect {
                        virt_reg,
                        ..
                    }) = operand
                    {
                        live.insert(virt_reg.clone());
                    };
                });
            }

            // Process live-in set
            let mut mapping: BTreeMap<VirtualRegister, Result<PhysicalRegister, ()>> =
                BTreeMap::new();
            for predecessor_id in cfg.get_predecessors(basic_block_id) {
                lifetimes.for_each_live_out_pair(*predecessor_id, |virt_reg, phys_reg| {
                    match (mapping.get_mut(virt_reg), phys_reg) {
                        // 1) No register currently assigned
                        // 2) No register assignment by predecessor
                        // => Nothing to do here!
                        (None, None) => { /* Nothing to do here */ }
                        // 1) No register currently assigned
                        // 2) Assigned register by predecessor
                        // => Use assigned register
                        (None, Some(got)) => {
                            mapping.insert(virt_reg.clone(), Ok(*got));
                        }
                        // 1) Potential register assigned
                        // 2) No register assignment by predecessor
                        // => Try to use assigned register (may be overwritten
                        // by inter--basic-block conflicts resolution
                        (Some(_), None) => { /* Nothing to do here */ }
                        // 1) Potential register assigned
                        // 2) Assigned register by predecessor
                        // => Check for conflict
                        (Some(expected), Some(got)) => {
                            match expected {
                                Ok(expected) => {
                                    // Conflict detected
                                    if expected != got {
                                        mapping.insert(virt_reg.clone(), Err(()));
                                    }

                                    // No conflict detected
                                }
                                // Conflict already detected
                                Err(_) => { /* Nothing to do here */ }
                            }
                        }
                    }
                });
            }

            // Update live-in set
            lifetimes.for_each_live_in_pair_mut(basic_block_id, |virt_reg, phys_reg| {
                if let Some(Ok(live_in)) = mapping.get(virt_reg) {
                    *phys_reg = Some(*live_in);
                }
            });

            // Prepare initial assignment
            state.reset_allocation_assignment();
            lifetimes.for_each_live_in_pair(basic_block_id, |virt_reg, phys_reg| {
                if let Some(phys_reg) = phys_reg {
                    state.allocate_register(*phys_reg);
                    state.assign_register(virt_reg.clone(), *phys_reg);
                }
            });

            // Allocate and assign registers for each instruction
            for (idx, instruction) in basic_block.instructions_mut().enumerate() {
                let instruction_idx = instruction.get_idx();

                arch::register_hints(instruction, |virt_reg, hinted_phys_reg, definition| {
                    let used = state.current(virt_reg);
                    let allocated = match (used, hinted_phys_reg) {
                        // 1) Assignment for used register already exists
                        // 2) Register hint exists
                        // => Check if they match
                        (Some(used), Some(hint)) => {
                            // 3) They do not match
                            // => copy used to hint and use proceed with hint
                            if used != hint {
                                let position =
                                    Position::new(symbol_id, basic_block_id, instruction_idx);

                                let allocated = match state.allocate_register(hint) {
                                    Some(allocated) => allocated,
                                    None => state.spill_virt_reg_by_phys_reg(position, hint),
                                };

                                let update = Update::Insertion(Insertion::new(
                                    position,
                                    Instruction::Mov(Mov::new(
                                        Operand::PhysicalRegister(
                                            used.resize(arch::WORD_SIZE as _),
                                        ),
                                        Operand::PhysicalRegister(
                                            hint.resize(arch::WORD_SIZE as _),
                                        ),
                                    )),
                                ));
                                state.patching.add_update(update);

                                // Free used register
                                state.free_used_register(used);

                                allocated

                            // => Re-use used register
                            } else {
                                used
                            }
                        }
                        // 1) Assignment for used register already exists
                        // 2) No conflicting register hint
                        // => Re-use register
                        (Some(used), None) => used,
                        // 1) No assignment for used register exists *or* spilled
                        // 2) Register hint exists
                        // => Use hint
                        (None, Some(hint)) => {
                            let allocated = match state.allocate_register(hint) {
                                Some(allocated) => allocated,
                                None => {
                                    let position =
                                        Position::new(symbol_id, basic_block_id, instruction_idx);
                                    state.spill_virt_reg_by_phys_reg(position, hint)
                                }
                            };

                            // Load the spilled value
                            if !definition {
                                let position =
                                    Position::new(symbol_id, basic_block_id, instruction_idx);
                                let update = Update::Insertion(Insertion::new(
                                    position,
                                    Instruction::Mov(Mov::new(
                                        Operand::LocalVariable(
                                            state.spill_slots.get_or_create_for_virt_reg(virt_reg),
                                        ),
                                        Operand::PhysicalRegister(
                                            allocated.resize(virt_reg.size() as _),
                                        ),
                                    )),
                                ));
                                state.patching.add_update(update);
                            }

                            allocated
                        }
                        // 1) No register assigned yet *or* spilled
                        // 2) No conflicting register hint
                        // => Allocate register
                        (None, None) => {
                            let allocated = match state.allocate_avail_register() {
                                Some(allocated) => allocated,
                                None => {
                                    let position =
                                        Position::new(symbol_id, basic_block_id, instruction_idx);
                                    let phys_reg = state.select_spill_phys_reg();
                                    state.spill_virt_reg_by_phys_reg(position, phys_reg)
                                }
                            };

                            // Load the spilled value
                            if !definition {
                                let position =
                                    Position::new(symbol_id, basic_block_id, instruction_idx);
                                let update = Update::Insertion(Insertion::new(
                                    position,
                                    Instruction::Mov(Mov::new(
                                        Operand::LocalVariable(
                                            state.spill_slots.get_or_create_for_virt_reg(virt_reg),
                                        ),
                                        Operand::PhysicalRegister(
                                            allocated.resize(virt_reg.size() as _),
                                        ),
                                    )),
                                ));
                                state.patching.add_update(update);
                            }

                            allocated
                        }
                    };

                    state.assign_register(virt_reg.clone(), allocated);
                });

                instruction.assign_physical_register(&state);

                // Special case: Handle calls
                if let Instruction::Call(call) = instruction {
                    let position = Position::new(symbol_id, basic_block_id, instruction_idx);

                    // Ignore return value(s)
                    let return_value_phys_regs = match call.get_dst() {
                        Some(Operand::PhysicalRegister(dst)) => {
                            assert!(PhysicalRegister::in_group(*dst, arch::LIR_RET_VAL_REGS[0]));
                            &arch::LIR_RET_VAL_REGS[0..1]
                        }
                        Some(Operand::PhysicalRegisterPair(dst_a, dst_b)) => {
                            assert!(PhysicalRegister::in_group(
                                *dst_a,
                                arch::LIR_RET_VAL_REGS[0]
                            ));
                            assert!(PhysicalRegister::in_group(
                                *dst_b,
                                arch::LIR_RET_VAL_REGS[1]
                            ));

                            &arch::LIR_RET_VAL_REGS[..]
                        }
                        _ => &[],
                    };

                    // Save caller-saved registers
                    for (virt_reg, phys_reg) in state.used_registers.iter() {
                        // Ignore non--caller-saved register
                        if !phys_reg.is_caller_saved() {
                            continue;
                        }

                        // Ignore return-value register
                        if return_value_phys_regs.contains(phys_reg) {
                            continue;
                        }

                        let spillslot = state.spill_slots.get_or_create_for_virt_reg(virt_reg);

                        let update = Update::Insertion(Insertion::new(
                            position.clone(),
                            Instruction::Mov(Mov::new(
                                Operand::PhysicalRegister(phys_reg.resize(virt_reg.size())),
                                Operand::LocalVariable(spillslot),
                            )),
                        ));
                        state.patching.add_update(update);
                    }

                    // Forget about caller saved registers - except return value!
                    state.used_registers.retain(|_, phys_reg| {
                        !arch::LIR_CALLER_SAVED_REGS.contains(phys_reg)
                            || return_value_phys_regs.contains(phys_reg)
                    });

                    for phys_reg in arch::LIR_CALLER_SAVED_REGS {
                        if return_value_phys_regs.contains(&phys_reg) {
                            continue;
                        }

                        state.available_registers.insert(phys_reg);
                    }
                }

                // Free all no longer used assignments
                state.free_unused_registers(idx);
            }

            // Process live-out set
            lifetimes.for_each_live_out_pair_mut(basic_block_id, |virt_reg, phys_reg| match state
                .current(virt_reg)
            {
                Some(allocated) => {
                    *phys_reg = Some(allocated);
                }
                None => {
                    *phys_reg = None;
                }
            });
        }

        state.patching.apply_updates(function);

        // Check for inter--basic-block conflicts
        let mut conflict_in_successor = BTreeSet::new();
        for basic_block in function.basic_blocks() {
            let basic_block_id = basic_block.get_id();
            for predecessor_id in cfg.get_predecessors(basic_block_id) {
                let predecessor = function.basic_block_by_id(*predecessor_id);
                let predecessor_id = predecessor.get_id();
                lifetimes.for_each_live_out_pair(predecessor_id, |out_virt_reg, out_phy_reg| {
                    lifetimes.for_each_live_in_pair(basic_block_id, |in_virt_reg, in_phy_reg| {
                        if in_virt_reg == out_virt_reg {
                            match (out_phy_reg, in_phy_reg) {
                                // 1) Live-out register is spilled
                                // 2) Live-in register is spilled
                                // => Nothing to do
                                (None, None) => { /* Nothing to do */ }
                                // 1) Live-out register is spilled
                                // 2) Live-in register is not-spilled
                                // => Load in successor
                                (None, Some(_)) => {
                                    conflict_in_successor
                                        .insert((basic_block_id, in_virt_reg.clone()));
                                }
                                // 1) Live-out register is not spilled
                                // 2) Live-in register is spilled
                                // => Store in predecessor
                                (Some(_), None) => {
                                    conflict_in_successor
                                        .insert((basic_block_id, in_virt_reg.clone()));
                                }
                                // 1) Live-out register is not spilled
                                // 2) Live-in register is not spilled
                                // => Check if they are the same
                                (Some(out_phys_reg), Some(int_phys_reg)) => {
                                    // They are the same: Nothing to do
                                    if out_phys_reg == int_phys_reg {
                                        // Nothing to do here!
                                        // They are different: store/load them
                                    } else {
                                        conflict_in_successor
                                            .insert((basic_block_id, in_virt_reg.clone()));
                                    }
                                }
                            }
                        }
                    });
                });
            }
        }

        for (successor_id, virt_reg) in conflict_in_successor {
            match lifetimes
                .live_in_regs
                .get(&successor_id)
                .unwrap()
                .get(&virt_reg)
                .unwrap()
            {
                Some(phys_reg) => {
                    let spill_slot = state.spill_slots.get_or_create_for_virt_reg(&virt_reg);
                    let mov = Instruction::Mov(Mov::new(
                        Operand::LocalVariable(spill_slot),
                        Operand::PhysicalRegister(phys_reg.resize(virt_reg.size() as _)),
                    ));

                    let successor = function.basic_block_by_id_mut(successor_id);
                    successor.prepend_instruction(mov);
                }
                // Physical register is already spilled!
                None => { /* Nothing to do here! */ }
            };

            for predecessor_id in cfg.get_predecessors(successor_id) {
                match lifetimes
                    .live_out_regs
                    .get(&*predecessor_id)
                    .unwrap()
                    .get(&virt_reg)
                    .unwrap()
                {
                    Some(phys_reg) => {
                        let spill_slot = state.spill_slots.get_or_create_for_virt_reg(&virt_reg);
                        let mov = Instruction::Mov(Mov::new(
                            Operand::PhysicalRegister(phys_reg.resize(virt_reg.size() as _)),
                            Operand::LocalVariable(spill_slot),
                        ));

                        let predecessor = function.basic_block_by_id_mut(*predecessor_id);
                        predecessor.append_non_terminator_instruction(mov);
                    }
                    // Physical register is already spilled!
                    None => { /* Nothing to do here! */ }
                };
            }
        }

        state.spill_slots.apply(function);
        function.update_position_numbers();
    }

    fn ssa_destruction(lifetimes: &mut Lifetimes, function: &mut Function, cfg: &CFG) {
        // Identify destinations of PHI functions
        let mut tmp_virt_regs = BTreeSet::new();
        for basic_block in function.basic_blocks() {
            for phi in basic_block.phi() {
                let dst_virt_reg = match phi.get_dst() {
                    Operand::VirtualRegister(virt_reg) => virt_reg,
                    _ => todo!(),
                };
                tmp_virt_regs.insert(dst_virt_reg.clone());
            }
        }

        // Allocate temporary registers
        let tmp_virt_regs: BTreeMap<_, _> = tmp_virt_regs
            .into_iter()
            .map(|virt_reg| {
                let tmp_virt_reg = function.allocate_virtual_register(virt_reg.size() as _);
                (virt_reg, tmp_virt_reg)
            })
            .collect();

        // Prepare src/dst pairs for PHI functions
        let mut pred_temp_phi: BTreeMap<
            BasicBlockID,
            BTreeSet<(Operand, VirtualRegister)>, // (src, dst)
        > = BTreeMap::new();

        let mut succ_temp_phi: BTreeMap<
            BasicBlockID,
            BTreeSet<(VirtualRegister, VirtualRegister)>, // (src, dst)
        > = BTreeMap::new();

        for basic_block in function.basic_blocks() {
            let basic_block_id = basic_block.get_id();
            let basic_block_label = basic_block.label();
            for successor_id in cfg.get_successors(basic_block_id) {
                let successor = function.basic_block_by_id(*successor_id);

                for phi in successor.phi() {
                    let dst_virt_reg = match phi.get_dst() {
                        Operand::VirtualRegister(virt_reg) => virt_reg,
                        _ => todo!(),
                    };
                    for (label, src) in phi.get_srcs() {
                        if label != basic_block_label {
                            continue;
                        }

                        let tmp_virt_reg = tmp_virt_regs.get(dst_virt_reg).unwrap();

                        let pred_tmp_phi = pred_temp_phi
                            .entry(basic_block_id)
                            .or_insert(BTreeSet::new());
                        pred_tmp_phi.insert((src.clone(), tmp_virt_reg.clone()));

                        let succ_tmp_phi = succ_temp_phi
                            .entry(*successor_id)
                            .or_insert(BTreeSet::new());
                        succ_tmp_phi.insert((tmp_virt_reg.clone(), dst_virt_reg.clone()));
                    }
                }
            }
        }

        // Perform SSA deconstruction
        for basic_block in function.basic_blocks_mut() {
            let basic_block_id = basic_block.get_id();

            if let Some(pred_tmp_virt_regs) = pred_temp_phi.get(&basic_block_id) {
                for (src, dst) in pred_tmp_virt_regs.iter() {
                    lifetimes.add_live_out_virt_reg(basic_block_id, dst.clone());
                    basic_block.append_non_terminator_instruction(Instruction::Mov(Mov::new(
                        src.clone(),
                        Operand::VirtualRegister(dst.clone()),
                    )));
                }
            }

            if let Some(succ_tmp_virt_regs) = succ_temp_phi.get(&basic_block_id) {
                for (src, dst) in succ_tmp_virt_regs.iter() {
                    lifetimes.add_live_in_virt_reg(basic_block_id, src.clone());
                    basic_block.prepend_instruction(Instruction::Mov(Mov::new(
                        Operand::VirtualRegister(src.clone()),
                        Operand::VirtualRegister(dst.clone()),
                    )));
                }
            }

            basic_block.resolve_phi();
        }

        function.update_position_numbers();
    }

    fn calling_convention(state: &mut State, function: &mut Function, cfg: &CFG) {
        for successor_id in cfg.get_successors(BasicBlockID::ENTRY) {
            if *successor_id == BasicBlockID::EXIT {
                continue;
            }

            // Move parameter from stack into register
            let mut stack_parameters = Vec::new();
            for (i, virt_reg) in function
                .virt_parameter_iter()
                .skip(arch::NUM_PARAM_REGS)
                .enumerate()
            {
                if let Some(phys_reg) = function.get_phys_parameter(virt_reg) {
                    stack_parameters.push((i, phys_reg));
                }
            }

            let successor = function.basic_block_by_id_mut(*successor_id);

            for (i, phys_reg) in stack_parameters {
                successor.prepend_instruction(Instruction::Mov(Mov::new(
                    Operand::PhysicalRegisterIndirectOffset(
                        PhysicalRegisterIndirect {
                            phys_reg: PhysicalRegister::RBP,
                            size: arch::WORD_SIZE as _,
                        },
                        ((2 + i) * arch::WORD_SIZE) as _,
                    ),
                    Operand::PhysicalRegister(phys_reg),
                )));
            }

            // Save callee-saved registers
            for reg in state.total_used_register.iter() {
                if !reg.is_callee_saved() {
                    continue;
                }
                let spill_slot = state.spill_slots.get_or_create_for_phys_reg(reg);
                let mov = Instruction::Mov(Mov::new(
                    Operand::PhysicalRegister(*reg),
                    Operand::LocalVariable(spill_slot),
                ));
                successor.prepend_instruction(mov);
            }
        }

        for predecessor_id in cfg.get_predecessors(BasicBlockID::EXIT) {
            if *predecessor_id == BasicBlockID::ENTRY {
                continue;
            }
            let predecessor = function.basic_block_by_id_mut(*predecessor_id);

            if let Some(Instruction::Ret(ret)) = predecessor.terminator() {
                if let Some(operand) = ret.get_src() {
                    match operand {
                        Operand::Immediate(_) | Operand::PhysicalRegister(_) => {
                            let mov = Instruction::Mov(Mov::new(
                                operand.clone(),
                                Operand::PhysicalRegister(
                                    arch::LIR_RET_VAL_REGS[0]
                                        .resize(operand.try_size().unwrap() as _),
                                ),
                            ));
                            predecessor.append_non_terminator_instruction(mov);
                        }
                        Operand::PhysicalRegisterPair(phys_reg_a, phys_reg_b) => {
                            let mov = Instruction::Mov(Mov::new(
                                Operand::PhysicalRegister(*phys_reg_a),
                                Operand::PhysicalRegister(
                                    arch::LIR_RET_VAL_REGS[0].resize(phys_reg_a.size()),
                                ),
                            ));
                            predecessor.append_non_terminator_instruction(mov);

                            let mov = Instruction::Mov(Mov::new(
                                Operand::PhysicalRegister(*phys_reg_b),
                                Operand::PhysicalRegister(
                                    arch::LIR_RET_VAL_REGS[1].resize(phys_reg_b.size()),
                                ),
                            ));
                            predecessor.append_non_terminator_instruction(mov);
                        }
                        _ => todo!(),
                    };
                }
            }

            for reg in state.total_used_register.iter() {
                if !reg.is_callee_saved() {
                    continue;
                }
                let spill_slot = state.spill_slots.get_or_create_for_phys_reg(reg);
                let mov = Instruction::Mov(Mov::new(
                    Operand::LocalVariable(spill_slot),
                    Operand::PhysicalRegister(*reg),
                ));
                predecessor.append_non_terminator_instruction(mov);
            }
        }

        function.update_position_numbers();
    }
}

impl Pass for LinearScanPass {
    fn pass_identifiers(&self) -> &[crate::passes::pass::PassIdentifier] {
        &[
            PassIdentifier::Lifetime,
            PassIdentifier::SSADeconstruction,
            PassIdentifier::RegisterAllocation,
            PassIdentifier::CallingConvention,
        ]
    }

    fn required_passes(&self) -> &[crate::passes::pass::PassIdentifier] {
        &[PassIdentifier::Lowering, PassIdentifier::CFG]
    }

    fn invalidated_passes(&self) -> &[PassIdentifier] {
        &[]
    }

    fn invalidate_state(&self, _: &mut CompilerState) {
        // Nothing to do here!
    }

    fn cleanup_state(&self, _: &mut CompilerState) {
        // Nothing to do here!
    }

    fn run_pass(
        &self,
        target: SymbolID,
        compiler: &Compiler,
        compiler_state: &mut CompilerState,
    ) -> Result<SymbolID, PassError> {
        // Find function associated with target
        let symbol = compiler.symbols.get_by_id(target);

        // Early Out: do not perform any analysis on external functions
        if symbol.external() {
            return Ok(target);
        }

        let mut function = compiler_state.take_lowered_function();
        let mut state = State::new(&function);
        let mut lifetimes = Lifetimes::new(&function);

        log::debug!(
            "Running {} pass on function '{}'",
            PassIdentifier::RegisterAllocation,
            function.identifier()
        );

        // Get relevant analysis results
        let cfg = compiler_state.cfg();

        // Step 1: Calculate lifetimes
        Self::lifetime(&mut lifetimes, &mut function, cfg);

        // Step 2: Destruct SSA form
        Self::ssa_destruction(&mut lifetimes, &mut function, cfg);

        // Step 3: Perform linear scan
        Self::linear_scan(&mut state, &mut lifetimes, &mut function, cfg);

        // Step 4: Perform remaining calling convention steps
        Self::calling_convention(&mut state, &mut function, cfg);

        // Step n: Mark function as processed
        state.spill_slots.apply(&mut function);
        compiler_state.set_lowered_function(function);

        Ok(target)
    }
}
