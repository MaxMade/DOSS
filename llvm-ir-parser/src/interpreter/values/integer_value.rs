use core::fmt::Display;

use crate::bitcode::blocks::r#type::{self as ty, Typed};
use crate::interpreter::values::value::AsPtr;
use crate::stringify_address;

/// Boolean value.
#[derive(Debug, Clone)]
pub struct BoolValue {
    /// Pointer to value.
    pub ptr: *mut bool,

    /// Value type.
    pub ty: ty::TypeRef,

    /// Last read value.
    pub val: bool,
}

impl BoolValue {
    /// Create a new `BoolValue`.
    ///
    /// * `ptr`: Pointer to beginning of allocated memory.
    /// * `ty`: Type associated with value.
    ///
    /// # Caution
    /// This functions assumes that the allocated memory region is large for writing the associated
    /// value.
    pub fn new(ptr: *mut bool, ty: ty::TypeRef) -> Self {
        Self {
            ptr,
            ty,
            val: bool::default(),
        }
    }
}

impl Display for BoolValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}(@{})", self.val, stringify_address!(self.ptr))
    }
}

impl Typed for BoolValue {
    fn typed(&self) -> crate::bitcode::blocks::r#type::TypeRef {
        self.ty.clone()
    }
}

impl AsPtr for BoolValue {
    fn as_ptr(&self) -> *const u8 {
        self.ptr.cast()
    }
}

/// 8 bit integer value.
#[derive(Debug, Clone)]
pub struct Int8Value {
    /// Pointer to value.
    pub ptr: *mut i8,

    /// Value type.
    pub ty: ty::TypeRef,

    /// Last read value.
    pub val: i8,
}

impl Int8Value {
    /// Create a new `Int8Value`.
    ///
    /// * `ptr`: Pointer to beginning of allocated memory.
    /// * `ty`: Type associated with value.
    ///
    /// # Caution
    /// This functions assumes that the allocated memory region is large for writing the associated
    /// value.
    pub fn new(ptr: *mut i8, ty: ty::TypeRef) -> Self {
        Self {
            ptr,
            ty,
            val: i8::default(),
        }
    }
}

impl Display for Int8Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}(@{})", self.val, stringify_address!(self.ptr))
    }
}

impl Typed for Int8Value {
    fn typed(&self) -> crate::bitcode::blocks::r#type::TypeRef {
        self.ty.clone()
    }
}

impl AsPtr for Int8Value {
    fn as_ptr(&self) -> *const u8 {
        self.ptr.cast()
    }
}

/// 16 bit integer value.
#[derive(Debug, Clone)]
pub struct Int16Value {
    /// Pointer to value.
    pub ptr: *mut i16,

    /// Value type.
    pub ty: ty::TypeRef,

    /// Last read value.
    pub val: i16,
}

impl Int16Value {
    /// Create a new `Int16Value`.
    ///
    /// * `ptr`: Pointer to beginning of allocated memory.
    /// * `ty`: Type associated with value.
    ///
    /// # Caution
    /// This functions assumes that the allocated memory region is large for writing the associated
    /// value.
    pub fn new(ptr: *mut i16, ty: ty::TypeRef) -> Self {
        Self {
            ptr,
            ty,
            val: i16::default(),
        }
    }
}

impl Display for Int16Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}(@{})", self.val, stringify_address!(self.ptr))
    }
}

impl Typed for Int16Value {
    fn typed(&self) -> crate::bitcode::blocks::r#type::TypeRef {
        self.ty.clone()
    }
}

impl AsPtr for Int16Value {
    fn as_ptr(&self) -> *const u8 {
        self.ptr.cast()
    }
}

/// 32 bit integer value.
#[derive(Debug, Clone)]
pub struct Int32Value {
    /// Pointer to value.
    pub ptr: *mut i32,

    /// Value type.
    pub ty: ty::TypeRef,

    /// Last read value.
    pub val: i32,
}

impl Int32Value {
    /// Create a new `Int32Value`.
    ///
    /// * `ptr`: Pointer to beginning of allocated memory.
    /// * `ty`: Type associated with value.
    ///
    /// # Caution
    /// This functions assumes that the allocated memory region is large for writing the associated
    /// value.
    pub fn new(ptr: *mut i32, ty: ty::TypeRef) -> Self {
        Self {
            ptr,
            ty,
            val: i32::default(),
        }
    }
}

impl Display for Int32Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}(@{})", self.val, stringify_address!(self.ptr))
    }
}

impl Typed for Int32Value {
    fn typed(&self) -> crate::bitcode::blocks::r#type::TypeRef {
        self.ty.clone()
    }
}

impl AsPtr for Int32Value {
    fn as_ptr(&self) -> *const u8 {
        self.ptr.cast()
    }
}

/// 64 bit integer value.
#[derive(Debug, Clone)]
pub struct Int64Value {
    /// Pointer to value.
    pub ptr: *mut i64,

    /// Value type.
    pub ty: ty::TypeRef,

    /// Last read value.
    pub val: i64,
}

impl Int64Value {
    /// Create a new `Int64Value`.
    ///
    /// * `ptr`: Pointer to beginning of allocated memory.
    /// * `ty`: Type associated with value.
    ///
    /// # Caution
    /// This functions assumes that the allocated memory region is large for writing the associated
    /// value.
    pub fn new(ptr: *mut i64, ty: ty::TypeRef) -> Self {
        Self {
            ptr,
            ty,
            val: i64::default(),
        }
    }
}

impl Display for Int64Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}(@{})", self.val, stringify_address!(self.ptr))
    }
}

impl Typed for Int64Value {
    fn typed(&self) -> crate::bitcode::blocks::r#type::TypeRef {
        self.ty.clone()
    }
}

impl AsPtr for Int64Value {
    fn as_ptr(&self) -> *const u8 {
        self.ptr.cast()
    }
}
