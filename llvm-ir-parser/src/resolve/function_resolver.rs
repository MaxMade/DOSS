//! Resolve functions.

use alloc::collections::vec_deque::VecDeque;
use alloc::sync::{Arc, Weak};
use alloc::vec::Vec;

use crate::bitcode;
use crate::bitcode::function::{FunctionRef, FunctionWeakRef};
use crate::bitcode::reference::Reference;

use crate::internal_bitcode::bitcode::Bitcode as InternalBitcode;
use crate::internal_bitcode::blocks::function::FunctionDeclarationIndex;
use crate::resolve::resolver::BitcodeResolver;

impl BitcodeResolver {
    pub(in crate::resolve) fn create_and_resolve_function(
        &mut self,
        internal_bitcode: &InternalBitcode,
        index: FunctionDeclarationIndex,
    ) -> FunctionRef {
        log::trace!("Resolving {}", index,);

        let declaration_index = index;
        let internal_declaration = internal_bitcode
            .function_declarations
            .get(declaration_index);
        let function_index = internal_declaration.implementation;
        let internal_function = function_index.map(|index| internal_bitcode.functions.get(index));

        if let Some(reference) = self.functions.get(&index) {
            return reference.clone();
        }

        let identifier = internal_declaration.identifier.clone();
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
            parameters: internal_declaration
                .parameters
                .iter()
                .map(|parameter| {
                    self.create_and_resolve_local_variable(internal_bitcode, *parameter)
                })
                .collect(),
            variadic: internal_declaration.variadic,
            local_variables: internal_function.map_or(VecDeque::new(), |function| {
                function
                    .local_variables
                    .iter()
                    .map(|local_var| self.resolve_local_variable(internal_bitcode, *local_var))
                    .collect()
            }),
            ty: self.create_and_resolve_type(internal_declaration.ty.clone()),
            fn_ty: self.create_and_resolve_type(internal_declaration.fn_ty.clone()),
            ret_ty: self.create_and_resolve_type(internal_declaration.ret_ty.clone()),
            calling_convention: internal_declaration.calling_convention.clone(),
            prototype: internal_declaration.prototype,
            alignment: internal_declaration.alignment,
            linkage: internal_declaration.linkage.clone(),
            visibility: internal_declaration.visibility.clone(),
            unnamed_addr: internal_declaration.unnamed_addr.clone(),
            dll_storage_class: internal_declaration.dll_storage_class.clone(),
            compat: internal_declaration.compat.clone(),
            preemption_specifier: internal_declaration.preemption_specifier.clone(),
            instructions: internal_function.map_or(Vec::new(), |function| {
                function
                    .instructions
                    .iter()
                    .map(|instruction| self.resolve_instruction(internal_bitcode, instruction))
                    .collect()
            }),
            basic_blocks: internal_function.map_or(Vec::new(), |function| {
                function
                    .basic_blocks
                    .iter()
                    .map(|basic_block| self.resolve_basic_block(internal_bitcode, basic_block))
                    .collect()
            }),
            attributes: internal_declaration
                .attributes
                .iter()
                .map(|attribute| self.resolve_attribute(&attribute))
                .collect(),
            ret_attributes: internal_declaration
                .ret_attributes
                .iter()
                .map(|attribute| self.resolve_attribute(&attribute))
                .collect(),
            section: internal_declaration
                .section
                .map(|section| self.create_and_resolve_section_name(internal_bitcode, section)),
            metadata,
        });

        let previous = self.functions.insert(index, reference.clone());
        assert!(previous.is_none());

        return reference;
    }

    pub(in crate::resolve) fn create_and_resolve_function_operand(
        &mut self,
        internal_bitcode: &InternalBitcode,
        index: FunctionDeclarationIndex,
    ) -> FunctionWeakRef {
        log::trace!("Resolving {} (as FunctionWeakRef)", index,);
        if let Some(reference) = self.function_operands.get(&index) {
            return reference.clone();
        }

        let internal_declaration = internal_bitcode.function_declarations.get(index);
        let identifier = internal_declaration.identifier.clone();

        let function_index = internal_declaration.implementation;
        let internal_function = function_index.map(|index| internal_bitcode.functions.get(index));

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
                self.function_operands
                    .insert(index, FunctionWeakRef::from(weak_reference.clone()));

                let function = bitcode::function::Function {
                    identifier,
                    parameters: internal_declaration
                        .parameters
                        .iter()
                        .map(|parameter| {
                            self.create_and_resolve_local_variable(internal_bitcode, *parameter)
                        })
                        .collect(),
                    variadic: internal_declaration.variadic,
                    local_variables: internal_function.map_or(VecDeque::new(), |function| {
                        function
                            .local_variables
                            .iter()
                            .map(|local_var| {
                                self.resolve_local_variable(internal_bitcode, *local_var)
                            })
                            .collect()
                    }),
                    ty: self.create_and_resolve_type(internal_declaration.ty.clone()),
                    fn_ty: self.create_and_resolve_type(internal_declaration.fn_ty.clone()),
                    ret_ty: self.create_and_resolve_type(internal_declaration.ret_ty.clone()),
                    calling_convention: internal_declaration.calling_convention.clone(),
                    prototype: internal_declaration.prototype,
                    alignment: internal_declaration.alignment.clone(),
                    linkage: internal_declaration.linkage.clone(),
                    visibility: internal_declaration.visibility.clone(),
                    unnamed_addr: internal_declaration.unnamed_addr.clone(),
                    dll_storage_class: internal_declaration.dll_storage_class.clone(),
                    compat: internal_declaration.compat.clone(),
                    preemption_specifier: internal_declaration.preemption_specifier.clone(),
                    instructions: internal_function.map_or(Vec::new(), |function| {
                        function
                            .instructions
                            .iter()
                            .map(|instruction| {
                                self.resolve_instruction(internal_bitcode, instruction)
                            })
                            .collect()
                    }),
                    basic_blocks: internal_function.map_or(Vec::new(), |function| {
                        function
                            .basic_blocks
                            .iter()
                            .map(|basic_block| {
                                self.resolve_basic_block(internal_bitcode, basic_block)
                            })
                            .collect()
                    }),
                    attributes: internal_declaration
                        .attributes
                        .iter()
                        .map(|attribute| self.resolve_attribute(&attribute))
                        .collect(),
                    ret_attributes: internal_declaration
                        .ret_attributes
                        .iter()
                        .map(|attribute| self.resolve_attribute(&attribute))
                        .collect(),
                    section: internal_declaration.section.map(|section| {
                        self.create_and_resolve_section_name(internal_bitcode, section)
                    }),
                    metadata,
                };

                return function;
            },
        ));

        let previous = self.functions.insert(index, reference.clone());
        assert!(previous.is_none());

        return reference.downgrade();
    }
}
