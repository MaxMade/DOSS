//! Early simplication pass operating on lowered intermediate representation.

use core::marker::PhantomData;

use alloc::collections::btree_map::BTreeMap;
use alloc::collections::btree_set::BTreeSet;
use alloc::vec::Vec;

use crate::arch::arch;
use crate::assembler::allocator::Allocator;
use crate::assembler::assembler::Assembler;
use crate::jit::JITCompiler;
use crate::lowered::add::Add;
use crate::lowered::cmp::Cmp;
use crate::lowered::function::FunctionIndex;
use crate::lowered::instruction::Instruction;
use crate::lowered::instruction::LoweredInstruction;
use crate::lowered::jmp::Jmp;
use crate::lowered::operand::Immediate;
use crate::lowered::operand::Operand;
use crate::lowered::operand::VirtualRegister;
use crate::lowered::position::Position;
use crate::lowered::push::Push;
use crate::lowered::sub::Sub;
use crate::passes::pass::Pass;
use crate::passes::pass::PassError;
use crate::passes::pass::PassIdentifier;
use crate::passes::pass::PassTarget;
use crate::passes::patching::Insertion;
use crate::passes::patching::Patching;
use crate::passes::patching::Replacement;
use crate::passes::patching::Update;

/// Early simplication pass operating on lowered intermediate representation.
#[derive(Debug)]
pub struct PreSimplificationPass<Alloc: Allocator, Asm: Assembler<Alloc>> {
    patching: Patching,
    stale_virt_regs: BTreeMap<FunctionIndex, BTreeSet<VirtualRegister>>,
    allocator: PhantomData<Asm>,
    assembler: PhantomData<Alloc>,
}

impl<Alloc: Allocator, Asm: Assembler<Alloc>> PreSimplificationPass<Alloc, Asm> {
    /// Create a new instance of [`PreSimplificationPass`]
    pub fn new() -> Self {
        Self {
            patching: Patching::new(),
            stale_virt_regs: BTreeMap::new(),
            allocator: PhantomData,
            assembler: PhantomData,
        }
    }

    fn move_additional_params_to_stack(&mut self, jit: &mut JITCompiler<Alloc, Asm>) {
        let mut updated_lowered_functions = BTreeSet::new();
        while let Some(mut function) = jit.lowered_functions.pop_first() {
            if function.is_external() {
                updated_lowered_functions.insert(function);
                continue;
            }

            let function_idx = function.get_idx();
            for basic_block in function.basic_blocks_mut() {
                let basic_block_id = basic_block.get_id();
                for instruction in basic_block.instructions_mut() {
                    let instruction_idx = instruction.get_idx();
                    let position = Position::new(function_idx, basic_block_id, instruction_idx);

                    if let Instruction::Call(call) = instruction {
                        if call.get_parameters().len() <= arch::NUM_PARAM_REGS {
                            continue;
                        }
                        let num_stack_parameters =
                            call.get_parameters().len() - arch::NUM_PARAM_REGS;

                        // Align stack if necessary
                        if num_stack_parameters % 2 != 0 {
                            let instruction = Instruction::Sub(Sub::new(
                                Operand::Immediate(Immediate::Imm8(arch::WORD_SIZE as u8)),
                                Operand::PhysicalRegister(arch::INSTRUCTION_STACK_POINTER),
                            ));
                            let insertion = Insertion::new(position, instruction);
                            self.patching.add_update(Update::Insertion(insertion));
                        }

                        // Push paramter onto stack in reverse order
                        for parameter in call.get_parameters().skip(arch::NUM_PARAM_REGS).rev() {
                            let instruction = Instruction::Push(Push::new(parameter.clone()));
                            let insertion = Insertion::new(position, instruction);
                            self.patching.add_update(Update::Insertion(insertion));
                        }

                        // Clean up of stack
                        let instruction = Instruction::Add(Add::new(
                            Operand::Immediate(Immediate::Imm32(
                                (arch::WORD_SIZE * num_stack_parameters.next_multiple_of(2)) as u32,
                            )),
                            Operand::PhysicalRegister(arch::INSTRUCTION_STACK_POINTER),
                        ));
                        let insertion = Insertion::new(position + 1usize, instruction);
                        self.patching.add_update(Update::Insertion(insertion));

                        // Adjust number of arguments
                        let parameters: Vec<_> = call
                            .get_parameters()
                            .take(arch::NUM_PARAM_REGS)
                            .cloned()
                            .collect();
                        call.set_parameters(parameters.into_iter());
                    }
                }
            }

            // Re-add all functions
            let unique = updated_lowered_functions.insert(function);
            assert!(unique);
        }
        jit.lowered_functions = updated_lowered_functions;
    }

