//! Resolve local variables.

use crate::bitcode;
use crate::bitcode::local_variable::LocalVariableRef;
use crate::bitcode::reference::Reference;

use crate::internal_bitcode::local_variable::LocalVariableInternalRef;
use crate::resolve::resolver::BitcodeResolver;

use crate::resolve::resolver::LookupWrapper;

impl BitcodeResolver {
    pub(in crate::resolve) fn create_and_resolve_local_variable(
        &mut self,
        internal_reference: LocalVariableInternalRef,
    ) -> LocalVariableRef {
        log::trace!(
            "Resolving {} (@{:p})",
            internal_reference,
            internal_reference.as_ptr()
        );
        if let Some(reference) = self
            .local_variables
            .get(&LookupWrapper::new(internal_reference.clone()))
        {
            return reference.clone();
        }

        let reference = Reference::new(bitcode::local_variable::LocalVariable {
            identifier: internal_reference.as_ref().identifier.clone(),
            ty: self.resolve_type(internal_reference.as_ref().ty.clone()),
            attributes: internal_reference
                .as_ref()
                .attributes
                .iter()
                .map(|internal_attribute| self.resolve_attribute(internal_attribute))
                .collect(),
        });

        let previous = self.local_variables.insert(
            LookupWrapper::new(internal_reference.clone()),
            reference.clone(),
        );
        assert!(previous.is_none());

        return reference;
    }
}
