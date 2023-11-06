//! Resolve global variables.

use crate::bitcode;
use crate::bitcode::reference::Reference;
use crate::bitcode::section_name::SectionNameRef;

use crate::internal_bitcode::blocks::section_name::SectionNameInternalRef;
use crate::resolve::resolver::BitcodeResolver;

use crate::resolve::resolver::LookupWrapper;

impl BitcodeResolver {
    pub(in crate::resolve) fn create_and_resolve_section_name(
        &mut self,
        internal_reference: SectionNameInternalRef,
    ) -> SectionNameRef {
        log::trace!(
            "Resolving {} (@{:p})",
            internal_reference,
            internal_reference.as_ptr()
        );
        if let Some(reference) = self
            .section_names
            .get(&LookupWrapper::new(internal_reference.clone()))
        {
            return reference.clone();
        }

        let reference = Reference::new(bitcode::section_name::SectionName {
            name: internal_reference.as_ref().name.clone(),
        });

        let previous = self.section_names.insert(
            LookupWrapper::new(internal_reference.clone()),
            reference.clone(),
        );
        assert!(previous.is_none());

        return reference;
    }
}
