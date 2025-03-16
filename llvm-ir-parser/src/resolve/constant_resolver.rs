//! Resolves constants.

use crate::bitcode;
use crate::bitcode::constant::ConstantRef;
use crate::bitcode::reference::Reference;

use crate::internal_bitcode;
use crate::internal_bitcode::bitcode::Bitcode as InternalBitcode;
use crate::internal_bitcode::blocks::constant::ConstantInternalRef;
use crate::resolve::resolver::BitcodeResolver;

use crate::resolve::resolver::LookupWrapper;

impl BitcodeResolver {
    pub(in crate::resolve) fn create_and_resolve_constant(
        &mut self,
        internal_bitcode: &InternalBitcode,
        internal_reference: ConstantInternalRef,
    ) -> ConstantRef {
        log::trace!(
            "Resolving {} (@{:p})",
            internal_reference,
            internal_reference.as_ptr()
        );
        if let Some(reference) = self
            .constants
            .get(&LookupWrapper::new(internal_reference.clone()))
        {
            return reference.clone();
        }

        let reference = match &*internal_reference.as_ref() {
            internal_bitcode::blocks::constant::Constant::SetType { .. } => {
                panic!("Unable to resolve Constant::SetType")
            }
            internal_bitcode::blocks::constant::Constant::Null { ty } => {
                Reference::new(bitcode::constant::Constant::Null {
                    ty: self.resolve_type(ty.clone()),
                })
            }
            internal_bitcode::blocks::constant::Constant::Undef { ty } => {
                Reference::new(bitcode::constant::Constant::Undef {
                    ty: self.resolve_type(ty.clone()),
                })
            }
            internal_bitcode::blocks::constant::Constant::Poison { ty } => {
                Reference::new(bitcode::constant::Constant::Poison {
                    ty: self.resolve_type(ty.clone()),
                })
            }
            internal_bitcode::blocks::constant::Constant::Integer { ty, value } => {
                Reference::new(bitcode::constant::Constant::Integer {
                    ty: self.resolve_type(ty.clone()),
                    value: *value,
                })
            }
            internal_bitcode::blocks::constant::Constant::Float { ty, value } => {
                Reference::new(bitcode::constant::Constant::Float {
                    ty: self.resolve_type(ty.clone()),
                    value: *value,
                })
            }
            internal_bitcode::blocks::constant::Constant::Aggregate { ty, values } => {
                Reference::new(bitcode::constant::Constant::Aggregate {
                    ty: self.resolve_type(ty.clone()),
                    values: values
                        .iter()
                        .map(|value| self.resolve_operand(internal_bitcode, value.clone()))
                        .collect(),
                })
            }
            internal_bitcode::blocks::constant::Constant::String { ty, value } => {
                Reference::new(bitcode::constant::Constant::String {
                    ty: self.resolve_type(ty.clone()),
                    value: value.clone(),
                })
            }
            internal_bitcode::blocks::constant::Constant::CeBinop {
                opcode,
                left_src_operand,
                right_src_operand,
            } => Reference::new(bitcode::constant::Constant::CeBinop {
                opcode: opcode.clone(),
                left_src_operand: self.resolve_operand(internal_bitcode, left_src_operand.clone()),
                right_src_operand: self
                    .resolve_operand(internal_bitcode, right_src_operand.clone()),
            }),
            internal_bitcode::blocks::constant::Constant::CeCast {
                opcode,
                ty,
                operand,
            } => Reference::new(bitcode::constant::Constant::CeCast {
                opcode: opcode.clone(),
                ty: self.resolve_type(ty.clone()),
                operand: self.resolve_operand(internal_bitcode, operand.clone()),
            }),
            internal_bitcode::blocks::constant::Constant::CeGep {
                ty,
                base_ty,
                src_operand,
                offsets,
            } => Reference::new(bitcode::constant::Constant::CeGep {
                ty: self.resolve_type(ty.clone()),
                base_ty: self.resolve_type(base_ty.clone()),
                src_operand: self.resolve_operand(internal_bitcode, src_operand.clone()),
                offsets: offsets
                    .iter()
                    .map(|offset| self.resolve_operand(internal_bitcode, offset.clone()))
                    .collect(),
            }),
            internal_bitcode::blocks::constant::Constant::CeInboundsGep {
                ty,
                base_ty,
                src_operand,
                offsets,
            } => Reference::new(bitcode::constant::Constant::CeInboundsGep {
                ty: self.resolve_type(ty.clone()),
                base_ty: self.resolve_type(base_ty.clone()),
                src_operand: self.resolve_operand(internal_bitcode, src_operand.clone()),
                offsets: offsets
                    .iter()
                    .map(|offset| self.resolve_operand(internal_bitcode, offset.clone()))
                    .collect(),
            }),
            internal_bitcode::blocks::constant::Constant::Data { ty, values } => {
                Reference::new(bitcode::constant::Constant::Data {
                    ty: self.resolve_type(ty.clone()),
                    values: values
                        .iter()
                        .map(|value| self.resolve_operand(internal_bitcode, value.clone()))
                        .collect(),
                })
            }
            internal_bitcode::blocks::constant::Constant::Inlineasm {
                ty,
                has_side_effects,
                is_align_stack,
                asm_dialect,
                can_throw,
                asm_string,
                constraints_string,
            } => Reference::new(bitcode::constant::Constant::Inlineasm {
                ty: self.resolve_type(ty.clone()),
                has_side_effects: *has_side_effects,
                is_align_stack: *is_align_stack,
                asm_dialect: *asm_dialect,
                can_throw: *can_throw,
                asm_string: asm_string.clone(),
                constraints_string: constraints_string.clone(),
            }),
        };

        self.constants.insert(
            LookupWrapper::new(internal_reference.clone()),
            reference.clone(),
        );

        return reference;
    }
}
