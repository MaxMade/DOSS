use std::fmt::Display;

use crate::bitcode::r#type::{self as ty, Typed};
use crate::interpreter::value::AsPtr;
use crate::interpreter::value::Value;

/// Array value.
#[derive(Debug, Clone)]
pub struct ArrayValue {
    /// Pointer to value.
    pub ptr: *mut *const u8,

    /// Value type.
    pub ty: ty::TypeRef,

    /// Last read values.
    pub vals: Vec<Value>,
}

impl Display for ArrayValue {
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

impl Typed for ArrayValue {
    fn typed(&self) -> crate::bitcode::r#type::TypeRef {
        self.ty.clone()
    }
}

impl AsPtr for ArrayValue {
    fn as_ptr(&self) -> *const u8 {
        self.ptr.cast()
    }
}
