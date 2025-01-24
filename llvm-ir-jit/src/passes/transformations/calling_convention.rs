//! Transformation pass to respect the System V calling convention.

use core::marker::PhantomData;

use alloc::collections::btree_set::BTreeSet;
use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use crate::arch::arch;
use crate::assembler::allocator::Allocator;
use crate::assembler::assembler::Assembler;
use crate::compiler::compiler::Compiler;
use crate::lowered::basic_block;
use crate::lowered::function::Function;
use crate::lowered::instruction::Instruction;
use crate::lowered::instruction::LoweredInstruction;
use crate::lowered::mov::Mov;
use crate::lowered::operand::LocalVariable;
use crate::lowered::operand::Operand;
use crate::lowered::operand::PhysicalRegister;
use crate::lowered::position::Position;
use crate::passes::analysis::cfg::CFG;
use crate::passes::pass::Pass;
use crate::passes::pass::PassError;
use crate::passes::pass::PassIdentifier;
use crate::passes::pass::PassTarget;
use crate::passes::patching::Insertion;
use crate::passes::patching::Patching;
use crate::passes::patching::Update;
use crate::passes::spill_slots::SpillSlots;

/// Pass to respect the System V calling convention.
#[derive(Debug)]
pub struct CallingConventionPass<Alloc: Allocator, Asm: Assembler<Alloc>> {
    patching: Patching,
    spill_slots: SpillSlots,
    allocator: PhantomData<Alloc>,
    assembler: PhantomData<Asm>,
}

impl<Alloc: Allocator, Asm: Assembler<Alloc>> CallingConventionPass<Alloc, Asm> {
    /// Create a new instance of [`CallingConventionPass`]
    pub fn new() -> Self {
        Self {
            patching: Patching::new(),
            spill_slots: SpillSlots::new(),
            allocator: PhantomData,
            assembler: PhantomData,
        }
    }

    fn is_internal(function: &Function) -> bool {
        let identifier = function.identifier();
        if identifier.starts_with("llvm.lifetime")
            || identifier.starts_with("llvm.va")
            || identifier.starts_with("llvm.dbg")
        {
            return true;
        }

        return false;
    }

    fn save_callee_saved_regs(
        &mut self,
        function: &mut Function,
        cfg: &CFG,
    ) -> BTreeMap<PhysicalRegister, LocalVariable> {
        let callee_saved_registers: Vec<_> = function
            .used_callee_saved_regs()
            .map(|phys_reg| phys_reg.resize(arch::WORD_SIZE))
            .collect();
        let mut spill_slots = BTreeMap::new();
        for phys_reg in callee_saved_registers {
            spill_slots.insert(
                phys_reg,
                self.spill_slots.get_or_create_phys(function, &phys_reg),
            );
        }

        for basic_block_id in cfg.get_successors(basic_block::BasicBlockID::ENTRY) {
            // Skip ENTRY/EXIT
            if basic_block_id.is_entry() || basic_block_id.is_exit() {
                continue;
            }
            let basic_block = function.basic_block_by_id(*basic_block_id);
            let position = basic_block.first_position() + 1isize;

            for (phys_reg, spill_slot) in spill_slots.iter() {
                let instruction = Instruction::Mov(Mov::new(
                    Operand::PhysicalRegister(*phys_reg),
                    Operand::LocalVariable(spill_slot.clone()),
                ));
                let update = Update::Insertion(Insertion::new(position, instruction));
                self.patching.add_update(update);
            }
        }

        spill_slots
    }

    fn restore_callee_saved_regs(
        &mut self,
        function: &mut Function,
        cfg: &CFG,
        callee_saved_regs: BTreeMap<PhysicalRegister, LocalVariable>,
    ) {
        // Step 1: Restore used callee-saved registers
        for basic_block_id in cfg.get_predecessors(basic_block::BasicBlockID::EXIT) {
            // Skip ENTRY/EXIT
            if basic_block_id.is_entry() || basic_block_id.is_exit() {
                continue;
            }
            let basic_block = function.basic_block_by_id(*basic_block_id);

            if let Some(Instruction::Ret(_)) = basic_block.terminator() {
                let position = basic_block.last_position();

                for (phys_reg, spill_slot) in callee_saved_regs.iter() {
                    let instruction = Instruction::Mov(Mov::new(
                        Operand::LocalVariable(spill_slot.clone()),
                        Operand::PhysicalRegister(*phys_reg),
                    ));
                    let update = Update::Insertion(Insertion::new(position, instruction));
                    self.patching.add_update(update);
                }
            }
        }
    }

