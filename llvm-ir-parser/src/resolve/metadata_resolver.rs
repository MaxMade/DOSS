//! Resolve operands.

use crate::bitcode;
use crate::bitcode::metadata::Metadata;
use crate::bitcode::metadata::MetadataID;
use crate::bitcode::metadata::MetadataRef;

use crate::internal_bitcode;
use crate::internal_bitcode::bitcode::Bitcode as InternalBitcode;
use crate::internal_bitcode::blocks::metadata::MetadataInternalRef;
use crate::resolve::resolver::BitcodeResolver;

use crate::resolve::resolver::LookupWrapper;

impl BitcodeResolver {
    pub(in crate::resolve) fn create_and_resolve_metadata(
        &mut self,
        internal_bitcode: &InternalBitcode,
        internal_reference: MetadataInternalRef,
    ) -> MetadataRef {
        log::trace!(
            "Resolving {} (@{:p})",
            internal_reference,
            internal_reference.as_ptr()
        );

        // Fast Path: Use cached entry
        let wrapper = LookupWrapper::new(internal_reference.clone());

        if let Some(reference) = self.metadata.get(&wrapper) {
            log::trace!(
                "Resolved cached {} => {} (@{:p})",
                internal_reference,
                reference,
                internal_reference.as_ptr()
            );
            return reference.clone();
        }

        if let Some(reference) = self.metadata_ids.get(&wrapper) {
            log::trace!(
                "Resolved cached {} => {} (@{:p})",
                internal_reference,
                reference,
                internal_reference.as_ptr()
            );
            return reference.clone();
        }

        // Slow Path: Try to parse recursively
        let reference: MetadataRef = match &*internal_reference.as_ref() {
            internal_bitcode::blocks::metadata::Metadata::Uninitialized => {
                panic!("There must be no uninitialized reference while resolving!")
            }
            internal_bitcode::blocks::metadata::Metadata::String { string } => {
                bitcode::reference::Reference::new(bitcode::metadata::Metadata::String {
                    string: string.clone(),
                })
            }
            internal_bitcode::blocks::metadata::Metadata::Value { value } => {
                bitcode::reference::Reference::new(bitcode::metadata::Metadata::Value {
                    value: self.resolve_operand(internal_bitcode, value.clone()),
                })
            }
            internal_bitcode::blocks::metadata::Metadata::CompileUnit {
                language,
                file,
                producer,
                optimized,
                flags,
                runtime_version,
                split_debug_filename,
                emission_kind,
                enums,
                retained_types,
                list_subprograms,
                global_variables,
                imported_entries,
            } => {
                let id = MetadataID::new();
                self.metadata_ids
                    .insert(wrapper.clone(), MetadataRef::new(Metadata::ID(id)));

                bitcode::reference::Reference::new(bitcode::metadata::Metadata::CompileUnit {
                    id,
                    language: language.clone(),
                    file: self.create_and_resolve_metadata_id(internal_bitcode, file.upgrade()),
                    producer: producer.as_ref().map(|metadata| {
                        self.create_and_resolve_metadata(internal_bitcode, metadata.upgrade())
                    }),
                    optimized: *optimized,
                    flags: flags.as_ref().map(|metadata| {
                        self.create_and_resolve_metadata(internal_bitcode, metadata.upgrade())
                    }),
                    runtime_version: *runtime_version,
                    split_debug_filename: split_debug_filename.as_ref().map(
                        |split_debug_filename| {
                            self.create_and_resolve_metadata(
                                internal_bitcode,
                                split_debug_filename.upgrade(),
                            )
                        },
                    ),
                    emission_kind: emission_kind.clone(),
                    enums: enums.as_ref().map(|metadata| {
                        self.create_and_resolve_metadata_id(internal_bitcode, metadata.upgrade())
                    }),
                    retained_types: retained_types.as_ref().map(|metadata| {
                        self.create_and_resolve_metadata_id(internal_bitcode, metadata.upgrade())
                    }),
                    list_subprograms: list_subprograms.as_ref().map(|metadata| {
                        self.create_and_resolve_metadata(internal_bitcode, metadata.upgrade())
                    }),
                    global_variables: global_variables.as_ref().map(|metadata| {
                        self.create_and_resolve_metadata_id(internal_bitcode, metadata.upgrade())
                    }),
                    imported_entries: imported_entries.as_ref().map(|metadata| {
                        self.create_and_resolve_metadata(internal_bitcode, metadata.upgrade())
                    }),
                })
            }
            internal_bitcode::blocks::metadata::Metadata::File {
                distinct,
                file,
                directory,
                checksum_kind,
                checksum,
                source,
            } => {
                let id = MetadataID::new();
                self.metadata_ids
                    .insert(wrapper.clone(), MetadataRef::new(Metadata::ID(id)));

                bitcode::reference::Reference::new(bitcode::metadata::Metadata::File {
                    id,
                    distinct: *distinct,
                    file: self.create_and_resolve_metadata(internal_bitcode, file.upgrade()),
                    directory: self
                        .create_and_resolve_metadata(internal_bitcode, directory.upgrade()),
                    checksum_kind: checksum_kind
                        .as_ref()
                        .map(|checksum_kind| checksum_kind.clone()),
                    checksum: checksum.as_ref().map(|metadata| {
                        self.create_and_resolve_metadata(internal_bitcode, metadata.upgrade())
                    }),
                    source: source.as_ref().map(|metadata| {
                        self.create_and_resolve_metadata(internal_bitcode, metadata.upgrade())
                    }),
                })
            }
            internal_bitcode::blocks::metadata::Metadata::Node { distinct, values } => {
                let id = MetadataID::new();
                self.metadata_ids
                    .insert(wrapper.clone(), MetadataRef::new(Metadata::ID(id)));

                bitcode::reference::Reference::new(bitcode::metadata::Metadata::Node {
                    id,
                    distinct: distinct.clone(),
                    values: values
                        .iter()
                        .cloned()
                        .filter(|value| value.as_ptr() != internal_reference.as_ptr())
                        .map(|value| {
                            self.create_and_resolve_metadata(internal_bitcode, value.upgrade())
                        })
                        .collect(),
                })
            }
            internal_bitcode::blocks::metadata::Metadata::Name { .. } => {
                todo!();
            }
            internal_bitcode::blocks::metadata::Metadata::NamedNode { values } => {
                let id = MetadataID::new();
                self.metadata_ids
                    .insert(wrapper.clone(), MetadataRef::new(Metadata::ID(id)));

                bitcode::reference::Reference::new(bitcode::metadata::Metadata::NamedNode {
                    id,
                    values: values
                        .iter()
                        .cloned()
                        .map(|metadata| {
                            self.create_and_resolve_metadata(internal_bitcode, metadata.upgrade())
                        })
                        .collect(),
                })
            }
            internal_bitcode::blocks::metadata::Metadata::Subprogram {
                distinct,
                scope,
                name,
                linkage_name,
                file,
                line,
                ty,
            } => {
                let id = MetadataID::new();
                self.metadata_ids
                    .insert(wrapper.clone(), MetadataRef::new(Metadata::ID(id)));

                bitcode::reference::Reference::new(bitcode::metadata::Metadata::Subprogram {
                    id,
                    distinct: *distinct,
                    scope: self.create_and_resolve_metadata_id(internal_bitcode, scope.upgrade()),
                    name: self.create_and_resolve_metadata(internal_bitcode, name.upgrade()),
                    linkage_name: linkage_name.as_ref().map(|metadata| {
                        self.create_and_resolve_metadata(internal_bitcode, metadata.upgrade())
                    }),
                    file: file.as_ref().map(|metadata| {
                        self.create_and_resolve_metadata_id(internal_bitcode, metadata.upgrade())
                    }),
                    line: *line,
                    ty: self.create_and_resolve_metadata_id(
                        internal_bitcode,
                        ty.as_ref().unwrap().upgrade(),
                    ),
                })
            }
            internal_bitcode::blocks::metadata::Metadata::BasicType {
                distinct,
                tag,
                name,
                size,
                alignment,
                encoding,
                debug_info_flag,
            } => {
                let id = MetadataID::new();
                self.metadata_ids
                    .insert(wrapper.clone(), MetadataRef::new(Metadata::ID(id)));

                bitcode::reference::Reference::new(bitcode::metadata::Metadata::BasicType {
                    id,
                    distinct: *distinct,
                    tag: tag.clone(),
                    name: self.create_and_resolve_metadata(internal_bitcode, name.upgrade()),
                    size: *size,
                    alignment: *alignment,
                    encoding: encoding.clone(),
                    debug_info_flag: debug_info_flag.clone(),
                })
            }
            internal_bitcode::blocks::metadata::Metadata::DerivedType {
                distinct,
                tag,
                name,
                file,
                line,
                scope,
                base_ty,
                size,
                alignment,
                offset,
                debug_info_flag,
                extra_data,
                address_space,
                annotations,
            } => {
                let id = MetadataID::new();
                self.metadata_ids
                    .insert(wrapper.clone(), MetadataRef::new(Metadata::ID(id)));

                bitcode::reference::Reference::new(bitcode::metadata::Metadata::DerivedType {
                    id,
                    distinct: *distinct,
                    tag: tag.clone(),
                    name: name.as_ref().map(|metadata| {
                        self.create_and_resolve_metadata(internal_bitcode, metadata.upgrade())
                    }),
                    file: file.as_ref().map(|metadata| {
                        self.create_and_resolve_metadata_id(internal_bitcode, metadata.upgrade())
                    }),
                    line: *line,
                    scope: scope.as_ref().map(|metadata| {
                        self.create_and_resolve_metadata_id(internal_bitcode, metadata.upgrade())
                    }),
                    base_ty: base_ty.as_ref().map(|metadata| {
                        self.create_and_resolve_metadata_id(internal_bitcode, metadata.upgrade())
                    }),
                    size: *size,
                    alignment: *alignment,
                    offset: *offset,
                    debug_info_flag: debug_info_flag.clone(),
                    extra_data: extra_data.as_ref().map(|metadata| {
                        self.create_and_resolve_metadata(internal_bitcode, metadata.upgrade())
                    }),
                    address_space: address_space.clone(),
                    annotations: annotations.as_ref().map(|metadata| {
                        self.create_and_resolve_metadata_id(internal_bitcode, metadata.upgrade())
                    }),
                })
            }
            internal_bitcode::blocks::metadata::Metadata::SubroutineType {
                distinct,
                debug_info_flag,
                ty,
                cc,
            } => {
                let id = MetadataID::new();
                self.metadata_ids
                    .insert(wrapper.clone(), MetadataRef::new(Metadata::ID(id)));

                bitcode::reference::Reference::new(bitcode::metadata::Metadata::SubroutineType {
                    id,
                    distinct: *distinct,
                    debug_info_flag: debug_info_flag.clone(),
                    ty: self.create_and_resolve_metadata_id(internal_bitcode, ty.upgrade()),
                    cc: cc.clone(),
                })
            }
            internal_bitcode::blocks::metadata::Metadata::LocalVariable {
                distinct,
                scope,
                name,
                arg_nr,
                file,
                line,
                ty,
                debug_info_flag,
                alignment,
                annotations,
            } => {
                let id = MetadataID::new();
                self.metadata_ids
                    .insert(wrapper.clone(), MetadataRef::new(Metadata::ID(id)));

                bitcode::reference::Reference::new(bitcode::metadata::Metadata::LocalVariable {
                    id,
                    distinct: *distinct,
                    scope: scope.as_ref().map(|metadata| {
                        self.create_and_resolve_metadata_id(internal_bitcode, metadata.upgrade())
                    }),
                    name: self.create_and_resolve_metadata(internal_bitcode, name.upgrade()),
                    arg_nr: *arg_nr,
                    file: file.as_ref().map(|metadata| {
                        self.create_and_resolve_metadata_id(internal_bitcode, metadata.upgrade())
                    }),
                    line: *line,
                    ty: self.create_and_resolve_metadata_id(
                        internal_bitcode,
                        ty.as_ref().unwrap().upgrade(),
                    ),
                    debug_info_flag: debug_info_flag.clone(),
                    alignment: *alignment,
                    annotations: annotations.as_ref().map(|metadata| {
                        self.create_and_resolve_metadata_id(internal_bitcode, metadata.upgrade())
                    }),
                })
            }
            internal_bitcode::blocks::metadata::Metadata::Expression { distinct } => {
                bitcode::reference::Reference::new(bitcode::metadata::Metadata::Expression {
                    distinct: *distinct,
                })
            }
            internal_bitcode::blocks::metadata::Metadata::LexicalBlock {
                distinct,
                scope,
                file,
                line,
                column,
            } => {
                let id = MetadataID::new();
                self.metadata_ids
                    .insert(wrapper.clone(), MetadataRef::new(Metadata::ID(id)));

                bitcode::reference::Reference::new(bitcode::metadata::Metadata::LexicalBlock {
                    id,
                    distinct: *distinct,
                    scope: scope.as_ref().map(|metadata| {
                        self.create_and_resolve_metadata_id(internal_bitcode, metadata.upgrade())
                    }),
                    file: file.as_ref().map(|metadata| {
                        self.create_and_resolve_metadata_id(internal_bitcode, metadata.upgrade())
                    }),
                    line: *line,
                    column: *column,
                })
            }
            internal_bitcode::blocks::metadata::Metadata::DebugLocation {
                line,
                column,
                scope,
            } => {
                let id = MetadataID::new();
                self.metadata_ids
                    .insert(wrapper.clone(), MetadataRef::new(Metadata::ID(id)));

                bitcode::reference::Reference::new(bitcode::metadata::Metadata::DebugLocation {
                    id,
                    line: *line,
                    column: *column,
                    scope: self.create_and_resolve_metadata_id(internal_bitcode, scope.upgrade()),
                })
            }
            internal_bitcode::blocks::metadata::Metadata::Subrange {
                distinct,
                count,
                lower_bound,
                upper_bound,
                stride,
            } => {
                let id = MetadataID::new();
                self.metadata_ids
                    .insert(wrapper.clone(), MetadataRef::new(Metadata::ID(id)));

                bitcode::reference::Reference::new(bitcode::metadata::Metadata::Subrange {
                    id,
                    distinct: *distinct,
                    count: self.create_and_resolve_metadata(internal_bitcode, count.upgrade()),
                    lower_bound: lower_bound.as_ref().map(|metadata| {
                        self.create_and_resolve_metadata(internal_bitcode, metadata.upgrade())
                    }),
                    upper_bound: upper_bound.as_ref().map(|metadata| {
                        self.create_and_resolve_metadata(internal_bitcode, metadata.upgrade())
                    }),
                    stride: stride.as_ref().map(|metadata| {
                        self.create_and_resolve_metadata(internal_bitcode, metadata.upgrade())
                    }),
                })
            }
            internal_bitcode::blocks::metadata::Metadata::CompositeType {
                distinct,
                tag,
                name,
                file,
                line,
                scope,
                base_ty,
                size,
                alignment,
                offset,
                flags: flag,
                elements,
                runtime_language,
                vtable_holder,
                template_parameters,
                identifier,
                annotations,
            } => {
                let id = MetadataID::new();
                self.metadata_ids
                    .insert(wrapper.clone(), MetadataRef::new(Metadata::ID(id)));

                bitcode::reference::Reference::new(bitcode::metadata::Metadata::CompositeType {
                    id,
                    distinct: *distinct,
                    tag: tag.clone(),
                    name: name.as_ref().map(|metadata| {
                        self.create_and_resolve_metadata(internal_bitcode, metadata.upgrade())
                    }),
                    file: file.as_ref().map(|metadata| {
                        self.create_and_resolve_metadata_id(internal_bitcode, metadata.upgrade())
                    }),
                    line: *line,
                    scope: scope.as_ref().map(|metadata| {
                        self.create_and_resolve_metadata_id(internal_bitcode, metadata.upgrade())
                    }),
                    base_ty: base_ty.as_ref().map(|metadata| {
                        self.create_and_resolve_metadata_id(internal_bitcode, metadata.upgrade())
                    }),
                    size: *size,
                    alignment: *alignment,
                    offset: *offset,
                    flags: flag.clone(),
                    elements: elements.as_ref().map(|metadata| {
                        self.create_and_resolve_metadata_id(internal_bitcode, metadata.upgrade())
                    }),
                    runtime_language: runtime_language.as_ref().map(|metadata| {
                        self.create_and_resolve_metadata(internal_bitcode, metadata.upgrade())
                    }),
                    vtable_holder: vtable_holder.as_ref().map(|metadata| {
                        self.create_and_resolve_metadata(internal_bitcode, metadata.upgrade())
                    }),
                    template_parameters: template_parameters.as_ref().map(|metadata| {
                        self.create_and_resolve_metadata(internal_bitcode, metadata.upgrade())
                    }),
                    identifier: identifier.as_ref().map(|metadata| {
                        self.create_and_resolve_metadata(internal_bitcode, metadata.upgrade())
                    }),
                    annotations: annotations.as_ref().map(|metadata| {
                        self.create_and_resolve_metadata_id(internal_bitcode, metadata.upgrade())
                    }),
                })
            }
            internal_bitcode::blocks::metadata::Metadata::Location {
                line,
                column,
                scope,
                inlined_at,
            } => {
                let id = MetadataID::new();
                self.metadata_ids
                    .insert(wrapper.clone(), MetadataRef::new(Metadata::ID(id)));

                bitcode::reference::Reference::new(bitcode::metadata::Metadata::Location {
                    id,
                    line: *line,
                    column: *column,
                    scope: self.create_and_resolve_metadata_id(internal_bitcode, scope.upgrade()),
                    inlined_at: inlined_at.as_ref().map(|metadata| {
                        self.create_and_resolve_metadata(internal_bitcode, metadata.upgrade())
                    }),
                })
            }
            internal_bitcode::blocks::metadata::Metadata::GlobalVar {
                distinct,
                scope,
                name,
                linkage_name,
                file,
                line,
                ty,
                local,
                definition,
                declaration,
                template_parameters,
                alignment,
                annotations,
            } => {
                let id = MetadataID::new();
                self.metadata_ids
                    .insert(wrapper.clone(), MetadataRef::new(Metadata::ID(id)));

                bitcode::reference::Reference::new(bitcode::metadata::Metadata::GlobalVar {
                    id,
                    distinct: *distinct,
                    scope: scope.as_ref().map(|metadata| {
                        self.create_and_resolve_metadata_id(internal_bitcode, metadata.upgrade())
                    }),
                    name: name.as_ref().map(|metadata| {
                        self.create_and_resolve_metadata(internal_bitcode, metadata.upgrade())
                    }),
                    linkage_name: linkage_name.as_ref().map(|metadata| {
                        self.create_and_resolve_metadata(internal_bitcode, metadata.upgrade())
                    }),
                    file: file.as_ref().map(|metadata| {
                        self.create_and_resolve_metadata_id(internal_bitcode, metadata.upgrade())
                    }),
                    line: *line,
                    ty: self.create_and_resolve_metadata_id(
                        internal_bitcode,
                        ty.as_ref().unwrap().upgrade(),
                    ),
                    local: *local,
                    definition: *definition,
                    declaration: declaration.as_ref().map(|metadata| {
                        self.create_and_resolve_metadata_id(internal_bitcode, metadata.upgrade())
                    }),
                    template_parameters: template_parameters.as_ref().map(|metadata| {
                        self.create_and_resolve_metadata(internal_bitcode, metadata.upgrade())
                    }),
                    alignment: *alignment,
                    annotations: annotations.as_ref().map(|metadata| {
                        self.create_and_resolve_metadata_id(internal_bitcode, metadata.upgrade())
                    }),
                })
            }
            internal_bitcode::blocks::metadata::Metadata::GlobalVarExpr {
                distinct,
                variable,
                expression,
            } => {
                let id = MetadataID::new();
                self.metadata_ids
                    .insert(wrapper.clone(), MetadataRef::new(Metadata::ID(id)));

                bitcode::reference::Reference::new(bitcode::metadata::Metadata::GlobalVarExpr {
                    id,
                    distinct: *distinct,
                    variable: self
                        .create_and_resolve_metadata_id(internal_bitcode, variable.upgrade()),
                    expression: self
                        .create_and_resolve_metadata(internal_bitcode, expression.upgrade()),
                })
            }
            internal_bitcode::blocks::metadata::Metadata::Enumerator {
                distinct,
                value,
                unsigned,
                name,
            } => {
                let id = MetadataID::new();
                self.metadata_ids
                    .insert(wrapper.clone(), MetadataRef::new(Metadata::ID(id)));

                bitcode::reference::Reference::new(bitcode::metadata::Metadata::Enumerator {
                    id,
                    distinct: *distinct,
                    value: *value,
                    unsigned: *unsigned,
                    name: name.as_ref().map(|metadata| {
                        self.create_and_resolve_metadata(internal_bitcode, metadata.upgrade())
                    }),
                })
            }
            internal_bitcode::blocks::metadata::Metadata::Label {
                distinct,
                scope,
                name,
                file,
                line,
            } => {
                let id = MetadataID::new();
                self.metadata_ids
                    .insert(wrapper.clone(), MetadataRef::new(Metadata::ID(id)));

                bitcode::reference::Reference::new(bitcode::metadata::Metadata::Label {
                    id,
                    distinct: *distinct,
                    scope: self.create_and_resolve_metadata_id(internal_bitcode, scope.upgrade()),
                    name: self.create_and_resolve_metadata(internal_bitcode, name.upgrade()),
                    file: self.create_and_resolve_metadata_id(internal_bitcode, file.upgrade()),
                    line: *line,
                })
            }
        };

        self.metadata.insert(wrapper, reference.clone());

        log::trace!(
            "Resolved {} => {} (@{:p})",
            internal_reference,
            reference,
            internal_reference.as_ptr()
        );

        return reference;
    }

