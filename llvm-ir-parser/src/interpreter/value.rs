use std::fmt::Display;

use crate::bitcode::r#type::{self as ty, Typed};

/// Value Pointer
#[derive(Debug, Clone)]
pub struct Value {
    /// Pointer to value.
    pub ptr: *mut u8,
    /// Size of the allocated memory.
    pub size: usize,
    /// Value type.
    pub ty: ty::TypeRef,
}

impl Eq for Value {}

impl Ord for Value {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.ptr.cmp(&other.ptr)
    }
}

impl PartialEq for Value {
    fn eq(&self, other: &Self) -> bool {
        self.ptr == other.ptr
    }

    fn ne(&self, other: &Self) -> bool {
        !self.eq(other)
    }
}

impl PartialOrd for Value {
    fn lt(&self, other: &Self) -> bool {
        self.ptr.lt(&other.ptr)
    }

    fn le(&self, other: &Self) -> bool {
        self.ptr.le(&other.ptr)
    }

    fn gt(&self, other: &Self) -> bool {
        self.ptr.gt(&other.ptr)
    }

    fn ge(&self, other: &Self) -> bool {
        self.ptr.ge(&other.ptr)
    }

    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.ptr.partial_cmp(&other.ptr)
    }
}

impl Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "0x{:064}", self.ptr as usize)
    }
}

impl Typed for Value {
    fn typed(&self) -> ty::TypeRef {
        self.ty.clone()
    }
}
