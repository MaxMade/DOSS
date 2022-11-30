use crate::bitcode::blocks::constant;
use crate::bitcode::blocks::r#type::Typed;
use crate::bitcode::operand;
use crate::interpreter::interpreter;
use core::fmt::Display;

use crate::bitcode::blocks::r#type as ty;
use crate::interpreter::values::array_value;
use crate::interpreter::values::double_value;
use crate::interpreter::values::float_value;
use crate::interpreter::values::integer_value;
use crate::interpreter::values::pointer_value;
use crate::interpreter::values::struct_value;

use core::iter;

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

impl Value {
    /// Create a new `Value` from provided type.
    ///
    /// * `ptr`: Pointer to beginning of allocated memory.
    /// * `ty`: Type associated with value.
    ///
    /// # Caution
    /// This functions assumes that the allocated memory region is large for writing the associated
    /// value.
    pub fn new(ptr: *mut u8, ty: ty::TypeRef) -> Value {
        match &*ty.as_ref() {
            ty::Type::Numentry { len: _ } => panic!("Unable to create Value for Type::Numentry"),
            ty::Type::Void => panic!("Unable to create Value for Type::Numentry"),
            ty::Type::Float => {
                Self::FloatValue(float_value::FloatValue::new(ptr.cast(), ty.clone()))
            }
            ty::Type::Double => {
                Self::DoubleValue(double_value::DoubleValue::new(ptr.cast(), ty.clone()))
            }
            ty::Type::Label => panic!("Unable to create Value for Type::Label"),
            ty::Type::Integer { width } => match width {
                1 => Self::BoolValue(integer_value::BoolValue::new(ptr.cast(), ty.clone())),
                8 => Self::Int8Value(integer_value::Int8Value::new(ptr.cast(), ty.clone())),
                16 => Self::Int16Value(integer_value::Int16Value::new(ptr.cast(), ty.clone())),
                32 => Self::Int32Value(integer_value::Int32Value::new(ptr.cast(), ty.clone())),
                64 => Self::Int64Value(integer_value::Int64Value::new(ptr.cast(), ty.clone())),
                _ => panic!("Unable to create Value for Type::Integer({})", width),
            },
            ty::Type::Pointer { .. } => {
                Self::PointerValue(pointer_value::PointerValue::new(ptr, ty.clone()))
            }
            ty::Type::Array { .. } => {
                Self::ArrayValue(array_value::ArrayValue::new(ptr.cast(), ty.clone()))
            }
            ty::Type::Metadata => panic!("Unable to create Value for Type::Metadata"),
            ty::Type::Struct { .. } => {
                Self::StructValue(struct_value::StructValue::new(ptr.cast(), ty.clone()))
            }
            ty::Type::Function {
                variadic: _,
                ret_ty: _,
                param_tys: _,
            } => panic!("Unable to create Value for Type::Function"),
            ty::Type::StructName { name: _ } => {
                panic!("Unable to create Value for Type::StructName")
            }
        }
    }

