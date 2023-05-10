use core::fmt::Display;

use alloc::string::String;
use alloc::string::ToString;
use alloc::vec::Vec;

use crate::bitcode::blocks::r#type::{self as ty, Typed};
use crate::interpreter::values::value::AsPtr;
use crate::interpreter::values::value::Value;

/// Array value.
#[derive(Debug, Clone)]
pub struct ArrayValue {
    /// Pointer to value.
    pub ptr: *mut u8,

    /// Value type.
    pub ty: ty::TypeRef,

    /// Last read values.
    pub vals: Vec<Value>,
}

impl ArrayValue {
    /// Create a new `ArrayValue`.
    ///
    /// * `ptr`: Pointer to beginning of allocated memory.
    /// * `ty`: Type associated with value.
    ///
    /// # Caution
    /// This functions assumes that the allocated memory region is large for writing the associated
    /// value.
    pub fn new(ptr: *mut u8, ty: ty::TypeRef) -> Self {
        let (len, element_ty) = match &*ty.as_ref() {
            ty::Type::Array { len, ty } => (*len, ty.clone()),
            _ => {
                panic!("Invalid type: Non array type for ArrayValue!");
            }
        };

        let mut vals = Vec::new();
        for i in 0..len {
            let drag: *mut u8 = unsafe { ptr.add(ty.as_ref().offset_of(i).unwrap()).cast() };
            vals.push(Value::new(drag.cast(), element_ty.clone()));
        }

        Self { ptr, ty, vals }
    }
}

impl Display for ArrayValue {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "array [{}](@{:p}",
            self.vals
                .iter()
                .map(|e| e.to_string())
                .collect::<Vec<String>>()
                .join(", "),
            self.ptr
        )
    }
}

impl Typed for ArrayValue {
    fn typed(&self) -> crate::bitcode::blocks::r#type::TypeRef {
        self.ty.clone()
    }
}

impl AsPtr for ArrayValue {
    fn as_ptr(&self) -> *const u8 {
        self.ptr.cast()
    }
}
