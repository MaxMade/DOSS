//! Transformation pass to respect the System V calling convention.

use alloc::collections::BTreeMap;
use alloc::collections::BTreeSet;
use alloc::vec::Vec;

use crate::arch::arch;
use crate::instructions::basic_block;
use crate::instructions::function::Function;
use crate::instructions::instruction::Instruction;
use crate::instructions::instruction::LoweredInstruction;
use crate::instructions::mov::Mov;
use crate::instructions::operand::FunctionSymbol;
use crate::instructions::operand::Immediate;
use crate::instructions::operand::LocalSymbol;
use crate::instructions::operand::Operand;
use crate::instructions::operand::PhysicalRegister;
use crate::instructions::position::Position;
use crate::instructions::push::Push;
use crate::instructions::sub::Sub;
use crate::jit::JITCompiler;
use crate::passes::pass::Pass;
use crate::passes::pass::PassError;
use crate::passes::pass::PassIdentifier;
use crate::passes::patching::Insertion;
use crate::passes::patching::Patching;
use crate::passes::patching::Update;

/// Pass to respect the System V calling convention.
#[derive(Debug)]
pub struct CallingConventionPass {
    patching: Patching,
}

impl CallingConventionPass {
    const RET_VAL_REGS: [PhysicalRegister; 2] = [PhysicalRegister::RAX, PhysicalRegister::RDX];

    const PARAM_REGS: [PhysicalRegister; 6] = [
        PhysicalRegister::RDI,
        PhysicalRegister::RSI,
        PhysicalRegister::RDX,
        PhysicalRegister::RCX,
        PhysicalRegister::R8,
        PhysicalRegister::R9,
    ];

    const CALLER_SAVED_REGS: [PhysicalRegister; 9] = [
        PhysicalRegister::RAX,
        PhysicalRegister::RDI,
        PhysicalRegister::RSI,
        PhysicalRegister::RDX,
        PhysicalRegister::RCX,
        PhysicalRegister::R8,
        PhysicalRegister::R9,
        PhysicalRegister::R10,
        PhysicalRegister::R11,
    ];

    const CALLEE_SAVED_REGS: [PhysicalRegister; 5] = [
        PhysicalRegister::RBX,
        PhysicalRegister::R12,
        PhysicalRegister::R13,
        PhysicalRegister::R14,
        PhysicalRegister::R15,
    ];

    /// Create a new instance of [`CallingConventionPass`]
    pub fn new() -> Self {
        Self {
            patching: Patching::new(),
        }
    }

    fn save_callee_saved_regs(
        &mut self,
        jit: &JITCompiler,
        function: &mut Function,
    ) -> BTreeMap<PhysicalRegister, LocalSymbol> {
        let cfg = jit.cfgs.get(function.identifier()).unwrap();
        let lifetimes = jit.lifetimes.get(function.identifier()).unwrap();

        // Step 1: Identify all used callee-saved registers
        let mut used_callee_saved_regs = BTreeMap::from_iter(
            Self::CALLEE_SAVED_REGS
                .iter()
                .cloned()
                .map(|reg| (reg, false)),
        );
        for lifetime in lifetimes.lifetimes() {
            let phys_reg = lifetime.try_get_phys_reg().unwrap().resize(arch::WORD_SIZE);
            for callee_saved_reg in Self::CALLEE_SAVED_REGS {
                if callee_saved_reg == phys_reg {
                    used_callee_saved_regs.insert(phys_reg, true);
                    break;
                }
            }
        }

        // Step 2: Allocate spill slots for all used callee-saved registers
        let mut spill_slots = BTreeMap::new();
        for (phys_reg, used) in used_callee_saved_regs.iter() {
            // Skip unused registers
            if !used {
                continue;
            }

            let spill_slot = function.allocate_symbol(arch::WORD_SIZE as u32, arch::WORD_SIZE as u32);
            spill_slots.insert(*phys_reg, spill_slot);
        }

        // Step 3: Save used callee-saved registers
        for basic_block_id in cfg.get_successors(basic_block::BasicBlockID::ENTRY) {
            // Skip ENTRY/EXIT
            if basic_block_id.is_entry() || basic_block_id.is_exit() {
                continue;
            }
            let basic_block = function.basic_block_by_id(*basic_block_id);
            let position = basic_block.first_position() + 1isize;

            for (phys_reg, used) in used_callee_saved_regs.iter() {
                // Skip unused registers
                if !used {
                    continue;
                }

                let spill_slot = spill_slots.get(phys_reg).unwrap();
                let instruction = Instruction::Mov(Mov::new(
                    Operand::PhysicalRegister(*phys_reg),
                    Operand::LocalSymbol(spill_slot.clone()),
                ));
                let update = Update::Insertion(Insertion::new(position, instruction));
                log::trace!("Save used callee-saved register: {}", update);
                self.patching.add_update(update);
            }
        }

        spill_slots
    }

