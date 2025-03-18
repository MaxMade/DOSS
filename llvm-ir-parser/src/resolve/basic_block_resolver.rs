//! Resolve basic blocks.

use crate::bitcode;
use crate::bitcode::basic_block::BasicBlockRef;
use crate::bitcode::reference::Reference;

use crate::internal_bitcode::basic_block::BasicBlock as InternalBasicBlock;
use crate::internal_bitcode::bitcode::Bitcode as InternalBitcode;
use crate::resolve::resolver::BitcodeResolver;

impl BitcodeResolver {
    pub(in crate::resolve) fn create_and_resolve_basic_blocks(
        &mut self,
        internal_bitcode: &InternalBitcode,
        internal_reference: &InternalBasicBlock,
    ) -> BasicBlockRef {
        log::trace!("Resolving {}", internal_reference,);
        let reference = Reference::new(bitcode::basic_block::BasicBlock {
            id: internal_reference.id.clone(),
            instructions: internal_reference
                .instructions
                .iter()
                .cloned()
                .map(|instruction| self.resolve_instruction(internal_bitcode, instruction))
                .collect(),
            predecessors: internal_reference.predecessors.clone(),
            successors: internal_reference.successors.clone(),
        });

        return reference;
    }
}
