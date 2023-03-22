use core::fmt::Display;

use crate::bitcode::blocks::r#type::{self as ty, Typed};
use crate::interpreter::values::value::AsPtr;
use crate::stringify_address;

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

impl FloatValue {
    /// Create a new `FloatValue`
    ///
    /// * `ptr`: Pointer to beginning of allocated memory.
    /// * `ty`: Type associated with value.
    ///
    /// # Caution
    /// This functions assumes that the allocated memory region is large for writing the associated
    /// value.
    pub fn new(ptr: *mut f32, ty: ty::TypeRef) -> Self {
        Self {
            ptr,
            ty,
            val: f32::default(),
        }
    }
}

impl Display for FloatValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}(@{})", self.val, stringify_address!(self.ptr))
    }
}

impl Typed for FloatValue {
    fn typed(&self) -> crate::bitcode::blocks::r#type::TypeRef {
        self.ty.clone()
    }
}

impl AsPtr for FloatValue {
    fn as_ptr(&self) -> *const u8 {
        self.ptr.cast()
    }
}
