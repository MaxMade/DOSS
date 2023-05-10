use crate::bitcode::blocks::constant;
use crate::bitcode::blocks::r#type::Typed;
use crate::bitcode::operand;
use crate::interpreter::interpreter;
use alloc::vec::Vec;
use core::fmt::Display;
use core::ptr;

use crate::bitcode::blocks::r#type as ty;
use crate::interpreter::values::array_value;
use crate::interpreter::values::double_value;
use crate::interpreter::values::float_value;
use crate::interpreter::values::integer_value;
use crate::interpreter::values::pointer_value;
use crate::interpreter::values::struct_value;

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
            ty::Type::__UNINITIALIZED => panic!("Unable to create Value for Type::__UNINITIALIZED"),
            ty::Type::Numentry { len: _ } => panic!("Unable to create Value for Type::Numentry"),
            ty::Type::Void => panic!("Unable to create Value for Type::Numentry"),
            ty::Type::Float => {
                Self::FloatValue(float_value::FloatValue::new(ptr.cast(), ty.clone()))
            }
            ty::Type::Double => {
                Self::DoubleValue(double_value::DoubleValue::new(ptr.cast(), ty.clone()))
            }
            ty::Type::Label => panic!("Unable to create Value for Type::Label"),
            ty::Type::Opaque { name: _ } => panic!("Unable to create Value for Type::Opaque"),
            ty::Type::Integer { width } => match width {
                1 => Self::BoolValue(integer_value::BoolValue::new(ptr.cast(), ty.clone())),
                8 => Self::Int8Value(integer_value::Int8Value::new(ptr.cast(), ty.clone())),
                16 => Self::Int16Value(integer_value::Int16Value::new(ptr.cast(), ty.clone())),
                32 => Self::Int32Value(integer_value::Int32Value::new(ptr.cast(), ty.clone())),
                64 => Self::Int64Value(integer_value::Int64Value::new(ptr.cast(), ty.clone())),
                _ => panic!("Unable to create Value for Type::Integer({})", width),
            },
            ty::Type::Pointer { .. } | ty::Type::OpaquePointer { .. } => {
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
                    assert!(dst.vals.len() == src.vals.len());
                    for (dst_val, src_val) in dst.vals.iter_mut().zip(src.vals.iter()) {
                        Self::assign_val(dst_val, src_val);
                    }
                }
                _ => panic!("Unable to assign non-matching value types!"),
            },
            Value::StructValue(dst) => match src {
                Value::StructValue(src) => {
                    assert!(dst.vals.len() == src.vals.len());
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
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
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

    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        self.as_ptr().partial_cmp(&other.as_ptr())
    }
}