    pub(in crate::interpreter) fn assign_val(dst: &mut Self, src: &Self) {
        match dst {
            Value::FloatValue(dst) => match src {
                Value::FloatValue(src) => dst.val = src.val,
                _ => panic!("Unable to assign non-matching value types!"),
            },
            Value::DoubleValue(dst) => match src {
                Value::DoubleValue(src) => dst.val = src.val,
                _ => panic!("Unable to assign non-matching value types!"),
            },
            Value::BoolValue(dst) => match src {
                Value::BoolValue(src) => dst.val = src.val,
                _ => panic!("Unable to assign non-matching value types!"),
            },
            Value::Int8Value(dst) => match src {
                Value::Int8Value(src) => dst.val = src.val,
                _ => panic!("Unable to assign non-matching value types!"),
            },
            Value::Int16Value(dst) => match src {
                Value::Int16Value(src) => dst.val = src.val,
                _ => panic!("Unable to assign non-matching value types!"),
            },
            Value::Int32Value(dst) => match src {
                Value::Int32Value(src) => dst.val = src.val,
                _ => panic!("Unable to assign non-matching value types!"),
            },
            Value::Int64Value(dst) => match src {
                Value::Int64Value(src) => dst.val = src.val,
                _ => panic!("Unable to assign non-matching value types!"),
            },
            Value::PointerValue(dst) => match src {
                Value::PointerValue(src) => dst.val = src.val,
                _ => panic!("Unable to assign non-matching value types!"),
            },
            Value::ArrayValue(dst) => match src {
                Value::ArrayValue(src) => {
                    for (dst_val, src_val) in dst.vals.iter_mut().zip(src.vals.iter()) {
                        Self::assign_val(dst_val, src_val);
                    }
                }
                _ => panic!("Unable to assign non-matching value types!"),
            },
            Value::StructValue(dst) => match src {
                Value::StructValue(src) => {
                    for (dst_val, src_val) in dst.vals.iter_mut().zip(src.vals.iter()) {
                        Self::assign_val(dst_val, src_val);
                    }
                }
                _ => panic!("Unable to assign non-matching value types!"),
            },
        }
    }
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

impl From<constant::ConstantRef> for Value {
    fn from(constant: constant::ConstantRef) -> Self {
        match &*constant.as_ref() {
            constant::Constant::SetType { ty: _ } => {
                panic!("Unable to convert Constant::SetType to Value!")
            }
            constant::Constant::Null { ty } => {
                Self::new(std::ptr::null::<u8>() as *mut u8, ty.clone())
            }
            constant::Constant::Integer { ty, value } => {
                let mut ret = Self::new(std::ptr::null::<u8>() as *mut u8, ty.clone());
                match &mut ret {
                    Value::BoolValue(ret) => ret.val = *value != 0,
                    Value::Int8Value(ret) => ret.val = *value as i8,
                    Value::Int16Value(ret) => ret.val = *value as i16,
                    Value::Int32Value(ret) => ret.val = *value as i32,
                    Value::Int64Value(ret) => ret.val = *value as i64,
                    _ => panic!("Expected integer (or boolean) value for integer constant!"),
                }

                ret
            }
            constant::Constant::Float { ty: _, value: _ } => todo!(),
            constant::Constant::Aggregate { ty, values } => {
                match &*ty.as_ref() {
                    ty::Type::Struct {
                        name: _,
                        packed: _,
                        tys: _,
                    } => {
                        /* Create empty struct value */
                        let mut struct_value = struct_value::StructValue::new(
                            std::ptr::null::<u8>() as *mut u8,
                            ty.clone(),
                        );

                        /* Create values from (constant) data */
                        let data_values: Vec<Value> = values.iter().map(|e| {
                            Self::from(e.clone())
                        }).collect();

                        /* Assign data values to struct-member values */
                        for (struct_member_value, data_value) in
                            iter::zip(struct_value.vals.iter_mut(), data_values.iter())
                        {
                            Self::assign_val(struct_member_value, data_value);
                        }

                        /* Return final value */
                        Self::StructValue(struct_value)
                    }
                    _ => todo!("TODO: Implement From<{}> for Value!", constant),
                }
            }
            constant::Constant::CString { ty: _, value: _ } => {
                todo!("TODO: Implement From<Constant::CString> for Value!")
            }
            constant::Constant::CeCast {
                opcode: _,
                ty: _,
                operand: _,
            } => panic!("Unable to convert Constant::CeCast to Value!"),
            constant::Constant::Data { ty, values } => {
                match &*ty.as_ref() {
                    ty::Type::Array {
                        len: _,
                        ty: _element_ty,
                    } => {
                        /* Create empty array value */
                        let mut array_value = array_value::ArrayValue::new(
                            std::ptr::null::<u8>() as *mut u8,
                            ty.clone(),
                        );

                        /* Create values from (constant) data */
                        let data_values: Vec<Value> = values.iter().map(|e| {
                            let e = match e {
                                crate::bitcode::operand::Operand::Constant(constant) => constant.clone(),
                                _ => todo!("TODO: Handle constant array consisting of non-constant members correctly!"),
                            };

                            Self::from(e)
                        }).collect();

                        /* Assign data values to array-member values */
                        for (array_member_value, data_value) in
                            iter::zip(array_value.vals.iter_mut(), data_values.iter())
                        {
                            Self::assign_val(array_member_value, data_value);
                        }

                        /* Return final value */
                        Self::ArrayValue(array_value)
                    }
                    _ => todo!("TODO: Implement From<{}> for Value!", constant),
                }
            }
        }
    }
}

impl Typed for Value {
    fn typed(&self) -> crate::bitcode::blocks::r#type::TypeRef {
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

impl interpreter::Interpreter {
    /// Convert [Operand](crate::bitcode::operand::Operand) to [Value](crate::interpreter::values::value::Value).
    ///
    /// Convert [Operand](crate::bitcode::operand::Operand) to [Value](crate::interpreter::values::value::Value) and initialize the underlying value (if necessary by invoking [Interpreter::get_value](crate::interpreter::interpreter::Interpreter::read_value)).
    ///
    /// * `operand`: Input operand.
    pub fn get_value_from_operand(&self, operand: &operand::Operand) -> Value {
        let value = match operand {
            operand::Operand::Constant(constant) => {
                let value = match &*constant.as_ref() {
                    constant::Constant::CeCast {
                        opcode,
                        ty: _,
                        operand,
                    } => match opcode {
                        crate::codes::opcode::CastOpcode::Trunc => todo!("TODO: Implement me!"),
                        crate::codes::opcode::CastOpcode::ZExt => todo!("TODO: Implement me!"),
                        crate::codes::opcode::CastOpcode::SExt => todo!("TODO: Implement me!"),
                        crate::codes::opcode::CastOpcode::FpToUi => todo!("TODO: Implement me!"),
                        crate::codes::opcode::CastOpcode::FpToSi => todo!("TODO: Implement me!"),
                        crate::codes::opcode::CastOpcode::UiToFp => todo!("TODO: Implement me!"),
                        crate::codes::opcode::CastOpcode::SiToFp => todo!("TODO: Implement me!"),
                        crate::codes::opcode::CastOpcode::FpTrunc => todo!("TODO: Implement me!"),
                        crate::codes::opcode::CastOpcode::FpExt => todo!("TODO: Implement me!"),
                        crate::codes::opcode::CastOpcode::PtrToInt => todo!("TODO: Implement me!"),
                        crate::codes::opcode::CastOpcode::IntToPtr => todo!("TODO: Implement me!"),
                        crate::codes::opcode::CastOpcode::BitCast => {
                            self.get_value_from_operand(operand)
                        }
                        crate::codes::opcode::CastOpcode::AddrspaceCast => {
                            todo!("TODO: Implement me!")
                        }
                    },
                    _ => Value::from(constant.clone()),
                };
                value
            }
            operand::Operand::Function(_) => todo!(),
            operand::Operand::GlobalVariable(global_var) => {
                let mut value = self.global_var_values.get(&global_var).unwrap().clone();
                self.read_value(&mut value);
                value
            }
            operand::Operand::LocalVariable(local_var) => {
                let function = self.lookup_function(self.pc).unwrap();
                let stack_frame = self.stack_frames.get(&function).unwrap();
                let mut value = self.get_value(local_var.clone(), stack_frame).unwrap();
                self.read_value(&mut value);
                value
            }
        };

        return value;
    }
}
