//! Resolve operands.

use crate::bitcode;
use crate::bitcode::operand::OperandRef;

use crate::internal_bitcode::operand::OperandInternalRef;
use crate::resolve::resolver::BitcodeResolver;

use crate::resolve::resolver::LookupWrapper;

impl BitcodeResolver {
    pub(in crate::resolve) fn create_and_resolve_operand(
        &mut self,
        internal_reference: OperandInternalRef,
    ) -> OperandRef {
        log::trace!(
            "Resolving {} (@{:p})",
            internal_reference,
            internal_reference.as_ptr()
        );
        if let Some(reference) = self
            .operands
            .get(&LookupWrapper::new(internal_reference.clone()))
        {
            return reference.clone();
        }

        let reference = match &*internal_reference.as_ref() {
            crate::internal_bitcode::operand::Operand::__UNINITIALIZED => {
                panic!("Unable to resolve Operand::__UNINITIALIZED")
            }
            crate::internal_bitcode::operand::Operand::Constant(constant) => OperandRef::new(
                bitcode::operand::Operand::Constant(self.resolve_constant(constant.clone())),
            ),
            crate::internal_bitcode::operand::Operand::Function(function) => {
                OperandRef::new(bitcode::operand::Operand::Function(
                    self.resolve_function_operand(function.clone()),
                ))
            }
            crate::internal_bitcode::operand::Operand::GlobalVariable(global_variable) => {
                OperandRef::new(bitcode::operand::Operand::GlobalVariable(
                    self.resolve_global_variable(global_variable.clone()),
                ))
            }
            crate::internal_bitcode::operand::Operand::LocalVariable(local_variable) => {
                OperandRef::new(bitcode::operand::Operand::LocalVariable(
                    self.resolve_local_variable(local_variable.clone()),
                ))
            }
        };

        if let Some(_) = self.operands.insert(
            LookupWrapper::new(internal_reference.clone()),
            reference.clone(),
        ) {
            panic!(
                "While resolving, found previous definition for {} (@{:p})",
                internal_reference,
                internal_reference.as_ptr()
            );

            // log::warn!(
            //     "While resolving, found previous definition for {} (@{:p})",
            //     internal_reference,
            //     internal_reference.as_ptr()
            // );
        }

        return reference;
    }
}
