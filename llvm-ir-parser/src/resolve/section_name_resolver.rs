//! Resolve global variables.

use crate::bitcode;
use crate::bitcode::reference::Reference;
use crate::bitcode::section_name::SectionNameRef;

use crate::internal_bitcode::bitcode::Bitcode as InternalBitcode;
use crate::internal_bitcode::blocks::section_name::SectionNameIndex;
use crate::resolve::resolver::BitcodeResolver;

impl BitcodeResolver {
    pub(in crate::resolve) fn create_and_resolve_section_name(
        &mut self,
        internal_bitcode: &InternalBitcode,
        index: SectionNameIndex,
    ) -> SectionNameRef {
        log::trace!("Resolving {}", index,);

        // Fast path: use cached result
        if let Some(reference) = self.section_names.get(&index) {
            return reference.clone();
        }

        // Slow path: resolve new entry
        let section_name = internal_bitcode.section_names.get(index);
        let reference = Reference::new(bitcode::section_name::SectionName {
            name: section_name.name.clone(),
        });

        let previous = self.section_names.insert(index, reference.clone());
        assert!(previous.is_none());

        return reference;
    }
}
