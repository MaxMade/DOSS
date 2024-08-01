//! Resolve operands.

use crate::bitcode;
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
                bitcode::reference::Reference::new(bitcode::metadata::Metadata::Uninitialized)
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
                bitcode::reference::Reference::new(bitcode::metadata::Metadata::Node {
                    distinct: distinct.clone(),
                    values: values
                        .iter()
                        .cloned()
                        .map(|value| self.resolve_metadata(value))
                        .collect(),
                })
            }
            internal_bitcode::blocks::metadata::Metadata::Name { .. } => todo!(),
            internal_bitcode::blocks::metadata::Metadata::NamedNode { values } => {
                bitcode::reference::Reference::new(bitcode::metadata::Metadata::NamedNode {
                    values: values
                        .iter()
                        .cloned()
                        .map(|value| self.resolve_metadata(value))
                        .collect(),
                })
            }
            internal_bitcode::blocks::metadata::Metadata::Subprogram { .. } => todo!(),
            internal_bitcode::blocks::metadata::Metadata::BasicType { .. } => todo!(),
            internal_bitcode::blocks::metadata::Metadata::DerivedType { .. } => todo!(),
            internal_bitcode::blocks::metadata::Metadata::SubroutineType { .. } => todo!(),
            internal_bitcode::blocks::metadata::Metadata::LocalVariable { .. } => todo!(),
            internal_bitcode::blocks::metadata::Metadata::Expression { .. } => todo!(),
        };

        let previous = self.metadata.insert(
            LookupWrapper::new(internal_reference.clone()),
            reference.clone(),
        );
        assert!(previous.is_none());

        return reference;
    }
}