impl Display for Value {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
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
    pub fn get_value_from_operand(&self, operand: &operand::OperandRef) -> Value {
        let value = match &*operand.as_ref() {
            operand::Operand::Constant(constant) => {
                let value = match &*constant.as_ref() {
                    constant::Constant::CeCast {
                        opcode,
                        ty: _,
                        operand,
                    } => match opcode {
                        crate::parser::codes::opcode::CastOpcode::Trunc => {
                            todo!("TODO: Implement me!")
                        }
                        crate::parser::codes::opcode::CastOpcode::ZExt => {
                            todo!("TODO: Implement me!")
                        }
                        crate::parser::codes::opcode::CastOpcode::SExt => {
                            todo!("TODO: Implement me!")
                        }
                        crate::parser::codes::opcode::CastOpcode::FpToUi => {
                            todo!("TODO: Implement me!")
                        }
                        crate::parser::codes::opcode::CastOpcode::FpToSi => {
                            todo!("TODO: Implement me!")
                        }
                        crate::parser::codes::opcode::CastOpcode::UiToFp => {
                            todo!("TODO: Implement me!")
                        }
                        crate::parser::codes::opcode::CastOpcode::SiToFp => {
                            todo!("TODO: Implement me!")
                        }
                        crate::parser::codes::opcode::CastOpcode::FpTrunc => {
                            todo!("TODO: Implement me!")
                        }
                        crate::parser::codes::opcode::CastOpcode::FpExt => {
                            todo!("TODO: Implement me!")
                        }
                        crate::parser::codes::opcode::CastOpcode::PtrToInt => {
                            todo!("TODO: Implement me!")
                        }
                        crate::parser::codes::opcode::CastOpcode::IntToPtr => {
                            todo!("TODO: Implement me!")
                        }
                        crate::parser::codes::opcode::CastOpcode::BitCast => {
                            self.get_value_from_operand(operand)
                        }
                        crate::parser::codes::opcode::CastOpcode::AddrspaceCast => {
                            todo!("TODO: Implement me!")
                        }
                    },
                    _ => self.get_value_from_constant(constant.clone()),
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
            operand::Operand::__UNINITIALIZED => {
                panic!("Unable to convert uninitialized operand to value!")
            }
        };

        return value;
    }

    /// Convert [Constant](crate::bitcode::blocks::constant::Constant) to [Value](crate::interpreter::values::value::Value).
    ///
    /// Convert [Operand](crate::bitcode::blocks::constant::Constant) to [Value](crate::interpreter::values::value::Value) and initialize the underlying value (if necessary by invoking [Interpreter::get_value](crate::interpreter::interpreter::Interpreter::read_value)).
    ///
    /// * `constant`: Input constant.
    pub fn get_value_from_constant(&self, constant: constant::ConstantRef) -> Value {
        let mut ret = Value::new(
            core::ptr::null::<u8>() as *mut u8,
            constant.as_ref().typed(),
        );

        match &*constant.as_ref().typed().as_ref() {
            ty::Type::__UNINITIALIZED => {
                panic!("Unable to convert Constant of type __UNINITIALIZED to Value!")
            }
            ty::Type::Numentry { .. } => {
                panic!("Unable to convert Constant of type Numentry to Value!")
            }
            ty::Type::Void => panic!("Unable to convert Constant of type Void to Value!"),
            ty::Type::Float => todo!("TODO: Implement converting Constant of Type Float to Value!"),
            ty::Type::Double => {
                todo!("TODO: Implement converting Constant of Type Double to Double!")
            }
            ty::Type::Label => panic!("Unable to convert Constant of type Label to Value!"),
            ty::Type::Opaque { name: _ } => {
                panic!("Unable to convert Constant of type Opaque to Value!")
            }
            ty::Type::Integer { .. } => {
                match &*constant.as_ref() {
                    constant::Constant::Integer { ty: _, value } => match &mut ret {
                        Value::BoolValue(ret) => ret.val = *value != 0,
                        Value::Int8Value(ret) => ret.val = *value as i8,
                        Value::Int16Value(ret) => ret.val = *value as i16,
                        Value::Int32Value(ret) => ret.val = *value as i32,
                        Value::Int64Value(ret) => ret.val = *value as i64,
                        _ => panic!("Expected integer (or boolean) value for integer constant!"),
                    },
                    constant::Constant::Null { ty: _ } => match &mut ret {
                        Value::BoolValue(ret) => ret.val = false,
                        Value::Int8Value(ret) => ret.val = 0,
                        Value::Int16Value(ret) => ret.val = 0,
                        Value::Int32Value(ret) => ret.val = 0,
                        Value::Int64Value(ret) => ret.val = 0,
                        _ => panic!("Expected integer (or boolean) value for integer constant!"),
                    },
                    constant::Constant::CeBinop { .. } => {
                        todo!("TODO: Implement conversion of Constant::CeBinop to IntegerValue!")
                    }
                    constant::Constant::CeCast { .. } => {
                        todo!("TODO: Implement conversion of Constant::CeCast to IntegerValue!")
                    }
                    constant::Constant::CeInboundsGep { .. } => todo!(
                        "TODO: Implement conversion of Constant::CeInboundsGep to IntegerValue!"
                    ),
                    _ => panic!("Expected integer (or boolean) constant for integer type!"),
                }

                return ret;
            }
            ty::Type::Pointer { .. } | ty::Type::OpaquePointer { .. } => {
                match &*constant.as_ref() {
                    constant::Constant::Integer { ty: _, value } => match &mut ret {
                        Value::PointerValue(ret) => ret.val = *value as *mut u8,
                        _ => panic!("Expected pointer value for pointer constant!"),
                    },

                    constant::Constant::Null { ty: _ } => match &mut ret {
                        Value::PointerValue(ret) => ret.val = core::ptr::null_mut(),
                        _ => panic!("Expected pointer value for pointer constant!"),
                    },
                    constant::Constant::CeBinop { .. } => {
                        todo!("TODO: Implement conversion of Constant::CeBinop to PointerValue!")
                    }
                    constant::Constant::CeCast {
                        opcode,
                        ty,
                        operand,
                    } => {
                        let src_value = self.get_value_from_operand(operand);

                        let dst_value = match opcode {
                            crate::parser::codes::opcode::CastOpcode::Trunc => todo!("TODO: Implement conversion of CeCast (Trunc) constant to PointerValue!"),
                            crate::parser::codes::opcode::CastOpcode::ZExt => todo!("TODO: Implement conversion of CeCast (ZExt) constant to PointerValue!"),
                            crate::parser::codes::opcode::CastOpcode::SExt => todo!("TODO: Implement conversion of CeCast (SExt) constant to PointerValue!"),
                            crate::parser::codes::opcode::CastOpcode::FpToUi => todo!("TODO: Implement conversion of CeCast (FpToUi) constant to PointerValue!"),
                            crate::parser::codes::opcode::CastOpcode::FpToSi => todo!("TODO: Implement conversion of CeCast (FpToSi) constant to PointerValue!"),
                            crate::parser::codes::opcode::CastOpcode::UiToFp => todo!("TODO: Implement conversion of CeCast (UiToFp) constant to PointerValue!"),
                            crate::parser::codes::opcode::CastOpcode::SiToFp => todo!("TODO: Implement conversion of CeCast (SiToFp) constant to PointerValue!"),
                            crate::parser::codes::opcode::CastOpcode::FpTrunc => todo!("TODO: Implement conversion of CeCast (FpTrunc) constant to PointerValue!"),
                            crate::parser::codes::opcode::CastOpcode::FpExt => todo!("TODO: Implement conversion of CeCast (FpExt) constant to PointerValue!"),
                            crate::parser::codes::opcode::CastOpcode::PtrToInt => todo!("TODO: Implement conversion of CeCast (PtrToInt) constant to PointerValue!"),
                            crate::parser::codes::opcode::CastOpcode::IntToPtr => {
                                match src_value {
                                    Value::Int8Value(value) => Value::PointerValue(pointer_value::PointerValue { ptr: ptr::null_mut(), ty: ty.clone(), val: (value.val as usize) as *mut u8 }),
                                    Value::Int16Value(value) => Value::PointerValue(pointer_value::PointerValue { ptr: ptr::null_mut(), ty: ty.clone(), val: (value.val as usize) as *mut u8 }),
                                    Value::Int32Value(value) => Value::PointerValue(pointer_value::PointerValue { ptr: ptr::null_mut(), ty: ty.clone(), val: (value.val as usize) as *mut u8 }),
                                    Value::Int64Value(value) => Value::PointerValue(pointer_value::PointerValue { ptr: ptr::null_mut(), ty: ty.clone(), val: (value.val as usize) as *mut u8 }),
                                    _ => panic!("Unable to convert CeCast (IntToPtr) of non-integer value to PointerValue!"),
                                }
                            }
                            crate::parser::codes::opcode::CastOpcode::BitCast => todo!("TODO: Implement conversion of CeCast (BitCast) constant to PointerValue!"),
                            crate::parser::codes::opcode::CastOpcode::AddrspaceCast => todo!("TODO: Implement conversion of CeCast (AddrspaceCast) constant to PointerValue!"),
                        };

                        return dst_value;
                    }
                    constant::Constant::CeInboundsGep { .. } => todo!(
                        "TODO: Implement conversion of Constant::CeInboundsGep to PointerValue!"
                    ),
                    _ => panic!("Expected pointer constant for pointer type!"),
                }

                return ret;
            }
            ty::Type::Array {
                ty: array_elem_ty, ..
            } => {
                match &*constant.as_ref() {
                    constant::Constant::Data { ty: _, values } => {
                        match &mut ret {
                            Value::ArrayValue(ret) => {
                                /* Create values from constant values */
                                let constant_values = values
                                    .iter()
                                    .map(|e| {
                                        let e = match &*e.as_ref() {
                                            operand::Operand::Constant(constant) => {
                                                constant.clone()
                                            }
                                            _ => panic!(
                                                "Expected data of constants for constant values!"
                                            ),
                                        };
                                        self.get_value_from_constant(e.clone())
                                    })
                                    .collect::<Vec<Value>>();

                                /* Assign constant values to array values */
                                assert!(ret.vals.len() == constant_values.len());
                                for (array_value, constant_value) in
                                    ret.vals.iter_mut().zip(constant_values.iter())
                                {
                                    Value::assign_val(array_value, constant_value);
                                }
                            }
                            _ => panic!("Expected array value for array constant!"),
                        }
                    }
                    constant::Constant::Aggregate { ty: _, values } => {
                        match &mut ret {
                            Value::ArrayValue(ret) => {
                                /* Create values from constant values */
                                let constant_values = values
                                    .iter()
                                    .map(|e| match &*e.as_ref() {
                                        operand::Operand::Constant(e) => {
                                            self.get_value_from_constant(e.clone())
                                        }
                                        _ => panic!(
                                            "Expected constant entry for aggregate constant!"
                                        ),
                                    })
                                    .collect::<Vec<Value>>();

                                /* Assign constant values to array values */
                                assert!(ret.vals.len() == constant_values.len());
                                for (array_value, constant_value) in
                                    ret.vals.iter_mut().zip(constant_values.iter())
                                {
                                    Value::assign_val(array_value, constant_value);
                                }
                            }
                            _ => panic!("Expected array value for array constant!"),
                        }
                    }
                    constant::Constant::String { ty, value } => {
                        match &mut ret {
                            Value::ArrayValue(ret) => {
                                /* Get character type */
                                let ty = match &*ty.as_ref() {
                                    ty::Type::Array { len: _, ty } => ty.clone(),
                                    _ => {
                                        panic!("Expected array of characters for CString constant!")
                                    }
                                };

                                /* Create values from constant values */
                                let constant_values = value
                                    .chars()
                                    .map(|e| {
                                        let constant = constant::Constant::Integer {
                                            ty: ty.clone(),
                                            value: e as isize,
                                        };
                                        let constant = constant::ConstantRef::new(constant);
                                        self.get_value_from_constant(constant)
                                    })
                                    .collect::<Vec<Value>>();

                                /* Assign constant values to array values */
                                for (array_value, constant_value) in
                                    ret.vals.iter_mut().zip(constant_values.iter())
                                {
                                    Value::assign_val(array_value, constant_value);
                                }
                            }
                            _ => panic!("Expected array value for array constant!"),
                        }
                    }
                    constant::Constant::Null { ty: _ } => match &mut ret {
                        Value::ArrayValue(ret) => {
                            /* Create constant value for each element */
                            let const_element_value = self.get_value_from_constant(
                                constant::ConstantRef::new(constant::Constant::Null {
                                    ty: array_elem_ty.clone(),
                                }),
                            );

                            /* Assign constant value to each element value */
                            for element_value in ret.vals.iter_mut() {
                                Value::assign_val(element_value, &const_element_value);
                            }
                        }
                        _ => panic!("Expected array value for array constant!"),
                    },
                    _ => panic!("Expected data/Aggregate constant for array type",),
                }

                return ret;
            }
            ty::Type::Metadata => panic!("Unable to convert Constant of type Metadata to Value!"),
            ty::Type::Struct { .. } => {
                match &*constant.as_ref() {
                    constant::Constant::Aggregate { ty: _, values } => {
                        match &mut ret {
                            Value::StructValue(ret) => {
                                /* Create values from constant values */
                                let constant_values = values
                                    .iter()
                                    .map(|e| match &*e.as_ref() {
                                        operand::Operand::Constant(e) => {
                                            self.get_value_from_constant(e.clone())
                                        }
                                        _ => panic!(
                                            "Expected constant entry for aggregate constant!"
                                        ),
                                    })
                                    .collect::<Vec<Value>>();

                                /* Assign constant values to array values */
                                assert!(ret.vals.len() == constant_values.len());
                                for (struct_value, constant_value) in
                                    ret.vals.iter_mut().zip(constant_values.iter())
                                {
                                    Value::assign_val(struct_value, constant_value);
                                }
                            }
                            _ => panic!("Expected struct value for struct constant!"),
                        }
                    }
                    _ => panic!("Expected struct constant for struct type!"),
                }

                return ret;
            }
            ty::Type::Function { .. } => {
                panic!("Unable to convert Constant of type Function to Value!")
            }
        }
    }
}