    fn restore_callee_saved_regs(
        &mut self,
        jit: &JITCompiler,
        function: &mut Function,
        spill_slots: BTreeMap<PhysicalRegister, LocalSymbol>,
    ) {
        let cfg = jit.cfgs.get(function.identifier()).unwrap();

        // Step 1: Restore used callee-saved registers
        for basic_block_id in cfg.get_predecessors(basic_block::BasicBlockID::EXIT) {
            // Skip ENTRY/EXIT
            if basic_block_id.is_entry() || basic_block_id.is_exit() {
                continue;
            }
            let basic_block = function.basic_block_by_id(*basic_block_id);

            // Skip every basic block which does not end with RET instruction
            if !matches!(basic_block.terminator(), Some(Instruction::Ret(_))) {
                continue;
            }

            let position = basic_block.last_position();

            for (phys_reg, spill_slot) in spill_slots.iter() {
                let instruction = Instruction::Mov(Mov::new(
                    Operand::LocalSymbol(spill_slot.clone()),
                    Operand::PhysicalRegister(*phys_reg),
                ));
                let update = Update::Insertion(Insertion::new(position, instruction));
                log::trace!("Restore used callee-saved register: {}", update);
                self.patching.add_update(update);
            }
        }
    }

    fn save_restore_prepare_caller_saved_regs(
        &mut self,
        jit: &JITCompiler,
        function: &mut Function,
    ) {
        let function_idx = function.get_idx();
        let lifetimes = jit.lifetimes.get(function.identifier()).unwrap();

        // Step 1: Identify all used caller-saved registers
        let mut used_caller_saved_regs: BTreeMap<Position, BTreeSet<PhysicalRegister>> =
            BTreeMap::new();
        let mut insert_phys_reg_for_pos = |position: Position, phys_reg: PhysicalRegister| {
            let phys_reg = phys_reg.resize(arch::WORD_SIZE);
            match used_caller_saved_regs.get_mut(&position) {
                Some(caller_saved_regs) => {
                    caller_saved_regs.insert(phys_reg);
                }
                None => {
                    let mut caller_saved_regs = BTreeSet::new();
                    caller_saved_regs.insert(phys_reg);
                    used_caller_saved_regs.insert(position, caller_saved_regs);
                }
            };
        };
        for basic_block in function.regular_basic_blocks() {
            let basic_block_id = basic_block.get_id();

            for instruction in basic_block.instructions() {
                let instruction_idx = instruction.get_idx();

                if let Instruction::Call(call) = instruction {
                    if let Operand::FunctionSymbol(FunctionSymbol { identifier }) =
                        call.get_target()
                    {
                        if identifier.starts_with("llvm.lifetime")
                            || identifier.starts_with("llvm.va")
                        {
                            // Skip: Internal functions
                            continue;
                        }
                    }

                    let position = Position::new(function_idx, basic_block_id, instruction_idx);

                    for lifetime in lifetimes.lifetimes() {
                        let phys_reg = lifetime.try_get_phys_reg().unwrap().resize(arch::WORD_SIZE);
                        for caller_saved_reg in Self::CALLER_SAVED_REGS {
                            if caller_saved_reg == phys_reg {
                                insert_phys_reg_for_pos(position, phys_reg);
                                break;
                            }
                        }
                    }
                }
            }
        }

        // Step 2: Allocate spill slots for all used caller-saved registers
        let mut spill_slots = BTreeMap::new();
        for phys_regs in used_caller_saved_regs.values() {
            for phys_reg in phys_regs {
                spill_slots.insert(phys_reg.resize(arch::WORD_SIZE), function.allocate_spill_slot(*phys_reg));
            }
        }

        // Step 3: Save used caller-saved registers
        for (position, phys_regs) in used_caller_saved_regs.iter() {
            for phys_reg in phys_regs.iter() {
                let spill_slot = spill_slots.get(phys_reg).unwrap();
                let instruction = Instruction::Mov(Mov::new(
                    Operand::PhysicalRegister(*phys_reg),
                    Operand::LocalSymbol(spill_slot.clone()),
                ));
                let update = Update::Insertion(Insertion::new(*position, instruction));
                log::trace!("Save used caller-saved register: {}", update);
                self.patching.add_update(update);
            }
        }

        // Step 4: Move parameter registers/return values
        for basic_block in function.regular_basic_blocks() {
            let basic_block_id = basic_block.get_id();

            for instruction in basic_block.instructions() {
                let instruction_idx = instruction.get_idx();

                if let Instruction::Call(call) = instruction {
                    if let Operand::FunctionSymbol(FunctionSymbol { identifier }) =
                        call.get_target()
                    {
                        if identifier.starts_with("llvm.lifetime")
                            || identifier.starts_with("llvm.va")
                        {
                            // Skip: Internal functions
                            continue;
                        }
                    }

                    let position = Position::new(function_idx, basic_block_id, instruction_idx);

                    let num_parameters = call.get_parameters().len();
                    let num_reg_parameters = usize::min(num_parameters, Self::PARAM_REGS.len());
                    let num_stack_parameters =
                        num_parameters.saturating_sub(Self::PARAM_REGS.len());

                    // Step 4.1: Align stack if necessary
                    if num_stack_parameters % 2 != 0 {
                        let instruction = Instruction::Sub(Sub::new(
                            Operand::Immediate(Immediate::Imm64(8)),
                            Operand::PhysicalRegister(PhysicalRegister::RSP),
                        ));
                        let update = Update::Insertion(Insertion::new(position, instruction));
                        log::trace!("Aligned stack pointer: {}", update);
                        self.patching.add_update(update);
                    }

                    // Step 4.2: Push parameters onto stack
                    for parameter in call.get_parameters().skip(Self::PARAM_REGS.len()).rev() {
                        let parameter = match parameter {
                            Operand::PhysicalRegister(register) => {
                                Operand::PhysicalRegister(register.resize(arch::WORD_SIZE))
                            }
                            Operand::Immediate(Immediate::Imm8(immediate)) => {
                                Operand::Immediate(Immediate::Imm64(*immediate as u64))
                            }
                            Operand::Immediate(Immediate::Imm16(immediate)) => {
                                Operand::Immediate(Immediate::Imm64(*immediate as u64))
                            }
                            Operand::Immediate(Immediate::Imm32(immediate)) => {
                                Operand::Immediate(Immediate::Imm64(*immediate as u64))
                            }
                            Operand::Immediate(Immediate::Imm64(immediate)) => {
                                Operand::Immediate(Immediate::Imm64(*immediate as u64))
                            }
                            _ => panic!(),
                        };
                        let instruction = Instruction::Push(Push::new(parameter));
                        let update = Update::Insertion(Insertion::new(position, instruction));
                        log::trace!("Pushed parameter onto stack: {}", update);
                        self.patching.add_update(update);
                    }

                    // Step 4.3: Move parameter to registers
                    for (i, parameter) in call.get_parameters().enumerate() {
                        if i >= num_reg_parameters {
                            break;
                        }

                        match parameter {
                            Operand::Immediate(imm) => {
                                let instruction = Instruction::Mov(Mov::new(
                                    parameter.clone(),
                                    Operand::PhysicalRegister(
                                        Self::PARAM_REGS[i].resize(imm.size()),
                                    ),
                                ));
                                let update =
                                    Update::Insertion(Insertion::new(position, instruction));
                                log::trace!("Stored to parameter register: {}", update);
                                self.patching.add_update(update);
                            }
                            Operand::PhysicalRegister(phys_reg)
                                if Self::CALLER_SAVED_REGS.contains(&phys_reg.resize(arch::WORD_SIZE)) =>
                            {
                                let spill_slot = function.try_get_spill_slot(*phys_reg).unwrap();
                                let instruction = Instruction::Mov(Mov::new(
                                    Operand::LocalSymbol(spill_slot),
                                    Operand::PhysicalRegister(
                                        Self::PARAM_REGS[i].resize(phys_reg.size()),
                                    ),
                                ));
                                let update =
                                    Update::Insertion(Insertion::new(position, instruction));
                                log::trace!("Stored to parameter register: {}", update);
                                self.patching.add_update(update);
                            }
                            Operand::PhysicalRegister(phys_reg) => {
                                let instruction = Instruction::Mov(Mov::new(
                                    parameter.clone(),
                                    Operand::PhysicalRegister(
                                        Self::PARAM_REGS[i].resize(phys_reg.size()),
                                    ),
                                ));
                                let update =
                                    Update::Insertion(Insertion::new(position, instruction));
                                log::trace!("Stored to parameter register: {}", update);
                                self.patching.add_update(update);
                            }
                            _ => panic!(),
                        }
                    }

                    // Step 4.4: Move return value to registers
                    match call.get_dst() {
                        Some(Operand::PhysicalRegister(phys_reg)) => {
                            let instruction = Instruction::Mov(Mov::new(
                                Operand::PhysicalRegister(
                                    PhysicalRegister::RAX.resize(phys_reg.size()),
                                ),
                                Operand::PhysicalRegister(*phys_reg),
                            ));
                            let update =
                                Update::Insertion(Insertion::new(position + 1usize, instruction));
                            log::trace!("Loaded from return value register: {}", update);
                            self.patching.add_update(update);

                            // Mark called-saved as no longer used (must not be restored during
                            // step 5)
                            if let Some(caller_saved_regs) =
                                used_caller_saved_regs.get_mut(&position)
                            {
                                caller_saved_regs.remove(&phys_reg.resize(arch::WORD_SIZE));
                            }
                        }
                        Some(Operand::PhysicalRegisterPair(phys_reg_a, phys_reg_b)) => {
                            let instruction = Instruction::Mov(Mov::new(
                                Operand::PhysicalRegister(
                                    PhysicalRegister::RAX.resize(phys_reg_a.size()),
                                ),
                                Operand::PhysicalRegister(*phys_reg_a),
                            ));
                            let update =
                                Update::Insertion(Insertion::new(position + 1usize, instruction));
                            log::trace!("Loaded from return value register: {}", update);
                            self.patching.add_update(update);

                            let instruction = Instruction::Mov(Mov::new(
                                Operand::PhysicalRegister(
                                    PhysicalRegister::RDX.resize(phys_reg_b.size()),
                                ),
                                Operand::PhysicalRegister(*phys_reg_b),
                            ));
                            let update =
                                Update::Insertion(Insertion::new(position + 1usize, instruction));
                            log::trace!("Loaded from return value register: {}", update);
                            self.patching.add_update(update);

                            // Mark called-saved as no longer used (must not be restored during
                            // step 5)
                            if let Some(caller_saved_regs) =
                                used_caller_saved_regs.get_mut(&position)
                            {
                                caller_saved_regs.remove(&phys_reg_a.resize(arch::WORD_SIZE));
                                caller_saved_regs.remove(&phys_reg_b.resize(arch::WORD_SIZE));
                            }
                        }
                        Some(dst) => panic!("Unexpected call destination operand: {}", dst),
                        None => { /* Nothing to do here! */ }
                    }
                }
            }
        }

        // Step 5: Restore used caller-saved registers
        for (position, phys_regs) in used_caller_saved_regs.iter() {
            for phys_reg in phys_regs.iter() {
                let spill_slot = spill_slots.get(phys_reg).unwrap();
                let instruction = Instruction::Mov(Mov::new(
                    Operand::LocalSymbol(spill_slot.clone()),
                    Operand::PhysicalRegister(*phys_reg),
                ));
                let update = Update::Insertion(Insertion::new(*position + 1usize, instruction));
                log::trace!("Restore used caller-saved register: {}", update);
                self.patching.add_update(update);
            }
        }
    }

