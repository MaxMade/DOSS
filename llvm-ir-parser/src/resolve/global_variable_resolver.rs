//! Resolve global variables.

use crate::bitcode;
use crate::bitcode::global_variable::GlobalVariableRef;
use crate::bitcode::reference::Reference;

use crate::internal_bitcode::bitcode::Bitcode as InternalBitcode;
use crate::internal_bitcode::blocks::global_variable::GlobalVariableIndex;
use crate::resolve::resolver::BitcodeResolver;

impl BitcodeResolver {
    pub(in crate::resolve) fn create_and_resolve_global_variable(
        &mut self,
        internal_bitcode: &InternalBitcode,
        index: GlobalVariableIndex,
    ) -> GlobalVariableRef {
        log::trace!("Resolving {}", index,);
        if let Some(reference) = self.global_variables.get(&index) {
            return reference.clone();
        }

        let internal_global_variable = internal_bitcode.global_variables.get(index);
        let reference = Reference::new(bitcode::global_variable::GlobalVariable {
            identifier: internal_global_variable.identifier.clone(),
            ty: self.resolve_type(internal_global_variable.ty.clone()),
            initializer: internal_global_variable
                .initializer
                .clone()
                .map(|initializer| self.resolve_operand(internal_bitcode, initializer)),
            explicit_ty: self.resolve_type(internal_global_variable.explicit_ty.clone()),
            alignment: internal_global_variable.alignment.clone(),
            linkage: internal_global_variable.linkage.clone(),
            constant: internal_global_variable.constant,
            visibility: internal_global_variable.visibility.clone(),
            threadlocal: internal_global_variable.threadlocal.clone(),
            unnamed_addr: internal_global_variable.unnamed_addr.clone(),
            externally_initialized: internal_global_variable.externally_initialized.clone(),
            dll_storage_class: internal_global_variable.dll_storage_class.clone(),
            comdat_id: internal_global_variable.comdat_id,
            preemption_specifier: internal_global_variable.preemption_specifier.clone(),
            section_name: internal_global_variable
                .section_name
                .map(|section_name| self.resolve_section_name(internal_bitcode, section_name)),
        });

        self.global_variables.insert(index, reference.clone());

        return reference;
    }
}
