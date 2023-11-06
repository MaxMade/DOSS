//! Resolve types.

use alloc::vec::Vec;

use crate::bitcode;
use crate::bitcode::r#type::TypeRef;
use crate::bitcode::reference::Reference;

use crate::internal_bitcode;
use crate::internal_bitcode::blocks::r#type::TypeInternalRef;
use crate::resolve::resolver::BitcodeResolver;

use crate::resolve::resolver::LookupWrapper;

impl BitcodeResolver {
    pub(in crate::resolve) fn create_and_resolve_type(
        &mut self,
        internal_reference: TypeInternalRef,
    ) -> TypeRef {
        log::trace!(
            "Resolving {} (@{:p})",
            internal_reference,
            internal_reference.as_ptr()
        );
        if let Some(reference) = self
            .types
            .get(&LookupWrapper::new(internal_reference.clone()))
        {
            return reference.clone();
        }

        let reference = match &*internal_reference.as_ref() {
            internal_bitcode::blocks::r#type::Type::__UNINITIALIZED => {
                panic!("Unable to resolve Type::__UNINITIALIZED")
            }
            internal_bitcode::blocks::r#type::Type::Numentry { .. } => {
                panic!("Unable to resolve Type::Numentry")
            }
            internal_bitcode::blocks::r#type::Type::Void => {
                Reference::new(bitcode::r#type::Type::Void)
            }
            internal_bitcode::blocks::r#type::Type::Float => {
                Reference::new(bitcode::r#type::Type::Float)
            }
            internal_bitcode::blocks::r#type::Type::Double => {
                Reference::new(bitcode::r#type::Type::Double)
            }
            internal_bitcode::blocks::r#type::Type::Label => {
                Reference::new(bitcode::r#type::Type::Label)
            }
            internal_bitcode::blocks::r#type::Type::Opaque { name } => {
                Reference::new(bitcode::r#type::Type::Opaque { name: name.clone() })
            }
            internal_bitcode::blocks::r#type::Type::Integer { width } => {
                Reference::new(bitcode::r#type::Type::Integer { width: *width })
            }
            internal_bitcode::blocks::r#type::Type::Pointer { ty, addr_space } => {
                let ty = self.resolve_type(ty.clone());
                Reference::new(bitcode::r#type::Type::Pointer {
                    ty,
                    addr_space: *addr_space,
                })
            }
            internal_bitcode::blocks::r#type::Type::Array { len, ty } => {
                let ty = self.resolve_type(ty.clone());
                Reference::new(bitcode::r#type::Type::Array { ty, len: *len })
            }
            internal_bitcode::blocks::r#type::Type::Metadata => {
                Reference::new(bitcode::r#type::Type::Metadata)
            }
            internal_bitcode::blocks::r#type::Type::Struct { name, packed, tys } => {
                let tys: Vec<_> = tys.iter().map(|ty| self.resolve_type(ty.clone())).collect();
                Reference::new(bitcode::r#type::Type::Struct {
                    name: name.clone(),
                    packed: *packed,
                    tys,
                })
            }
            internal_bitcode::blocks::r#type::Type::Function {
                variadic,
                ret_ty,
                param_tys,
            } => {
                let ret_ty = self.resolve_type(ret_ty.clone());
                let param_tys: Vec<_> = param_tys
                    .iter()
                    .map(|ty| self.resolve_type(ty.clone()))
                    .collect();
                Reference::new(bitcode::r#type::Type::Function {
                    variadic: *variadic,
                    ret_ty,
                    param_tys,
                })
            }
            internal_bitcode::blocks::r#type::Type::OpaquePointer { addr_space } => {
                Reference::new(bitcode::r#type::Type::OpaquePointer {
                    addr_space: *addr_space,
                })
            }
        };

        let previous = self.types.insert(
            LookupWrapper::new(internal_reference.clone()),
            reference.clone(),
        );
        assert!(previous.is_none());

        return reference;
    }
}
