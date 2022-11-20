use core::fmt::Display;

use crate::bitcode::blocks::r#type::{self as ty, Typed};
use crate::interpreter::values::value::AsPtr;
use crate::stringify_address;

/// Pointer value.
#[derive(Debug, Clone)]
pub struct PointerValue {
    /// Pointer to value.
    pub ptr: *mut *mut u8,

    /// Value type.
    pub ty: ty::TypeRef,

    /// Last read value.
    pub val: *mut u8,
}

impl PointerValue {
    /// Create a new `PointerValue`.
    ///
    /// * `ptr`: Pointer to beginning of allocated memory.
    /// * `ty`: Type associated with value.
    ///
    /// # Caution
    /// This functions assumes that the allocated memory region is large for writing the associated
    /// value.
    pub fn new(ptr: *mut u8, ty: ty::TypeRef) -> Self {
        let val: *mut u8 = std::ptr::null_mut();
        Self {
            ptr: ptr.cast(),
            ty,
            val,
        }
    }
}

impl Display for PointerValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}(@{})",
            stringify_address!(self.val),
            stringify_address!(self.ptr)
        )
    }
}

impl Typed for PointerValue {
    fn typed(&self) -> crate::bitcode::blocks::r#type::TypeRef {
        self.ty.clone()
    }
}

impl AsPtr for PointerValue {
    fn as_ptr(&self) -> *const u8 {
        self.ptr.cast()
    }
}
