use std::fmt::Display;

use crate::bitcode::r#type::{self as ty, Typed};
use crate::interpreter::value::AsPtr;
use crate::interpreter::value::Value;

/// Struct value.
#[derive(Debug, Clone)]
pub struct StructValue {
    /// Pointer to first member.
    pub ptr: *mut u8,

    /// Value type.
    pub ty: ty::TypeRef,

    /// Last read values.
    pub vals: Vec<Value>,
}

impl StructValue {
    /// Create a new `StructValue`.
    ///
    /// * `ptr`: Pointer to beginning of allocated memory.
    /// * `ty`: Type associated with value.
    ///
    /// # Caution
    /// This functions assumes that the allocated memory region is large for writing the associated
    /// value.
    pub fn new(ptr: *mut u8, ty: ty::TypeRef) -> Self {
        let mut drag = ptr;
        let member_tys = match &*ty.as_ref() {
            ty::Type::Struct {
                name: _,
                packed: _,
                tys,
            } => tys.clone(),
            _ => {
                panic!("Invalid type: Non struct type for StructValue!");
            }
        };

        let mut vals = Vec::new();
        for i in 0..member_tys.len() {
            vals.push(Value::new(drag.cast(), member_tys[i].clone()));
            drag = unsafe { ptr.add(ty.as_ref().offset_of(i).unwrap()).cast() };
        }

        Self { ptr, ty, vals }
    }
}

impl Display for StructValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "array [{}](@{:#18x}",
            self.vals
                .iter()
                .map(|e| e.to_string())
                .collect::<Vec<String>>()
                .join(", "),
            self.ptr as u64
        )
    }
}

impl Typed for StructValue {
    fn typed(&self) -> crate::bitcode::r#type::TypeRef {
        self.ty.clone()
    }
}

impl AsPtr for StructValue {
    fn as_ptr(&self) -> *const u8 {
        let ptr: *const u8 = self.ptr.cast();

        /* Short sanity check */
        if let Some(first_member) = self.vals.get(0) {
            assert_eq!(ptr, first_member.as_ptr());
        }

        ptr
    }
}
