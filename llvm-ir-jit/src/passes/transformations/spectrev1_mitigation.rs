//! SpectreV1 Mitigation pass.

use alloc::collections::btree_set::BTreeSet;

use crate::compiler::compiler::{Compiler, CompilerState};
use crate::compiler::symbol::SymbolID;
use crate::passes::analysis::cfg::CFG;
use crate::passes::pass::{Pass, PassError, PassIdentifier};
use crate::passes::transformations::code_generation::LabelMapping;

use crate::lowered::function::Function as LirFunction;

use crate::assembly::function::Function as AsmFunction;
use crate::assembly::instruction::{AssemblyInstruction, Instruction as AsmInstruction};
use crate::assembly::lfence::LFence as AsmLFence;
use crate::assembly::operand::{Label as AsmLabel, Operand as AsmOperand};

struct State {
    speculative_targets: BTreeSet<AsmLabel>,
}

impl State {
    fn preprocess_cfg(
        &mut self,
        lir_function: &LirFunction,
        lir_cfg: &CFG,
        label_mappings: &LabelMapping,
    ) {
        lir_cfg.for_sucessors(|_, lir_successors| {
            // Check for mutiple targets => conditional jump
            if lir_successors.len() >= 2 {
                for lir_successor in lir_successors {
                    let lir_basic_block = lir_function.basic_block_by_id(*lir_successor);
                    let lir_label = lir_basic_block.label();
                    if let Some(asm_label) = label_mappings.lir_to_asm(lir_label) {
                        log::trace!(
                            "Identified  potential speculative target: \"{}\"",
                            asm_label
                        );
                        self.speculative_targets.insert(*asm_label);
                    }
                }
            }
        });
    }

    fn process_assembly(&mut self, asm_function: &AsmFunction) {
        let mut asm_basic_blocks = asm_function.basic_blocks().iter().peekable();
        while let Some(asm_basic_block) = asm_basic_blocks.next() {
            let asm_jmp = match asm_basic_block.instructions().last() {
                Some(AsmInstruction::Jmp(asm_jmp)) => asm_jmp,
                _ => {
                    // Nothing to do here!
                    continue;
                }
            };

            if asm_jmp.get_condition().is_none() {
                // Nothing to do here!
                continue;
            }

            // Add target for taken branch
            match asm_jmp.get_src() {
                Some(AsmOperand::Label(asm_label)) => {
                    log::trace!(
                        "Identified  potential speculative target: \"{}\"",
                        asm_label
                    );
                    self.speculative_targets.insert(*asm_label);
                }
                _ => {
                    // Nothing to do here!
                    continue;
                }
            };

            // Add target for not-taken branch
            if let Some(asm_next_basic_block) = asm_basic_blocks.peek() {
                let asm_label = match asm_next_basic_block.instructions().first() {
                    Some(AsmInstruction::Label(asm_label)) => asm_label,
                    _ => {
                        // Nothing to do here!
                        continue;
                    }
                };
                log::trace!(
                    "Identified  potential speculative target: \"{}\"",
                    asm_label
                );
                self.speculative_targets.insert(*asm_label);
            }
        }
    }

    fn insert_lfences(&self, asm_function: &mut AsmFunction) {
        for asm_basic_block in asm_function.basic_blocks_mut().iter_mut() {
            let asm_label = match asm_basic_block.instructions().first() {
                Some(AsmInstruction::Label(asm_label)) => asm_label,
                _ => {
                    // Nothing to do here!
                    continue;
                }
            };

            if self.speculative_targets.contains(asm_label) {
                asm_basic_block.insert_instruction(1, AsmInstruction::LFence(AsmLFence::new()));
            }
        }
    }
}

/// SpectreV1 Mitigation pass
#[derive(Debug)]
pub struct SpectreV1MitigationPass {}

impl SpectreV1MitigationPass {
    /// Create a new [`SpectreV1MitigationPass`].
    pub const fn new() -> Self {
        Self {}
    }
}

impl Pass for SpectreV1MitigationPass {
    fn pass_identifiers(&self) -> &[crate::passes::pass::PassIdentifier] {
        &[PassIdentifier::SpectreV1Mitigation]
    }

    fn required_passes(&self) -> &[crate::passes::pass::PassIdentifier] {
        &[
            PassIdentifier::Lowering,
            PassIdentifier::CFG,
            PassIdentifier::CodeGeneration,
        ]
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
        // Check if option is active
        if !compiler_state.is_spectrev1_mitigation_enabled() {
            return Ok(target);
        }

        // Find function associated with target
        let symbol = compiler.symbols.get_by_id(target);

        // Early Out: do not perform any analysis on external functions
        if symbol.external() {
            return Ok(target);
        }

        let mut asm_function = compiler_state.take_assembly_function();
        let label_mapping = compiler_state.label_mappings();
        let lir_cfg = compiler_state.cfg();
        let lir_function = compiler_state.lowered_function();

        log::debug!(
            "Running {} pass on function '{}'",
            PassIdentifier::SpectreV1Mitigation,
            asm_function.identifier()
        );

        let mut state = State {
            speculative_targets: BTreeSet::new(),
        };

        // Preprocess CFG
        state.preprocess_cfg(lir_function, lir_cfg, label_mapping);

        // Process assembly
        state.process_assembly(&asm_function);

        // Insert lfences
        state.insert_lfences(&mut asm_function);

        // Re-add function
        compiler_state.set_assembly_function(asm_function);

        Ok(target)
    }
}
