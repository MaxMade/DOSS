//! Resolve local variables.

use crate::bitcode;
use crate::bitcode::local_variable::LocalVariableRef;
use crate::bitcode::reference::Reference;

use crate::internal_bitcode::bitcode::Bitcode as InternalBitcode;
use crate::internal_bitcode::local_variable::LocalVariableIndex;
use crate::resolve::resolver::BitcodeResolver;

impl BitcodeResolver {
    pub(in crate::resolve) fn create_and_resolve_local_variable(
        &mut self,
        bitcode: &InternalBitcode,
        index: LocalVariableIndex,
    ) -> LocalVariableRef {
        log::trace!("Resolving {}", index,);
        if let Some(reference) = self.local_variables.get(&index) {
            return reference.clone();
        }

        let internal_local_variable = bitcode.local_variables.get(index);
        let reference = Reference::new(bitcode::local_variable::LocalVariable {
            identifier: internal_local_variable.identifier.clone(),
            ty: self.resolve_type(internal_local_variable.ty.clone()),
            attributes: internal_local_variable
                .attributes
                .iter()
                .map(|internal_attribute| self.resolve_attribute(internal_attribute))
                .collect(),
        });

        self.local_variables.insert(index, reference.clone());

        return reference;
    }
}
