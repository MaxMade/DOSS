//! Resolve global variables.

use crate::bitcode;
use crate::bitcode::global_variable::GlobalVariableRef;
use crate::bitcode::reference::Reference;

use crate::internal_bitcode::blocks::global_variable::GlobalVariableInternalRef;
use crate::resolve::resolver::BitcodeResolver;

use crate::resolve::resolver::LookupWrapper;

impl BitcodeResolver {
    pub(in crate::resolve) fn create_and_resolve_global_variable(
        &mut self,
        internal_reference: GlobalVariableInternalRef,
    ) -> GlobalVariableRef {
        let reference = Reference::new(bitcode::global_variable::GlobalVariable {
            identifier: internal_reference.as_ref().identifier.clone(),
            ty: self.resolve_type(internal_reference.as_ref().ty.clone()),
            initializer: todo!("TODO: Initialize GlobalVariable::initializer"),
            explicit_ty: self.resolve_type(internal_reference.as_ref().explicit_ty),
            alignment: internal_reference.as_ref().alignment,
            linkage: internal_reference.as_ref().linkage,
            constant: internal_reference.as_ref().constant,
            visibility: internal_reference.as_ref().visibility.clone(),
            threadlocal: internal_reference.as_ref().threadlocal,
            unnamed_addr: internal_reference.as_ref().unnamed_addr,
            externally_initialized: internal_reference.as_ref().externally_initialized,
            dll_storage_class: internal_reference.as_ref().dll_storage_class,
            comdat_id: internal_reference.as_ref().comdat_id,
            preemption_specifier: internal_reference.as_ref().preemption_specifier,
            section_name: internal_reference
                .as_ref()
                .section_name
                .map(|section_name| self.resolve_section_name(section_name)),
        });

        let previous = self.global_variables.insert(
            LookupWrapper::new(internal_reference.clone()),
            reference.clone(),
        );
        assert!(previous.is_none());

        return reference;
    }
}