    fn store_return_value(&mut self, jit: &mut JITCompiler, function: &mut Function) {
        let cfg = jit.cfgs.get(function.identifier()).unwrap();

        for basic_block_id in cfg.get_predecessors(basic_block::BasicBlockID::EXIT) {
            // Skip ENTRY/EXIT
            if basic_block_id.is_entry() || basic_block_id.is_exit() {
                continue;
            }
            let basic_block = function.basic_block_by_id(*basic_block_id);

            // Get RET instruction
            let ret = match basic_block.terminator() {
                Some(Instruction::Ret(ret)) => ret,
                _ => continue,
            };

            let position = basic_block.last_position();
            match ret.get_src() {
                Some(Operand::Immediate(immediate)) => {
                    let instruction = Instruction::Mov(Mov::new(
                        Operand::Immediate(*immediate),
                        Operand::PhysicalRegister(Self::RET_VAL_REGS[0].resize(immediate.size())),
                    ));
                    let update = Update::Insertion(Insertion::new(position, instruction));
                    log::trace!("Move to return value register: {}", update);
                    self.patching.add_update(update);
                }
                Some(Operand::PhysicalRegister(phys_reg)) => {
                    let instruction = Instruction::Mov(Mov::new(
                        Operand::PhysicalRegister(*phys_reg),
                        Operand::PhysicalRegister(Self::RET_VAL_REGS[0].resize(phys_reg.size())),
                    ));
                    let update = Update::Insertion(Insertion::new(position, instruction));
                    log::trace!("Move to return value register: {}", update);
                    self.patching.add_update(update);
                }
                Some(Operand::PhysicalRegisterPair(phys_reg_a, phys_reg_b)) => {
                    let instruction = Instruction::Mov(Mov::new(
                        Operand::PhysicalRegister(*phys_reg_a),
                        Operand::PhysicalRegister(Self::RET_VAL_REGS[0].resize(phys_reg_a.size())),
                    ));
                    let update = Update::Insertion(Insertion::new(position, instruction));
                    log::trace!("Move to return value register: {}", update);
                    self.patching.add_update(update);

                    let instruction = Instruction::Mov(Mov::new(
                        Operand::PhysicalRegister(*phys_reg_b),
                        Operand::PhysicalRegister(Self::RET_VAL_REGS[1].resize(phys_reg_b.size())),
                    ));
                    let update = Update::Insertion(Insertion::new(position, instruction));
                    log::trace!("Move to return value register: {}", update);
                    self.patching.add_update(update);
                }
                None => { /* Nothing to do here! */ }
                _ => panic!(),
            }
        }
    }
}