    fn simplify_jumps(&mut self, jit: &mut JITCompiler<Alloc, Asm>) {
        for function in jit.lowered_functions.iter() {
            if function.is_external() {
                continue;
            }

            let mut stale_virt_regs = BTreeSet::new();

            let function_idx = function.get_idx();
            let def_uses = jit.def_uses.get(&function.get_idx()).unwrap();
            for basic_block in function.basic_blocks() {
                let basic_block_id = basic_block.get_id();
                let mut instruction_iter = basic_block.instructions().peekable();
                while let Some(instruction) = instruction_iter.next() {
                    let instruction_idx = instruction.get_idx();
                    let position = Position::new(function_idx, basic_block_id, instruction_idx);

                    // Found cmp intruction
                    if let Instruction::Cmp(cmp) = instruction {
                        // Found a following jmp instruction
                        if let Some(Instruction::Jmp(jmp)) = instruction_iter.peek() {
                            let next_instruction_idx = jmp.get_idx();
                            let next_position =
                                Position::new(function_idx, basic_block_id, next_instruction_idx);

                            // Found cmp instruction with destination operand
                            if let Some(Operand::VirtualRegister(dst)) = cmp.get_dst() {
                                let mut uses = def_uses.get_uses(dst);
                                // Found cmp instruction with destination operand and uses
                                if let Some(next_use) = uses.next() {
                                    // Found exclusive cmp/jmp pair
                                    if *next_use == next_position && uses.next() == None {
                                        // Replace cmp instruction
                                        let updated_cmp = Instruction::Cmp(Cmp::new(
                                            cmp.get_left_src().clone(),
                                            cmp.get_right_src().clone(),
                                            None,
                                            *cmp.get_predicate(),
                                        ));
                                        self.patching.add_update(Update::Replacement(
                                            Replacement::new(position, updated_cmp),
                                        ));

                                        // Replace jmp instruction
                                        let updated_jmp = Instruction::Jmp(Jmp::new_conditional(
                                            jmp.get_target().clone(),
                                            None,
                                            *cmp.get_predicate(),
                                        ));
                                        self.patching.add_update(Update::Replacement(
                                            Replacement::new(next_position, updated_jmp),
                                        ));

                                        stale_virt_regs.insert(dst.clone());
                                    }
                                }
                            }
                        }
                    }
                }
            }

            self.stale_virt_regs
                .insert(function.get_idx(), stale_virt_regs);
        }
    }

    fn cleanup_stale_virt_regs(&self, jit: &mut JITCompiler<Alloc, Asm>) {
        let mut updated_lowered_functions = BTreeSet::new();
        while let Some(mut function) = jit.lowered_functions.pop_first() {
            if function.is_external() {
                updated_lowered_functions.insert(function);
                continue;
            }

            let stale_virt_regs = self.stale_virt_regs.get(&function.get_idx()).unwrap();
            for stale_virt_reg in stale_virt_regs {
                function.free_virtual_register(stale_virt_reg);
            }

            // Re-add all functions
            let unique = updated_lowered_functions.insert(function);
            assert!(unique);
        }
        jit.lowered_functions = updated_lowered_functions;
    }
}

impl<Alloc: Allocator, Asm: Assembler<Alloc>> Pass<Alloc, Asm>
    for PreSimplificationPass<Alloc, Asm>
{
    fn pass_identifiers(&self) -> &[crate::passes::pass::PassIdentifier] {
        &[PassIdentifier::PreSimplification]
    }

    fn required_passes(&self) -> &[crate::passes::pass::PassIdentifier] {
        &[PassIdentifier::Lowering, PassIdentifier::DefUses]
    }

    fn invalidated_passes(&self) -> &[crate::passes::pass::PassIdentifier] {
        &[PassIdentifier::DefUses]
    }

    fn run_pass(
        &mut self,
        target: PassTarget,
        jit: &mut JITCompiler<Alloc, Asm>,
    ) -> Result<PassTarget, PassError> {
        let _ = target;

        log::info!("Running {}", PassIdentifier::PreSimplification);

        log::debug!("Move additional parameters to the stack");
        self.move_additional_params_to_stack(jit);

        log::debug!("Simplify jumps");
        self.simplify_jumps(jit);

        log::debug!("Apply prior updates");
        self.patching.apply_updates(jit);

        log::debug!("Remove now unused virtual registers");
        self.cleanup_stale_virt_regs(jit);

        Ok(target)
    }
}
