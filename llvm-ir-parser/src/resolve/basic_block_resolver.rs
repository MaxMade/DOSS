//! Resolve basic blocks.

use crate::bitcode;
use crate::bitcode::basic_block::BasicBlockRef;
use crate::bitcode::reference::Reference;

use crate::internal_bitcode::basic_block::BasicBlockInternalRef;
use crate::internal_bitcode::bitcode::Bitcode as InternalBitcode;
use crate::resolve::resolver::BitcodeResolver;

use crate::resolve::resolver::LookupWrapper;

impl BitcodeResolver {
    pub(in crate::resolve) fn create_and_resolve_basic_blocks(
        &mut self,
        internal_bitcode: &InternalBitcode,
        internal_reference: BasicBlockInternalRef,
    ) -> BasicBlockRef {
        log::trace!(
            "Resolving {} (@{:p})",
            internal_reference,
            internal_reference.as_ptr()
        );
        if let Some(reference) = self
            .basic_blocks
            .get(&LookupWrapper::new(internal_reference.clone()))
        {
            return reference.clone();
        }

        let reference = Reference::new(bitcode::basic_block::BasicBlock {
            id: internal_reference.as_ref().id.clone(),
            instructions: internal_reference
                .as_ref()
                .instructions
                .iter()
                .cloned()
                .map(|instruction| self.resolve_instruction(internal_bitcode, instruction))
                .collect(),
            predecessors: internal_reference.as_ref().predecessors.clone(),
            successors: internal_reference.as_ref().successors.clone(),
        });

        let previous = self.basic_blocks.insert(
            LookupWrapper::new(internal_reference.clone()),
            reference.clone(),
        );
        assert!(previous.is_none());

        return reference;
    }
}
