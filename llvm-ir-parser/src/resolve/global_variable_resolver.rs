//! Resolve global variables.

use crate::bitcode;
use crate::bitcode::global_variable::GlobalVariableRef;
use crate::bitcode::reference::Reference;

use crate::internal_bitcode::bitcode::Bitcode as InternalBitcode;
use crate::internal_bitcode::blocks::global_variable::GlobalVariableInternalRef;
use crate::resolve::resolver::BitcodeResolver;

use crate::resolve::resolver::LookupWrapper;

impl BitcodeResolver {
    pub(in crate::resolve) fn create_and_resolve_global_variable(
        &mut self,
        internal_bitcode: &InternalBitcode,
        internal_reference: GlobalVariableInternalRef,
    ) -> GlobalVariableRef {
        log::trace!(
            "Resolving {} (@{:p})",
            internal_reference,
            internal_reference.as_ptr()
        );
        if let Some(reference) = self
            .global_variables
            .get(&LookupWrapper::new(internal_reference.clone()))
        {
            return reference.clone();
        }

        let reference = Reference::new(bitcode::global_variable::GlobalVariable {
            identifier: internal_reference.as_ref().identifier.clone(),
            ty: self.resolve_type(internal_reference.as_ref().ty.clone()),
            initializer: internal_reference
                .as_ref()
                .initializer
                .clone()
                .map(|initializer| self.resolve_operand(internal_bitcode, initializer)),
            explicit_ty: self.resolve_type(internal_reference.as_ref().explicit_ty.clone()),
            alignment: internal_reference.as_ref().alignment.clone(),
            linkage: internal_reference.as_ref().linkage.clone(),
            constant: internal_reference.as_ref().constant,
            visibility: internal_reference.as_ref().visibility.clone(),
            threadlocal: internal_reference.as_ref().threadlocal.clone(),
            unnamed_addr: internal_reference.as_ref().unnamed_addr.clone(),
            externally_initialized: internal_reference.as_ref().externally_initialized.clone(),
            dll_storage_class: internal_reference.as_ref().dll_storage_class.clone(),
            comdat_id: internal_reference.as_ref().comdat_id,
            preemption_specifier: internal_reference.as_ref().preemption_specifier.clone(),
            section_name: internal_reference
                .as_ref()
                .section_name
                .clone()
                .map(|section_name| self.resolve_section_name(internal_bitcode, section_name)),
        });

        self.global_variables.insert(
            LookupWrapper::new(internal_reference.clone()),
            reference.clone(),
        );

        return reference;
    }
}
