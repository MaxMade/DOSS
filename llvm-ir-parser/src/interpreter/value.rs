use crate::bitcode::r#type::Typed;
use std::fmt::Display;

use crate::interpreter::array_value;
use crate::interpreter::double_value;
use crate::interpreter::float_value;
use crate::interpreter::integer_value;
use crate::interpreter::pointer_value;
use crate::interpreter::struct_value;

/// Value abstraction.
#[derive(Debug, Clone)]
pub enum Value {
    FloatValue(float_value::FloatValue),
    DoubleValue(double_value::DoubleValue),
    BoolValue(integer_value::BoolValue),
    Int8Value(integer_value::Int8Value),
    Int16Value(integer_value::Int16Value),
    Int32Value(integer_value::Int32Value),
    Int64Value(integer_value::Int64Value),
    PointerValue(pointer_value::PointerValue),
    ArrayValue(array_value::ArrayValue),
    StructValue(struct_value::StructValue),
}

pub trait AsPtr {
    /// Get pointer to underlying value.
    fn as_ptr(&self) -> *const u8;
}

impl Eq for Value {}

impl Ord for Value {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.as_ptr().cmp(&other.as_ptr())
    }
}

impl PartialEq for Value {
    fn eq(&self, other: &Self) -> bool {
        self.as_ptr() == other.as_ptr()
    }

    fn ne(&self, other: &Self) -> bool {
        !self.eq(other)
    }
}

impl PartialOrd for Value {
    fn lt(&self, other: &Self) -> bool {
        self.as_ptr().lt(&other.as_ptr())
    }

    fn le(&self, other: &Self) -> bool {
        self.as_ptr().le(&other.as_ptr())
    }

    fn gt(&self, other: &Self) -> bool {
        self.as_ptr().gt(&other.as_ptr())
    }

    fn ge(&self, other: &Self) -> bool {
        self.as_ptr().ge(&other.as_ptr())
    }

    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.as_ptr().partial_cmp(&other.as_ptr())
    }
}

impl Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Value::FloatValue(value) => write!(f, "{}", value),
            Value::DoubleValue(value) => write!(f, "{}", value),
            Value::BoolValue(value) => write!(f, "{}", value),
            Value::Int8Value(value) => write!(f, "{}", value),
            Value::Int16Value(value) => write!(f, "{}", value),
            Value::Int32Value(value) => write!(f, "{}", value),
            Value::Int64Value(value) => write!(f, "{}", value),
            Value::PointerValue(value) => write!(f, "{}", value),
            Value::ArrayValue(value) => write!(f, "{}", value),
            Value::StructValue(value) => write!(f, "{}", value),
        }
    }
}

impl Typed for Value {
    fn typed(&self) -> crate::bitcode::r#type::TypeRef {
        match self {
            Value::FloatValue(value) => value.typed(),
            Value::DoubleValue(value) => value.typed(),
            Value::BoolValue(value) => value.typed(),
            Value::Int8Value(value) => value.typed(),
            Value::Int16Value(value) => value.typed(),
            Value::Int32Value(value) => value.typed(),
            Value::Int64Value(value) => value.typed(),
            Value::PointerValue(value) => value.typed(),
            Value::ArrayValue(value) => value.typed(),
            Value::StructValue(value) => value.typed(),
        }
    }
}

impl AsPtr for Value {
    fn as_ptr(&self) -> *const u8 {
        match self {
            Value::FloatValue(value) => value.as_ptr(),
            Value::DoubleValue(value) => value.as_ptr(),
            Value::BoolValue(value) => value.as_ptr(),
            Value::Int8Value(value) => value.as_ptr(),
            Value::Int16Value(value) => value.as_ptr(),
            Value::Int32Value(value) => value.as_ptr(),
            Value::Int64Value(value) => value.as_ptr(),
            Value::PointerValue(value) => value.as_ptr(),
            Value::ArrayValue(value) => value.as_ptr(),
            Value::StructValue(value) => value.as_ptr(),
        }
    }
}