    pub(in crate::resolve) fn create_and_resolve_metadata_id(
        &mut self,
        internal_bitcode: &InternalBitcode,
        internal_reference: MetadataInternalRef,
    ) -> MetadataID {
        log::trace!(
            "ID Resolving {} (@{:p})",
            internal_reference,
            internal_reference.as_ptr()
        );

        // Fast Path: Use cached entry
        let wrapper = LookupWrapper::new(internal_reference.clone());

        if let Some(id) = self.metadata_ids.get(&wrapper) {
            log::trace!(
                "ID Resolved cached {} => {} (@{:p})",
                internal_reference,
                id,
                internal_reference.as_ptr()
            );
            match &*self.metadata_ids.get(&wrapper).unwrap().as_ref() {
                Metadata::ID(id) => return id.clone(),
                _ => panic!(),
            }
        }

        // Slow Path: Try to parse recursively
        self.create_and_resolve_metadata(internal_bitcode, internal_reference.clone());
        match &*self.metadata_ids.get(&wrapper).unwrap().as_ref() {
            Metadata::ID(id) => {
                log::trace!(
                    "ID Resolved cached {} => {} (@{:p})",
                    internal_reference,
                    id,
                    internal_reference.as_ptr()
                );
                return id.clone();
            }
            _ => panic!(),
        }
    }
}
