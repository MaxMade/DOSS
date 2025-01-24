//! Transformation pass to eliminate dead code

use core::marker::PhantomData;

use alloc::collections::BTreeSet;
use alloc::vec::Vec;

use crate::assembler::allocator::Allocator;
use crate::assembler::assembler::Assembler;
use crate::compiler::compiler::Compiler;
use crate::lowered::basic_block::BasicBlockID;
use crate::passes::pass::Pass;
use crate::passes::pass::PassError;
use crate::passes::pass::PassIdentifier;
use crate::passes::pass::PassTarget;

/// Lower LLVM IR to low-level x86_64 intermediate representation.
#[derive(Debug)]
pub struct DCEPass<Alloc: Allocator, Asm: Assembler<Alloc>> {
    allocator: PhantomData<Alloc>,
    assembler: PhantomData<Asm>,
}

impl<Alloc: Allocator, Asm: Assembler<Alloc>> DCEPass<Alloc, Asm> {
    /// Generate a new [`DCEPass`] instance.
    pub fn new() -> Self {
        Self {
            allocator: PhantomData,
            assembler: PhantomData,
        }
    }
}

impl<Alloc: Allocator, Asm: Assembler<Alloc>> Pass<Alloc, Asm> for DCEPass<Alloc, Asm> {
    fn pass_identifiers(&self) -> &[PassIdentifier] {
        &[PassIdentifier::DCE]
    }

    fn required_passes(&self) -> &[PassIdentifier] {
        &[PassIdentifier::CFG]
    }

    fn invalidated_passes(&self) -> &[PassIdentifier] {
        &[PassIdentifier::CFG]
    }

    fn run_pass(
        &mut self,
        target: PassTarget,
        jit: &mut Compiler<Alloc, Asm>,
    ) -> Result<PassTarget, PassError> {
        // Find function associated with target
        let function_idx = match &target {
            PassTarget::Lowered(function_idx) => function_idx,
            _ => panic!(
                "Unexpected target \"{}\" for {} pass",
                target,
                PassIdentifier::DCE
            ),
        };
        let mut function = jit.lowered_functions.take(function_idx).unwrap();

        // Early Out: do not perform any analysis on external functions
        if function.is_external() {
            jit.lowered_functions.insert(function);
            return Ok(target);
        }

        log::debug!(
            "Running {} pass on function '{}'",
            PassIdentifier::DCE,
            function.identifier()
        );

        // Get control-flow graph
        let cfg = jit.cfgs.get(&function_idx).unwrap();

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
        let unique = jit.lowered_functions.insert(function);
        assert!(unique);

        Ok(target)
    }
}
