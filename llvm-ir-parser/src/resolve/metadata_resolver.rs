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
            internal_bitcode::blocks::metadata::Metadata::Uninitialized => todo!(),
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
            internal_bitcode::blocks::metadata::Metadata::CompileUnit { .. } => todo!(),
            internal_bitcode::blocks::metadata::Metadata::File { .. } => todo!(),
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
