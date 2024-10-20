//! Late simplication pass operating on assembly code.

use core::marker::PhantomData;

use alloc::collections::btree_set::BTreeSet;

use crate::assembler::allocator::Allocator;
use crate::assembler::assembler::Assembler;
use crate::assembly::instruction::AssemblyInstruction;
use crate::assembly::instruction::Instruction;
use crate::jit::JITCompiler;
use crate::passes::pass::Pass;
use crate::passes::pass::PassError;
use crate::passes::pass::PassIdentifier;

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

    fn eliminate_redundant_loads_stores(&self, jit: &mut JITCompiler<Alloc, Asm>) {
        let mut assembly_functions = BTreeSet::new();
        while let Some(mut function) = jit.assembly_functions.pop_first() {
            for basic_block in function.basic_blocks_mut() {
                let mut idx = 0;
                loop {
                    let mut matching = false;
                    match basic_block.instructions().get(idx) {
                        Some(curr) => match basic_block.instructions().get(idx + 1) {
                            Some(next) => {
                                if let (Instruction::Mov(curr), Instruction::Mov(next)) =
                                    (curr, next)
                                {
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
            assembly_functions.insert(function);
        }
        jit.assembly_functions = assembly_functions;
    }
}

impl<Alloc: Allocator, Asm: Assembler<Alloc>> Pass<Alloc, Asm>
    for PostSimplificationPass<Alloc, Asm>
{
    fn pass_identifiers(&self) -> &[crate::passes::pass::PassIdentifier] {
        &[PassIdentifier::PostSimplification]
    }

    fn required_passes(&self) -> &[crate::passes::pass::PassIdentifier] {
        &[PassIdentifier::AsmGeneration]
    }

    fn invalidated_passes(&self) -> &[crate::passes::pass::PassIdentifier] {
        &[]
    }

    fn run_pass(&mut self, jit: &mut JITCompiler<Alloc, Asm>) -> Result<(), PassError> {
        log::info!("Running {}", PassIdentifier::PostSimplification);

        log::debug!("Eliminate redundant loads/stores");
        self.eliminate_redundant_loads_stores(jit);

        Ok(())
    }
}
