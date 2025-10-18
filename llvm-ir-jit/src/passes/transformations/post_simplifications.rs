//! Late simplication pass operating on assembly code.

use crate::assembly::condition::Condition;
use crate::assembly::function::Function;
use crate::assembly::instruction::AssemblyInstruction;
use crate::assembly::instruction::Instruction;
use crate::assembly::jmp::Jmp;
use crate::assembly::nop::Nop;
use crate::assembly::operand::Operand;
use crate::compiler::compiler::Compiler;
use crate::compiler::compiler::CompilerState;
use crate::compiler::symbol::SymbolID;

use crate::passes::pass::Pass;
use crate::passes::pass::PassError;
use crate::passes::pass::PassIdentifier;

/// Late simplication pass operating on assembly code.
#[derive(Debug)]
pub struct PostSimplificationPass {}

impl PostSimplificationPass {
    /// Create a new instance of [`PostSimplificationPass`]
    pub fn new() -> Self {
        Self {}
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

    fn chain_jumps(&self, function: &mut Function) {
        // Implement jmp thread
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

    fn eliminate_unconditional_jumps(&self, function: &mut Function) {
        let mut basic_blocks = function.basic_blocks_mut().iter_mut().peekable();
        while let Some(curr_basic_block) = basic_blocks.next() {
            let next_basic_block = match basic_blocks.peek() {
                Some(next_basic_block) => next_basic_block,
                _ => continue,
            };

            let jmp = match curr_basic_block.instructions().last() {
                Some(Instruction::Jmp(jmp)) => jmp,
                _ => continue,
            };

            if jmp.get_condition().is_some() {
                continue;
            }

            let next_label = match next_basic_block.instructions().first() {
                Some(Instruction::Label(next_label)) => next_label,
                _ => continue,
            };

            if !matches!(jmp.get_src(), Some(Operand::Label(label)) if label == next_label) {
                continue;
            }

            log::trace!("Optimize flow of control! Remove {}", jmp,);
            curr_basic_block.remove_instruction(curr_basic_block.instructions().len() - 1);
        }
    }

    fn eliminate_conditional_jumps(&self, function: &mut Function) {
        let basic_blocks = function.basic_blocks_mut();
        let num_basic_blocks = basic_blocks.len();

        for idx in 0..num_basic_blocks {
            // Sanity check
            if idx + 2 >= num_basic_blocks {
                continue;
            }

            let basic_block = &basic_blocks[idx];
            let next_basic_block = &basic_blocks[idx + 1];
            let next_next_basic_block = &basic_blocks[idx + 2];

            let (condition, conditional_jmp, conditional_label) =
                match basic_block.instructions().last() {
                    Some(Instruction::Jmp(jmp)) => {
                        let condition = match jmp.get_condition() {
                            Some(condition) => condition,
                            None => continue,
                        };

                        let label = match jmp.get_src() {
                            Some(Operand::Label(label)) => label,
                            _ => continue,
                        };

                        (condition, jmp, label)
                    }
                    _ => continue,
                };

            let (unconditional_jmp, uncondtional_label) = match next_basic_block.instructions() {
                [Instruction::Label(_), Instruction::Jmp(jmp)] => {
                    if let Some(Operand::Label(label)) = jmp.get_src() {
                        (jmp, label)
                    } else {
                        continue;
                    }
                }
                _ => continue,
            };

            let label = match next_next_basic_block.instructions().first() {
                Some(Instruction::Label(label)) => label,
                _ => continue,
            };

            if conditional_label != label {
                continue;
            }

            let new_conditional_jmp = Jmp::new(
                Operand::Label(*uncondtional_label),
                Some(Condition::invert(condition)),
            );
            log::trace!(
                "Optimize flow of control! Before: {} - After: {}",
                conditional_jmp,
                new_conditional_jmp
            );

            let new_unconditional_jmp = Nop::new();
            log::trace!(
                "Optimize flow of control! Before: {} - After: {}",
                unconditional_jmp,
                new_unconditional_jmp
            );

            basic_blocks[idx].replace_instruction(
                basic_blocks[idx].instructions().len() - 1,
                Instruction::Jmp(new_conditional_jmp),
            );

            basic_blocks[idx + 1].replace_instruction(
                basic_blocks[idx + 1].instructions().len() - 1,
                Instruction::Nop(new_unconditional_jmp),
            );
        }
    }
}

impl Pass for PostSimplificationPass {
    fn pass_identifiers(&self) -> &[crate::passes::pass::PassIdentifier] {
        &[PassIdentifier::PostSimplification]
    }

    fn required_passes(&self) -> &[crate::passes::pass::PassIdentifier] {
        &[PassIdentifier::CodeGeneration]
    }

    fn invalidated_passes(&self) -> &[crate::passes::pass::PassIdentifier] {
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

        let mut function = compiler_state.take_assembly_function();

        log::debug!(
            "Running {} pass on function '{}'",
            PassIdentifier::PostSimplification,
            function.identifier()
        );

        log::trace!("Eliminate redundant loads/stores");
        self.eliminate_redundant_loads_stores(&mut function);

        log::trace!("Optimize flow of control");
        self.eliminate_conditional_jumps(&mut function);
        self.eliminate_unconditional_jumps(&mut function);
        self.chain_jumps(&mut function);

        // Re-add function
        compiler_state.set_assembly_function(function);

        Ok(target)
    }
}
