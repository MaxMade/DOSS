//! Late simplication pass operating on assembly code.

use core::marker::PhantomData;

use crate::assembler::allocator::Allocator;
use crate::assembler::assembler::Assembler;
use crate::assembly::function::Function;
use crate::assembly::instruction::AssemblyInstruction;
use crate::assembly::instruction::Instruction;
use crate::assembly::jmp::Jmp;
use crate::assembly::operand::Operand;
use crate::compiler::compiler::Compiler;
use crate::passes::pass::Pass;
use crate::passes::pass::PassError;
use crate::passes::pass::PassIdentifier;
use crate::passes::pass::PassTarget;

/// Late simplication pass operating on assembly code.
#[derive(Debug)]
pub struct PostSimplificationPass<Alloc: Allocator, Asm: Assembler<Alloc>> {
    allocator: PhantomData<Asm>,
    assembler: PhantomData<Alloc>,
}

impl<Alloc: Allocator, Asm: Assembler<Alloc>> PostSimplificationPass<Alloc, Asm> {
    /// Create a new instance of [`PostSimplificationPass`]
    pub fn new() -> Self {
        Self {
            allocator: PhantomData,
            assembler: PhantomData,
        }
    }

    fn eliminate_redundant_loads_stores(&self, function: &mut Function) {
        for basic_block in function.basic_blocks_mut() {
            let mut idx = 0;
            loop {
                let mut matching = false;
                match basic_block.instructions().get(idx) {
                    Some(curr) => match basic_block.instructions().get(idx + 1) {
                        Some(next) => {
                            if let (Instruction::Mov(curr), Instruction::Mov(next)) = (curr, next) {
                                if curr.get_src() == next.get_dst() {
                                    if curr.get_dst() == next.get_src() {
                                        matching = true;
                                    }
                                }
                            }
                        }
                        None => break,
                    },
                    None => break,
                }

                if matching {
                    log::trace!(
                        "Remove redundant loads/stores sequence: {}; {}",
                        basic_block.instructions()[idx],
                        basic_block.instructions()[idx + 1]
                    );
                    basic_block.remove_instruction(idx + 1);
                } else {
                    idx += 1;
                }
            }
        }
    }

    fn optimize_flow_of_control(&self, function: &mut Function) {
        let num_basic_blocks = function.basic_blocks().len();
        for idx in 0..num_basic_blocks {
            let mut label = None;
            let basic_block = &function.basic_blocks()[idx];
            if let Some(Instruction::Jmp(jmp)) = basic_block.instructions().last() {
                if let Some(Operand::Label(target_label)) = jmp.get_src() {
                    let mut target_label = *target_label;
                    let max_depth = 8;
                    for _ in 0..max_depth {
                        let target_basic_block = function
                            .basic_blocks()
                            .iter()
                            .find(|basic_block| {
                                matches!(basic_block.instructions().first(),
                                    Some(Instruction::Label(label)) if *label == target_label)
                            })
                            .unwrap();

                        if let Some(Instruction::Jmp(next_jmp)) =
                            target_basic_block.instructions().get(1)
                        {
                            if next_jmp.get_condition().is_none() {
                                if let Some(Operand::Label(next_target_label)) = next_jmp.get_src()
                                {
                                    label = Some(*next_target_label);
                                    target_label = *next_target_label;
                                    continue;
                                }
                            }
                        }
                        break;
                    }
                }
            }
            if let Some(label) = label {
                let basic_block = &mut function.basic_blocks_mut()[idx];
                match basic_block.instructions_mut().last_mut() {
                    Some(Instruction::Jmp(jmp)) => {
                        let prefix = jmp.get_prefix().clone();
                        let condition = jmp.get_condition().clone();
                        let debug_loc = jmp.get_debug_loc().cloned();
                        let mut updated_jmp = match prefix {
                            Some(prefix) => {
                                Jmp::new_with_prefix(Operand::Label(label), condition, prefix)
                            }
                            None => Jmp::new(Operand::Label(label), condition),
                        };
                        updated_jmp.set_debug_loc(debug_loc);
                        log::trace!(
                            "Optimize flow of control! Before: {} - After: {}",
                            jmp,
                            updated_jmp
                        );
                        *jmp = updated_jmp;
                    }
                    _ => panic!(),
                }
            }
        }
    }
}

impl<Alloc: Allocator, Asm: Assembler<Alloc>> Pass<Alloc, Asm>
    for PostSimplificationPass<Alloc, Asm>
{
    fn pass_identifiers(&self) -> &[crate::passes::pass::PassIdentifier] {
        &[PassIdentifier::PostSimplification]
    }

    fn required_passes(&self) -> &[crate::passes::pass::PassIdentifier] {
        &[PassIdentifier::CodeGeneration]
    }

    fn invalidated_passes(&self) -> &[crate::passes::pass::PassIdentifier] {
        &[]
    }

    fn run_pass(
        &mut self,
        target: PassTarget,
        jit: &mut Compiler<Alloc, Asm>,
    ) -> Result<PassTarget, PassError> {
        // Find function associated with target
        let symbol_id = match &target {
            PassTarget::Assembly(symbol_id) => symbol_id,
            _ => panic!(
                "Unexpected target \"{}\" for {} pass",
                target,
                PassIdentifier::DCE
            ),
        };
        let mut function = jit.assembly_functions.take(symbol_id).unwrap();

        if function.is_external() {
            jit.assembly_functions.insert(function);
            return Ok(target);
        }

        log::trace!("Eliminate redundant loads/stores");
        self.eliminate_redundant_loads_stores(&mut function);

        log::trace!("Optimize flow of control");
        self.optimize_flow_of_control(&mut function);

        // Re-add function
        let unique = jit.assembly_functions.insert(function);
        assert!(unique);

        Ok(target)
    }
}
