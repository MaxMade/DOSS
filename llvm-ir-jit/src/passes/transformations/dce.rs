//! Transformation pass to eliminate dead code

use alloc::collections::BTreeSet;
use alloc::vec::Vec;

use crate::compiler::compiler::Compiler;
use crate::compiler::compiler::CompilerState;
use crate::compiler::symbol::SymbolID;

use crate::lowered::basic_block::BasicBlockID;
use crate::passes::pass::Pass;
use crate::passes::pass::PassError;
use crate::passes::pass::PassIdentifier;

/// Lower LLVM IR to low-level x86_64 intermediate representation.
#[derive(Debug)]
pub struct DCEPass {}

impl DCEPass {
    /// Generate a new [`DCEPass`] instance.
    pub fn new() -> Self {
        Self {}
    }
}

impl Pass for DCEPass {
    fn pass_identifiers(&self) -> &[PassIdentifier] {
        &[PassIdentifier::DCE]
    }

    fn required_passes(&self) -> &[PassIdentifier] {
        &[PassIdentifier::CFG]
    }

    fn invalidated_passes(&self) -> &[PassIdentifier] {
        &[PassIdentifier::CFG]
    }

    fn cleanup_state(&self, _: &mut CompilerState) {
        // Nothing to do here!
    }

    fn invalidate_state(&self, state: &mut CompilerState) {
        let _ = state.invalidate_cfg();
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

        log::debug!(
            "Running {} pass on function '{}'",
            PassIdentifier::DCE,
            function.identifier()
        );

        // Get control-flow graph
        let cfg = compiler_state.cfg();

        // Iterate over every basic block of function
        let mut dead_basic_block_ids = BTreeSet::new();
        for basic_block in function.regular_basic_blocks() {
            let mut reached_basic_blocks = BTreeSet::new();

            // Add first basic block to working list
            let mut working_list = Vec::new();
            working_list.push(basic_block.get_id());
            reached_basic_blocks.insert(basic_block.get_id());

            // Iterate till fixed point is reached
            while let Some(next) = working_list.pop() {
                // TODO: Optimize fixed point algorithm using already gathered information
                // about dead basic blocks

                // Update reached basic blocks and add predecessor(s) to working list if necessary
                for predecessor in cfg.get_predecessors(next) {
                    if reached_basic_blocks.insert(*predecessor) {
                        working_list.push(*predecessor);
                    }
                }
            }

            // Check if reached basic blocks contains entry basic block
            if !reached_basic_blocks.contains(&BasicBlockID::ENTRY) {
                // If not, mark all basic blocks as dead
                dead_basic_block_ids.extend(reached_basic_blocks.into_iter());
            }
        }

        // Remove all dead basic blocks
        for basic_block_id in dead_basic_block_ids {
            log::trace!("Removing {}", basic_block_id);
            function.remove_basic_block(basic_block_id);
        }

        // Re-add function
        compiler_state.set_lowered_function(function);

        Ok(target)
    }
}
