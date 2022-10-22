use std::fmt::Display;

use crate::bitcode::r#type::{self as ty, Typed};
use crate::interpreter::value::AsPtr;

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

impl Display for BoolValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}(@{:#18x}", self.val, self.ptr as u64)
    }
}

impl Typed for BoolValue {
    fn typed(&self) -> crate::bitcode::r#type::TypeRef {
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

impl Display for Int8Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}(@{:#18x}", self.val, self.ptr as u64)
    }
}

impl Typed for Int8Value {
    fn typed(&self) -> crate::bitcode::r#type::TypeRef {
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

impl Display for Int16Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}(@{:#18x}", self.val, self.ptr as u64)
    }
}

impl Typed for Int16Value {
    fn typed(&self) -> crate::bitcode::r#type::TypeRef {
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

impl Display for Int32Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}(@{:#18x}", self.val, self.ptr as u64)
    }
}

impl Typed for Int32Value {
    fn typed(&self) -> crate::bitcode::r#type::TypeRef {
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

impl Display for Int64Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}(@{:#18x}", self.val, self.ptr as u64)
    }
}

impl Typed for Int64Value {
    fn typed(&self) -> crate::bitcode::r#type::TypeRef {
        self.ty.clone()
    }
}

impl AsPtr for Int64Value {
    fn as_ptr(&self) -> *const u8 {
        self.ptr.cast()
    }
}
