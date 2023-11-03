//! Resolves constants.

use crate::bitcode;
use crate::bitcode::constant::ConstantRef;
use crate::bitcode::reference::Reference;

use crate::internal_bitcode;
use crate::internal_bitcode::blocks::constant::ConstantInternalRef;
use crate::resolve::resolver::BitcodeResolver;

use crate::resolve::resolver::LookupWrapper;

impl BitcodeResolver {
    pub(in crate::resolve) fn create_and_resolve_constant(
        &mut self,
        internal_reference: ConstantInternalRef,
    ) -> ConstantRef {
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
            internal_bitcode::blocks::constant::Constant::Aggregate { .. } => {
                todo!("TODO: Implement conversion of ConstantAggregate");
            }
            internal_bitcode::blocks::constant::Constant::String { ty, value } => {
                Reference::new(bitcode::constant::Constant::String {
                    ty: self.resolve_type(ty.clone()),
                    value: value.clone(),
                })
            }
            internal_bitcode::blocks::constant::Constant::CeBinop { .. } => {
                todo!("TODO: Implement conversion of Constant::CeBinop");
            }
            internal_bitcode::blocks::constant::Constant::CeCast { .. } => {
                todo!("TODO: Implement conversion of Constant::CeCast");
            }
            internal_bitcode::blocks::constant::Constant::CeInboundsGep { .. } => {
                todo!("TODO: Implement conversion of Constant::CeInboundsGep");
            }
            internal_bitcode::blocks::constant::Constant::Data { .. } => {
                todo!("TODO: Implement conversion of Constant::CeBinop");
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

        let previous = self.constants.insert(
            LookupWrapper::new(internal_reference.clone()),
            reference.clone(),
        );
        assert!(previous.is_none());

        return reference;
    }
}