    fn save_restore_caller_saved_regs(
        &mut self,
        jit: &Compiler<Alloc, Asm>,
        function: &mut Function,
    ) {
        let mut caller_saved_registers = BTreeSet::new();
        for basic_block in function.basic_blocks() {
            for instruction in basic_block.instructions() {
                if let Instruction::Call(call) = instruction {
                    if let Operand::Function(taget_function_index) = call.get_target() {
                        if let Some(target_function) =
                            jit.lowered_functions.get(&taget_function_index)
                        {
                            if Self::is_internal(target_function) {
                                // Skip: Internal functions
                                continue;
                            }
                        }
                    }
                    caller_saved_registers.extend(
                        call.used_caller_saved_regs()
                            .map(|phys_reg| phys_reg.resize(arch::WORD_SIZE)),
                    );
                }
            }
        }

        for phys_reg in caller_saved_registers {
            self.spill_slots.get_or_create_phys(function, &phys_reg);
        }

        let function_idx = function.get_idx();
        for basic_block in function.basic_blocks() {
            let basic_block_id = basic_block.get_id();

            for instruction in basic_block.instructions() {
                if let Instruction::Call(call) = instruction {
                    for phys_reg in call.used_caller_saved_regs() {
                        if let Operand::Function(taget_function_index) = call.get_target() {
                            if let Some(target_function) =
                                jit.lowered_functions.get(&taget_function_index)
                            {
                                if Self::is_internal(target_function) {
                                    // Skip: Internal functions
                                    continue;
                                }
                            }
                        }
                        let spill_slot = self.spill_slots.get_phys(function, phys_reg).unwrap();
                        let instruction_idx = instruction.get_idx();
                        let position = Position::new(function_idx, basic_block_id, instruction_idx);

                        let instruction = Instruction::Mov(Mov::new(
                            Operand::PhysicalRegister(*phys_reg),
                            Operand::LocalVariable(spill_slot.clone()),
                        ));
                        let update = Update::Insertion(Insertion::new(position, instruction));
                        self.patching.add_update(update);

                        let instruction = Instruction::Mov(Mov::new(
                            Operand::LocalVariable(spill_slot.clone()),
                            Operand::PhysicalRegister(*phys_reg),
                        ));
                        let update =
                            Update::Insertion(Insertion::new(position + 1usize, instruction));
                        self.patching.add_update(update);
                    }
                }
            }
        }
    }

    fn add_return(&mut self, function: &mut Function, cfg: &CFG) {
        for basic_block_id in cfg.get_predecessors(basic_block::BasicBlockID::EXIT) {
            // Skip ENTRY/EXIT
            if basic_block_id.is_entry() || basic_block_id.is_exit() {
                continue;
            }
            let basic_block = function.basic_block_by_id(*basic_block_id);

            if let Some(Instruction::Ret(ret)) = basic_block.terminator() {
                let operand = match ret.get_src() {
                    Some(operand) => operand,
                    None => continue,
                };

                match operand {
                    Operand::Immediate(_) | Operand::Null(_) => operand,

                    Operand::VirtualRegister(_)
                    | Operand::VirtualRegisterPair(..)
                    | Operand::VirtualRegisterIndirect(_) => {
                        panic!("Unexpected virtual register in RET instruction");
                    }

                    Operand::PhysicalRegister(_)
                    | Operand::PhysicalRegisterPair(..)
                    | Operand::PhysicalRegisterIndirect(_) => {
                        // Nothing to do here!
                        continue;
                    }

                    _ => panic!("Unexpected operand for RET instruction"),
                };

                let position = basic_block.last_position();

                let instruction = Instruction::Mov(Mov::new(
                    operand.clone(),
                    Operand::PhysicalRegister(
                        PhysicalRegister::RAX.resize(operand.try_size().unwrap()),
                    ),
                ));
                let update = Update::Insertion(Insertion::new(position, instruction));
                self.patching.add_update(update);
            }
        }
    }
}

impl<Alloc: Allocator, Asm: Assembler<Alloc>> Pass<Alloc, Asm>
    for CallingConventionPass<Alloc, Asm>
{
    fn pass_identifiers(&self) -> &[crate::passes::pass::PassIdentifier] {
        &[PassIdentifier::CallingConvention]
    }

    fn required_passes(&self) -> &[crate::passes::pass::PassIdentifier] {
        &[
            PassIdentifier::Lowering,
            PassIdentifier::PreSimplification,
            PassIdentifier::CFG,
            PassIdentifier::Lifetime,
            PassIdentifier::RegisterAllocation,
            PassIdentifier::SSADeconstruction,
        ]
    }

    fn invalidated_passes(&self) -> &[PassIdentifier] {
        &[]
    }

    fn run_pass(
        &mut self,
        target: PassTarget,
        jit: &mut Compiler<Alloc, Asm>,
    ) -> Result<PassTarget, PassError> {
        // Find function associated with target
        let function_index = match &target {
            PassTarget::Lowered(function_index) => function_index,
            _ => panic!(
                "Unexpected target \"{}\" for {} pass",
                target,
                PassIdentifier::CallingConvention
            ),
        };
        let mut function = jit.lowered_functions.take(function_index).unwrap();

        // Early Out: do not perform any analysis on external functions
        if function.is_external() {
            jit.lowered_functions.insert(function);
            return Ok(target);
        }

        let cfg = jit.cfgs.get(function_index).unwrap();
        log::debug!(
            "Running {} pass on function '{}'",
            PassIdentifier::CallingConvention,
            function.identifier()
        );

        // Step 1: Save callee-saved registers
        log::trace!(
            "Save callee-saved registers of function '{}'",
            function.identifier()
        );
        let callee_saved_regs = self.save_callee_saved_regs(&mut function, cfg);

        // Step 2: Save/restore caller-saved registers
        log::trace!(
            "Save/Restore caller-saved registers of function '{}'",
            function.identifier()
        );
        self.save_restore_caller_saved_regs(jit, &mut function);

        // Step 3: Restore callee-saved registers
        log::trace!(
            "Restore callee-saved registers of function '{}'",
            function.identifier()
        );
        self.restore_callee_saved_regs(&mut function, cfg, callee_saved_regs);

        log::trace!(
            "Add return statement of function '{}'",
            function.identifier()
        );
        self.add_return(&mut function, cfg);

        // Step 5: Apply updates
        log::trace!("Apply updates to finialize calling convention pass");
        self.patching.apply_updates(&mut function);

        // Step 6: Mark function as processed
        jit.lowered_functions.insert(function);

        // Reset internal function-related state
        self.spill_slots.clear();

        Ok(target)
    }
}