impl Pass for CallingConventionPass {
    fn pass_identifiers(&self) -> &[crate::passes::pass::PassIdentifier] {
        &[PassIdentifier::CallingConvention]
    }

    fn required_passes(&self) -> &[crate::passes::pass::PassIdentifier] {
        &[
            PassIdentifier::Lowering,
            PassIdentifier::CFG,
            PassIdentifier::Lifetime,
            PassIdentifier::RegisterAllocation,
            PassIdentifier::SSADeconstruction,
        ]
    }

    fn invalidated_passes(&self) -> &[PassIdentifier] {
        &[]
    }

    fn run_pass(&mut self, jit: &mut JITCompiler) -> Result<(), PassError> {
        log::debug!("Promote to System V ABI Calling Convention");

        // Iterate over function to insert appropriates move operations
        log::debug!("Insert move operations in respect to calling convention");
        let mut updated_functions = Vec::new();
        while let Some(mut function) = jit.lowered_functions.pop_first() {
            // Step 1: Save callee-saved registers
            log::debug!(
                "Save callee-saved registers of function '{}'",
                function.identifier()
            );
            let spill_slots = self.save_callee_saved_regs(jit, &mut function);

            // Step 3: Save/restore caller-saved registers
            log::debug!(
                "Save/Prepare/Restore caller-saved registers of function '{}'",
                function.identifier()
            );
            self.save_restore_prepare_caller_saved_regs(jit, &mut function);

            // Step 1: Move return value to appropaite registers
            log::debug!(
                "Store return value of function '{}' to required register(s) (if any)",
                function.identifier()
            );
            self.store_return_value(jit, &mut function);

            // Step 4: Restore callee-saved registers
            log::debug!(
                "Restore callee-saved registers of function '{}'",
                function.identifier()
            );
            self.restore_callee_saved_regs(jit, &mut function, spill_slots);

            updated_functions.push(function);
        }
        jit.lowered_functions.extend(updated_functions.into_iter());

        // Apply updates
        log::debug!("Apply updates to finialize calling convention pass");
        self.patching.apply_updates(jit);

        Ok(())
    }
}
