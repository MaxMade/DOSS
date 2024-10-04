//! Early simplication pass operating on lowered intermediate representation.

use core::marker::PhantomData;

use alloc::vec::Vec;

use crate::arch::arch;
use crate::assembler::allocator::Allocator;
use crate::assembler::assembler::Assembler;
use crate::instructions::add::Add;
use crate::instructions::instruction::Instruction;
use crate::instructions::instruction::LoweredInstruction;
use crate::instructions::operand::Immediate;
use crate::instructions::operand::Operand;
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

/// Early simplication pass operating on lowered intermediate representation.
#[derive(Debug)]
pub struct PreSimplificationPass<Alloc: Allocator, Asm: Assembler<Alloc>> {
    patching: Patching,
    allocaotor: PhantomData<Asm>,
    assembler: PhantomData<Alloc>,
}

impl<Alloc: Allocator, Asm: Assembler<Alloc>> PreSimplificationPass<Alloc, Asm> {
    /// Create a new instance of [`PreSimplificationPass`]
    pub fn new() -> Self {
        Self {
            patching: Patching::new(),
            allocaotor: PhantomData,
            assembler: PhantomData,
        }
    }

    fn move_additional_params_to_stack(&mut self, jit: &mut JITCompiler<Alloc, Asm>) {
        for function in jit.lowered_functions.iter_mut() {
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
                            Operand::Immediate(Immediate::Imm8(
                                (arch::WORD_SIZE * num_stack_parameters.next_multiple_of(2)) as u8,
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
        }
    }
}

impl<Alloc: Allocator, Asm: Assembler<Alloc>> Pass<Alloc, Asm>
    for PreSimplificationPass<Alloc, Asm>
{
    fn pass_identifiers(&self) -> &[crate::passes::pass::PassIdentifier] {
        &[PassIdentifier::PreSimplification]
    }

    fn required_passes(&self) -> &[crate::passes::pass::PassIdentifier] {
        &[PassIdentifier::Lowering]
    }

    fn invalidated_passes(&self) -> &[crate::passes::pass::PassIdentifier] {
        &[]
    }

    fn run_pass(&mut self, jit: &mut JITCompiler<Alloc, Asm>) -> Result<(), PassError> {
        log::debug!("Apply early simplifications to lowered intermediate representation");
        self.move_additional_params_to_stack(jit);

        log::debug!("Move addtional parameters onto stack");
        self.move_additional_params_to_stack(jit);

        log::debug!("Apply updates to finialize pre-simplification pass");
        self.patching.apply_updates(jit);

        Ok(())
    }
}
