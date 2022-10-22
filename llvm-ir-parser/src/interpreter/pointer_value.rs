use std::fmt::Display;

use crate::bitcode::r#type::{self as ty, Typed};
use crate::interpreter::value::AsPtr;

/// Pointer value.
#[derive(Debug, Clone)]
pub struct PointerValue {
    /// Pointer to value.
    pub ptr: *mut *const u8,

    /// Value type.
    pub ty: ty::TypeRef,

    /// Last read value.
    pub val: *const u8,
}

impl Display for PointerValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:#18x}(@{:#18x}", self.val as u64, self.ptr as u64)
    }
}

impl Typed for PointerValue {
    fn typed(&self) -> crate::bitcode::r#type::TypeRef {
        self.ty.clone()
    }
}

impl AsPtr for PointerValue {
    fn as_ptr(&self) -> *const u8 {
        self.ptr.cast()
    }
}
