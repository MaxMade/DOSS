//! Resolve operands.

use crate::bitcode;

use crate::internal_bitcode::bitcode::Bitcode as InternalBitcode;
use crate::internal_bitcode::operand::OperandInternalRef;
use crate::resolve::resolver::BitcodeResolver;

impl BitcodeResolver {
    pub(in crate::resolve) fn create_and_resolve_operand(
        &mut self,
        internal_bitcode: &InternalBitcode,
        internal_reference: OperandInternalRef,
    ) -> bitcode::operand::Operand {
        log::trace!(
            "Resolving {} (@{:p})",
            internal_reference,
            internal_reference.as_ptr()
        );

        return match &*internal_reference.as_ref() {
            crate::internal_bitcode::operand::Operand::Uninitialized => {
                panic!("Unable to resolve Operand::__UNINITIALIZED")
            }
            crate::internal_bitcode::operand::Operand::Constant(constant) => {
                bitcode::operand::Operand::Constant(
                    self.resolve_constant(internal_bitcode, constant.clone()),
                )
            }
            crate::internal_bitcode::operand::Operand::Function(function) => {
                bitcode::operand::Operand::Function(
                    self.resolve_function_operand(internal_bitcode, function.clone()),
                )
            }
            crate::internal_bitcode::operand::Operand::GlobalVariable(global_variable) => {
                bitcode::operand::Operand::GlobalVariable(
                    self.resolve_global_variable(internal_bitcode, global_variable.clone()),
                )
            }
            crate::internal_bitcode::operand::Operand::LocalVariable(local_variable) => {
                bitcode::operand::Operand::LocalVariable(
                    self.resolve_local_variable(internal_bitcode, local_variable.clone()),
                )
            }
            crate::internal_bitcode::operand::Operand::Metadata(metadata) => {
                bitcode::operand::Operand::Metadata(
                    self.resolve_metadata(internal_bitcode, metadata.clone()),
                )
            }
        };
    }
}
