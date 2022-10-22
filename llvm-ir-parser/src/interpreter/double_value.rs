use std::fmt::Display;

use crate::bitcode::r#type::{self as ty, Typed};
use crate::interpreter::value::AsPtr;

/// Double value.
#[derive(Debug, Clone)]
pub struct DoubleValue {
    /// Pointer to value.
    pub ptr: *mut f64,

    /// Value type.
    pub ty: ty::TypeRef,

    /// Last read value.
    pub val: f64,
}

impl Display for DoubleValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}(@{:#18x}", self.val, self.ptr as u64)
    }
}

impl Typed for DoubleValue {
    fn typed(&self) -> crate::bitcode::r#type::TypeRef {
        self.ty.clone()
    }
}

impl AsPtr for DoubleValue {
    fn as_ptr(&self) -> *const u8 {
        self.ptr.cast()
    }
}
