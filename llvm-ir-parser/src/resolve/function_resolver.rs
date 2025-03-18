//! Resolve functions.

use alloc::sync::Arc;
use alloc::sync::Weak;

use crate::bitcode;
use crate::bitcode::function::FunctionRef;
use crate::bitcode::function::FunctionWeakRef;
use crate::bitcode::reference::Reference;

use crate::internal_bitcode::bitcode::Bitcode as InternalBitcode;
use crate::internal_bitcode::blocks::function::FunctionInternalRef;
use crate::resolve::resolver::BitcodeResolver;

use crate::resolve::resolver::LookupWrapper;

impl BitcodeResolver {
    pub(in crate::resolve) fn create_and_resolve_function(
        &mut self,
        internal_bitcode: &InternalBitcode,
        internal_reference: FunctionInternalRef,
    ) -> FunctionRef {
        log::trace!(
            "Resolving {} (@{:p}) as FunctionRef",
            internal_reference,
            internal_reference.as_ptr()
        );
        if let Some(reference) = self
            .functions
            .get(&LookupWrapper::new(internal_reference.clone()))
        {
            return reference.clone();
        }

        let identifier = internal_reference.as_ref().identifier.clone();
        let mut metadata = None;
        for m in self.metadata.values() {
            if let bitcode::metadata::Metadata::Subprogram {
                id,
                name,
                linkage_name,
                ..
            } = &*m.as_ref()
            {
                if let bitcode::metadata::Metadata::String { string } = &*name.as_ref() {
                    if string == &identifier {
                        metadata = Some(*id);
                        break;
                    }
                }

                if let Some(linkage_name) = linkage_name {
                    if let bitcode::metadata::Metadata::String { string } = &*linkage_name.as_ref()
                    {
                        if string == &identifier {
                            metadata = Some(*id);
                            break;
                        }
                    }
                }
            }
        }

        let reference = Reference::new(bitcode::function::Function {
            identifier,
            parameters: internal_reference
                .as_ref()
                .parameters
                .iter()
                .map(|parameter| {
                    self.create_and_resolve_local_variable(internal_bitcode, *parameter)
                })
                .collect(),
            variadic: internal_reference.as_ref().variadic,
            local_variables: internal_reference
                .as_ref()
                .local_variables
                .iter()
                .map(|local_variable| {
                    self.create_and_resolve_local_variable(internal_bitcode, *local_variable)
                })
                .collect(),
            ty: self.create_and_resolve_type(internal_reference.as_ref().ty.clone()),
            fn_ty: self.create_and_resolve_type(internal_reference.as_ref().fn_ty.clone()),
            ret_ty: self.create_and_resolve_type(internal_reference.as_ref().ret_ty.clone()),
            calling_convention: internal_reference.as_ref().calling_convention.clone(),
            prototype: internal_reference.as_ref().prototype,
            linkage: internal_reference.as_ref().linkage.clone(),
            visibility: internal_reference.as_ref().visibility.clone(),
            unnamed_addr: internal_reference.as_ref().unnamed_addr.clone(),
            dll_storage_class: internal_reference.as_ref().dll_storage_class.clone(),
            compat: internal_reference.as_ref().compat.clone(),
            preemption_specifier: internal_reference.as_ref().preemption_specifier.clone(),
            instructions: internal_reference
                .as_ref()
                .instructions
                .iter()
                .cloned()
                .map(|instruction| self.resolve_instruction(internal_bitcode, instruction))
                .collect(),
            basic_blocks: internal_reference
                .as_ref()
                .basic_blocks
                .iter()
                .cloned()
                .map(|basic_block| {
                    self.create_and_resolve_basic_blocks(internal_bitcode, basic_block)
                })
                .collect(),
            attributes: internal_reference
                .as_ref()
                .attributes
                .iter()
                .map(|attribute| self.resolve_attribute(&attribute))
                .collect(),
            ret_attributes: internal_reference
                .as_ref()
                .ret_attributes
                .iter()
                .map(|attribute| self.resolve_attribute(&attribute))
                .collect(),
            metadata,
        });

        let previous = self.functions.insert(
            LookupWrapper::new(internal_reference.clone()),
            reference.clone(),
        );
        assert!(previous.is_none());

        return reference;
    }

