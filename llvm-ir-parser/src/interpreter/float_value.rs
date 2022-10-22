use std::fmt::Display;

use crate::bitcode::r#type::{self as ty, Typed};
use crate::interpreter::value::AsPtr;

/// Float value.
#[derive(Debug, Clone)]
pub struct FloatValue {
    /// Pointer to value.
    pub ptr: *mut f32,

    /// Value type.
    pub ty: ty::TypeRef,

    /// Last read value.
    pub val: f32,
}

impl Display for FloatValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}(@{:#18x}", self.val, self.ptr as u64)
    }
}

impl Typed for FloatValue {
    fn typed(&self) -> crate::bitcode::r#type::TypeRef {
        self.ty.clone()
    }
}

impl AsPtr for FloatValue {
    fn as_ptr(&self) -> *const u8 {
        self.ptr.cast()
    }
}
