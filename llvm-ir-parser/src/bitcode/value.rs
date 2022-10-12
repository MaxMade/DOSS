use crate::bitcode::r#type::Typed;
use std::fmt::Display;
use std::rc::Rc;

use crate::bitcode::constant;
use crate::bitcode::operand;
use crate::bitcode::r#type as ty;
use crate::bitcode::reference;
use crate::error;

/// Value abstraction.
#[derive(Debug, PartialEq, Clone)]
pub enum Value {
    /// Integer value.
    Integer { ty: ty::TypeRef, value: isize },

    /// Floating point value.
    Float { ty: ty::TypeRef, value: f64 },

    /// Array of values.
    Array {
        ty: ty::TypeRef,
        values: Vec<ValueRef>,
    },

    /// Structured values
    Structure {
        ty: ty::TypeRef,
        values: Vec<ValueRef>,
    },

    /// Pointer (or function) value.
    Pointer {
        ty: ty::TypeRef,
        value: Option<ValueRef>,
    },
}

impl Eq for Value {}

impl Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Value::Integer { value, .. } => write!(f, "{}", value),
            Value::Float { value, .. } => write!(f, "{}", value),
            Value::Pointer { value, .. } => match value {
                Some(value) => {
                    let ptr = value.as_ptr();
                    write!(f, "0x{:064x}", ptr as usize)
                }
                None => {
                    write!(f, "0x{:064x}", 0)
                }
            },
            Value::Array { values, .. } => {
                let values: Vec<String> = values.iter().map(|e| e.to_string()).collect();
                write!(f, "[{}]", values.join(", "))
            }
            Value::Structure { values, .. } => {
                let values: Vec<String> = values.iter().map(|e| e.to_string()).collect();
                write!(f, "{{{}}}", values.join(", "))
            }
        }
    }
}

impl TryFrom<constant::ConstantRef> for Value {
    type Error = error::JitError;

    fn try_from(constant: constant::ConstantRef) -> Result<Self, error::JitError> {
        match &*constant.as_ref() {
            constant::Constant::Null { ty } => match &*ty.as_ref() {
                ty::Type::Float => Ok(Self::Float {
                    ty: ty.clone(),
                    value: 0.0,
                }),
                ty::Type::Double => Ok(Self::Float {
                    ty: ty.clone(),
                    value: 0.0,
                }),
                ty::Type::Integer { .. } => Ok(Self::Integer {
                    ty: ty.clone(),
                    value: 0,
                }),
                ty::Type::Pointer { .. } => Ok(Self::Pointer {
                    ty: ty.clone(),
                    value: None,
                }),
                ty::Type::Function { .. } => Ok(Self::Pointer {
                    ty: ty.clone(),
                    value: None,
                }),
                _ => {
                    let error = error::JitError::NonCompatibleType;
                    log::error!("Unable to convert {} to Value: {}", constant, error);
                    return Err(error);
                }
            },
            constant::Constant::Integer { ty, value } => Ok(Self::Integer {
                ty: ty.clone(),
                value: *value,
            }),
            constant::Constant::Float { ty, value } => Ok(Self::Float {
                ty: ty.clone(),
                value: *value,
            }),
            constant::Constant::Aggregate { .. } => {
                todo!("TODO: Implement Value::try_from({})", constant)
            }
            constant::Constant::CString { .. } => {
                todo!("TODO: Implement Value::try_from({})", constant)
            }
            _ => {
                let error = error::JitError::NonCompatibleType;
                log::error!("Unable to convert {} to Value: {}", constant, error);
                return Err(error);
            }
        }
    }
}

impl TryFrom<ty::TypeRef> for Value {
    type Error = error::JitError;

    fn try_from(ty: ty::TypeRef) -> Result<Self, error::JitError> {
        match &*ty.as_ref() {
            ty::Type::Float => Ok(Self::Float {
                ty: ty.clone(),
                value: 0.0,
            }),
            ty::Type::Double => Ok(Self::Float {
                ty: ty.clone(),
                value: 0.0,
            }),
            ty::Type::Integer { .. } => Ok(Self::Integer {
                ty: ty.clone(),
                value: 0,
            }),
            ty::Type::Pointer { .. } => Ok(Self::Pointer {
                ty: ty.clone(),
                value: None,
            }),
            ty::Type::Array { len, ty } => {
                let value = match Self::try_from(ty.clone()) {
                    Ok(value) => value,
                    Err(error) => {
                        log::error!("Unable to convert {} to Value: {}", ty, error);
                        return Err(error);
                    }
                };

                let values = (0..*len).map(|_e| ValueRef::new(value.clone())).collect();
                Ok(Self::Array {
                    ty: ty.clone(),
                    values,
                })
            }
            ty::Type::Struct { tys, .. } => {
                let mut values = Vec::new();
                for ty in tys.iter().cloned() {
                    match Self::try_from(ty.clone()) {
                        Ok(value) => values.push(ValueRef::new(value)),
                        Err(error) => {
                            log::error!("Unable to convert {} to Value: {}", ty, error);
                            return Err(error);
                        }
                    }
                }
                Ok(Self::Structure {
                    ty: ty.clone(),
                    values,
                })
            }
            _ => {
                let error = error::JitError::NonCompatibleType;
                log::error!("Unable to convert {} to Value: {}", ty, error);
                return Err(error);
            }
        }
    }
}

impl Typed for Value {
    /// Get value type.
    fn typed(&self) -> ty::TypeRef {
        match self {
            Value::Integer { ty, .. }
            | Value::Float { ty, .. }
            | Value::Array { ty, .. }
            | Value::Structure { ty, .. }
            | Value::Pointer { ty, .. } => {
                return ty.clone();
            }
        }
    }
}

/// Shared (mutable) value reference
pub type ValueRef = reference::Reference<Value>;