    pub(in crate::resolve) fn create_and_resolve_function_operand(
        &mut self,
        internal_bitcode: &InternalBitcode,
        internal_reference: FunctionInternalRef,
    ) -> FunctionWeakRef {
        log::trace!(
            "Resolving {} (@{:p}) as FunctionWeakRef",
            internal_reference,
            internal_reference.as_ptr()
        );
        if let Some(reference) = self
            .function_operands
            .get(&LookupWrapper::new(internal_reference.clone()))
        {
            return reference.clone();
        }

        let identifier = internal_reference.as_ref().identifier.clone();
        let mut metadata = None;
        for m in self.metadata.values() {
            if let bitcode::metadata::Metadata::Subprogram {
                id,
                name,
                linkage_name,
                ..
            } = &*m.as_ref()
            {
                if let bitcode::metadata::Metadata::String { string } = &*name.as_ref() {
                    if string == &identifier {
                        metadata = Some(*id);
                        break;
                    }
                }

                if let Some(linkage_name) = linkage_name {
                    if let bitcode::metadata::Metadata::String { string } = &*linkage_name.as_ref()
                    {
                        if string == &identifier {
                            metadata = Some(*id);
                            break;
                        }
                    }
                }
            }
        }

        let reference = Reference::from(Arc::new_cyclic(
            |weak_reference: &Weak<bitcode::function::Function>| {
                // Insert weak reference into lookup table
                self.function_operands.insert(
                    LookupWrapper::new(internal_reference.clone()),
                    FunctionWeakRef::from(weak_reference.clone()),
                );

                let function = bitcode::function::Function {
                    identifier,
                    parameters: internal_reference
                        .as_ref()
                        .parameters
                        .iter()
                        .map(|parameter| {
                            self.create_and_resolve_local_variable(internal_bitcode, *parameter)
                        })
                        .collect(),
                    variadic: internal_reference.as_ref().variadic,
                    local_variables: internal_reference
                        .as_ref()
                        .local_variables
                        .iter()
                        .map(|local_variable| {
                            self.create_and_resolve_local_variable(
                                internal_bitcode,
                                *local_variable,
                            )
                        })
                        .collect(),
                    ty: self.create_and_resolve_type(internal_reference.as_ref().ty.clone()),
                    fn_ty: self.create_and_resolve_type(internal_reference.as_ref().fn_ty.clone()),
                    ret_ty: self
                        .create_and_resolve_type(internal_reference.as_ref().ret_ty.clone()),
                    calling_convention: internal_reference.as_ref().calling_convention.clone(),
                    prototype: internal_reference.as_ref().prototype,
                    linkage: internal_reference.as_ref().linkage.clone(),
                    visibility: internal_reference.as_ref().visibility.clone(),
                    unnamed_addr: internal_reference.as_ref().unnamed_addr.clone(),
                    dll_storage_class: internal_reference.as_ref().dll_storage_class.clone(),
                    compat: internal_reference.as_ref().compat.clone(),
                    preemption_specifier: internal_reference.as_ref().preemption_specifier.clone(),
                    instructions: internal_reference
                        .as_ref()
                        .instructions
                        .iter()
                        .cloned()
                        .map(|instruction| self.resolve_instruction(internal_bitcode, instruction))
                        .collect(),
                    basic_blocks: internal_reference
                        .as_ref()
                        .basic_blocks
                        .iter()
                        .cloned()
                        .map(|basic_block| {
                            self.create_and_resolve_basic_blocks(internal_bitcode, basic_block)
                        })
                        .collect(),
                    attributes: internal_reference
                        .as_ref()
                        .attributes
                        .iter()
                        .map(|attribute| self.resolve_attribute(&attribute))
                        .collect(),
                    ret_attributes: internal_reference
                        .as_ref()
                        .ret_attributes
                        .iter()
                        .map(|attribute| self.resolve_attribute(&attribute))
                        .collect(),
                    metadata,
                };

                return function;
            },
        ));

        let previous = self.functions.insert(
            LookupWrapper::new(internal_reference.clone()),
            reference.clone(),
        );
        assert!(previous.is_none());

        return reference.downgrade();
    }
}
