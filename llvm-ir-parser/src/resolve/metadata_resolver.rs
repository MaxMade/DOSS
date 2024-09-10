//! Resolve operands.

use crate::bitcode;
use crate::bitcode::metadata::MetadataID;
use crate::bitcode::metadata::MetadataRef;

use crate::internal_bitcode;
use crate::internal_bitcode::blocks::metadata::MetadataInternalRef;
use crate::resolve::resolver::BitcodeResolver;

use crate::resolve::resolver::LookupWrapper;

impl BitcodeResolver {
    pub(in crate::resolve) fn create_and_resolve_metadata(
        &mut self,
        internal_reference: MetadataInternalRef,
    ) -> MetadataRef {
        log::trace!(
            "Resolving {} (@{:p})",
            internal_reference,
            internal_reference.as_ptr()
        );
        if let Some(reference) = self
            .metadata
            .get(&LookupWrapper::new(internal_reference.clone()))
        {
            return reference.clone();
        }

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
                    value: self.resolve_operand(value.clone()),
                })
            }
            internal_bitcode::blocks::metadata::Metadata::CompileUnit {
                source_language,
                file_name,
                producer,
                optimized,
                flags,
                runtime_version,
                split_debug_filename,
                emission_kind,
                enum_types,
                retained_types,
                list_subprograms,
                global_variables,
                imported_entries,
            } => bitcode::reference::Reference::new(bitcode::metadata::Metadata::CompileUnit {
                id: MetadataID::new(),
                source_language: source_language.clone(),
                file_name: self.resolve_metadata(file_name.clone()),
                producer: self.resolve_metadata(producer.clone()),
                optimized: *optimized,
                flags: flags
                    .as_ref()
                    .map(|flags| self.resolve_metadata(flags.clone())),
                runtime_version: *runtime_version,
                split_debug_filename: split_debug_filename.as_ref().map(|split_debug_filename| {
                    self.resolve_metadata(split_debug_filename.clone())
                }),
                emission_kind: emission_kind.clone(),
                enum_types: enum_types
                    .as_ref()
                    .map(|enum_types| self.resolve_metadata(enum_types.clone())),
                retained_types: retained_types
                    .as_ref()
                    .map(|retained_types| self.resolve_metadata(retained_types.clone())),
                list_subprograms: list_subprograms
                    .as_ref()
                    .map(|list_subprograms| self.resolve_metadata(list_subprograms.clone())),
                global_variables: global_variables
                    .as_ref()
                    .map(|global_variables| self.resolve_metadata(global_variables.clone())),
                imported_entries: imported_entries
                    .as_ref()
                    .map(|imported_entries| self.resolve_metadata(imported_entries.clone())),
            }),
            internal_bitcode::blocks::metadata::Metadata::File {
                distinct,
                file,
                directory,
                checksum_kind,
                checksum,
                source,
            } => bitcode::reference::Reference::new(bitcode::metadata::Metadata::File {
                id: MetadataID::new(),
                distinct: *distinct,
                file: self.resolve_metadata(file.clone()),
                directory: self.resolve_metadata(directory.clone()),
                checksum_kind: checksum_kind
                    .as_ref()
                    .map(|checksum_kind| checksum_kind.clone()),
                checksum: checksum
                    .as_ref()
                    .map(|checksum| self.resolve_metadata(checksum.clone())),
                source: source
                    .as_ref()
                    .map(|source| self.resolve_metadata(source.clone())),
            }),
            internal_bitcode::blocks::metadata::Metadata::Node { distinct, values } => {
                // XXX: LLVM IR seems to allow self references... we don't oO
                bitcode::reference::Reference::new(bitcode::metadata::Metadata::Node {
                    id: MetadataID::new(),
                    distinct: distinct.clone(),
                    values: values
                        .iter()
                        .cloned()
                        .filter(|value| value.as_ptr() != internal_reference.as_ptr())
                        .map(|value| self.resolve_metadata(value))
                        .collect(),
                })
            }
            internal_bitcode::blocks::metadata::Metadata::Name { .. } => todo!(),
            internal_bitcode::blocks::metadata::Metadata::NamedNode { values } => {
                bitcode::reference::Reference::new(bitcode::metadata::Metadata::NamedNode {
                    id: MetadataID::new(),
                    values: values
                        .iter()
                        .cloned()
                        .map(|value| self.resolve_metadata(value))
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
            } => bitcode::reference::Reference::new(bitcode::metadata::Metadata::Subprogram {
                id: MetadataID::new(),
                distinct: *distinct,
                scope: self.resolve_metadata(scope.clone()),
                name: self.resolve_metadata(name.clone()),
                linkage_name: linkage_name
                    .as_ref()
                    .map(|linkage_name| self.resolve_metadata(linkage_name.clone())),
                file: file
                    .as_ref()
                    .map(|file| self.resolve_metadata(file.clone())),
                line: *line,
                ty: ty.as_ref().map(|ty| self.resolve_metadata(ty.clone())),
            }),
            internal_bitcode::blocks::metadata::Metadata::BasicType {
                distinct,
                tag,
                name,
                size,
                alignment,
                encoding,
                debug_info_flag,
            } => bitcode::reference::Reference::new(bitcode::metadata::Metadata::BasicType {
                id: MetadataID::new(),
                distinct: *distinct,
                tag: tag.clone(),
                name: self.resolve_metadata(name.clone()),
                size: *size,
                alignment: *alignment,
                encoding: encoding.clone(),
                debug_info_flag: debug_info_flag.clone(),
            }),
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
            } => bitcode::reference::Reference::new(bitcode::metadata::Metadata::DerivedType {
                id: MetadataID::new(),
                distinct: *distinct,
                tag: tag.clone(),
                name: name
                    .as_ref()
                    .map(|name| self.resolve_metadata(name.clone())),
                file: file
                    .as_ref()
                    .map(|file| self.resolve_metadata(file.clone())),
                line: *line,
                scope: scope
                    .as_ref()
                    .map(|scope| self.resolve_metadata(scope.clone())),
                base_ty: base_ty
                    .as_ref()
                    .map(|base_ty| self.resolve_metadata(base_ty.clone())),
                size: *size,
                alignment: *alignment,
                offset: *offset,
                debug_info_flag: debug_info_flag.clone(),
                extra_data: extra_data
                    .as_ref()
                    .map(|extra_data| self.resolve_metadata(extra_data.clone())),
                address_space: address_space.clone(),
                annotations: annotations
                    .as_ref()
                    .map(|annotations| self.resolve_metadata(annotations.clone())),
            }),
            internal_bitcode::blocks::metadata::Metadata::SubroutineType {
                distinct,
                debug_info_flag,
                ty,
                cc,
            } => bitcode::reference::Reference::new(bitcode::metadata::Metadata::SubroutineType {
                id: MetadataID::new(),
                distinct: *distinct,
                debug_info_flag: debug_info_flag.clone(),
                ty: self.resolve_metadata(ty.clone()),
                cc: cc.clone(),
            }),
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
            } => bitcode::reference::Reference::new(bitcode::metadata::Metadata::LocalVariable {
                id: MetadataID::new(),
                distinct: *distinct,
                scope: scope
                    .as_ref()
                    .map(|scope| self.resolve_metadata(scope.clone())),
                name: self.resolve_metadata(name.clone()),
                arg_nr: *arg_nr,
                file: file
                    .as_ref()
                    .map(|file| self.resolve_metadata(file.clone())),
                line: *line,
                ty: ty.as_ref().map(|ty| self.resolve_metadata(ty.clone())),
                debug_info_flag: debug_info_flag.clone(),
                alignment: *alignment,
                annotations: annotations
                    .as_ref()
                    .map(|annotations| self.resolve_metadata(annotations.clone())),
            }),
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
            } => bitcode::reference::Reference::new(bitcode::metadata::Metadata::LexicalBlock {
                id: MetadataID::new(),
                distinct: *distinct,
                scope: scope
                    .as_ref()
                    .map(|metadata| self.resolve_metadata(metadata.clone())),
                file: file
                    .as_ref()
                    .map(|metadata| self.resolve_metadata(metadata.clone())),
                line: *line,
                column: *column,
            }),
            internal_bitcode::blocks::metadata::Metadata::DebugLocation {
                line,
                column,
                scope,
            } => bitcode::reference::Reference::new(bitcode::metadata::Metadata::DebugLocation {
                id: MetadataID::new(),
                line: *line,
                column: *column,
                scope: self.resolve_metadata(scope.clone()),
            }),
            internal_bitcode::blocks::metadata::Metadata::Subrange {
                distinct,
                count,
                lower_bound,
                upper_bound,
                stride,
            } => bitcode::reference::Reference::new(bitcode::metadata::Metadata::Subrange {
                id: MetadataID::new(),
                distinct: *distinct,
                count: self.resolve_metadata(count.clone()),
                lower_bound: lower_bound
                    .as_ref()
                    .map(|metadata| self.resolve_metadata(metadata.clone())),
                upper_bound: upper_bound
                    .as_ref()
                    .map(|metadata| self.resolve_metadata(metadata.clone())),
                stride: stride
                    .as_ref()
                    .map(|metadata| self.resolve_metadata(metadata.clone())),
            }),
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
                flag,
                elements,
                runtime_language,
                vtable_holder,
                template_parameters,
                identifier,
            } => bitcode::reference::Reference::new(bitcode::metadata::Metadata::CompositeType {
                id: MetadataID::new(),
                distinct: *distinct,
                tag: tag.clone(),
                name: name
                    .as_ref()
                    .map(|metadata| self.resolve_metadata(metadata.clone())),
                file: file
                    .as_ref()
                    .map(|metadata| self.resolve_metadata(metadata.clone())),
                line: *line,
                scope: scope
                    .as_ref()
                    .map(|metadata| self.resolve_metadata(metadata.clone())),
                base_ty: base_ty
                    .as_ref()
                    .map(|metadata| self.resolve_metadata(metadata.clone())),
                size: *size,
                alignment: *alignment,
                offset: *offset,
                flag: flag.clone(),
                elements: elements
                    .as_ref()
                    .map(|metadata| self.resolve_metadata(metadata.clone())),
                runtime_language: runtime_language
                    .as_ref()
                    .map(|metadata| self.resolve_metadata(metadata.clone())),
                vtable_holder: vtable_holder
                    .as_ref()
                    .map(|metadata| self.resolve_metadata(metadata.clone())),
                template_parameters: template_parameters
                    .as_ref()
                    .map(|metadata| self.resolve_metadata(metadata.clone())),
                identifier: identifier
                    .as_ref()
                    .map(|metadata| self.resolve_metadata(metadata.clone())),
            }),
            internal_bitcode::blocks::metadata::Metadata::Location {
                line,
                column,
                scope,
                inlined_at,
            } => bitcode::reference::Reference::new(bitcode::metadata::Metadata::Location {
                id: MetadataID::new(),
                line: *line,
                column: *column,
                scope: self.resolve_metadata(scope.clone()),
                inlined_at: inlined_at
                    .as_ref()
                    .map(|metadata| self.resolve_metadata(metadata.clone())),
            }),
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
            } => bitcode::reference::Reference::new(bitcode::metadata::Metadata::GlobalVar {
                id: MetadataID::new(),
                distinct: *distinct,
                scope: scope
                    .as_ref()
                    .map(|metadata| self.resolve_metadata(metadata.clone())),
                name: name
                    .as_ref()
                    .map(|metadata| self.resolve_metadata(metadata.clone())),
                linkage_name: linkage_name
                    .as_ref()
                    .map(|metadata| self.resolve_metadata(metadata.clone())),
                file: file
                    .as_ref()
                    .map(|metadata| self.resolve_metadata(metadata.clone())),
                line: *line,
                ty: ty
                    .as_ref()
                    .map(|metadata| self.resolve_metadata(metadata.clone())),
                local: *local,
                definition: *definition,
                declaration: declaration
                    .as_ref()
                    .map(|metadata| self.resolve_metadata(metadata.clone())),
                template_parameters: template_parameters
                    .as_ref()
                    .map(|metadata| self.resolve_metadata(metadata.clone())),
                alignment: *alignment,
                annotations: annotations
                    .as_ref()
                    .map(|metadata| self.resolve_metadata(metadata.clone())),
            }),
            internal_bitcode::blocks::metadata::Metadata::GlobalVarExpr {
                distinct,
                variable,
                expression,
            } => bitcode::reference::Reference::new(bitcode::metadata::Metadata::GlobalVarExpr {
                id: MetadataID::new(),
                distinct: *distinct,
                variable: self.resolve_metadata(variable.clone()),
                expression: self.resolve_metadata(expression.clone()),
            }),
        };

        let previous = self.metadata.insert(
            LookupWrapper::new(internal_reference.clone()),
            reference.clone(),
        );
        assert!(previous.is_none());

        return reference;
    }
}
