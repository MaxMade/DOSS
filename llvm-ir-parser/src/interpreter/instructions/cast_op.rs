use crate::bitcode::blocks::r#type::Typed;
use crate::bitcode::program_counter::ProgramCounter;

use crate::bitcode::instructions::cast_op;
use crate::error;
use crate::interpreter::interpreter;
use crate::interpreter::values::pointer_value;
use crate::interpreter::values::value;
use crate::parser::codes;

impl interpreter::Interpreter {
    /// Interpret `castOp` instruction
    ///
    /// * `cast_op`: Instruction
    pub fn interpret_cast_op(&mut self, cast_op: &cast_op::CastOp) -> Result<(), error::JitError> {
        /* Get source operand */
        let src_operand = &cast_op.src_operand;

        /* Get value for source operand */
        let (src_value, src_is_global) = match &*src_operand.as_ref() {
            crate::bitcode::operand::Operand::Constant(constant) => {
                let src_value = self.get_value_from_constant(constant.clone());
                (src_value, false)
            }
            crate::bitcode::operand::Operand::Function(function) => {
                /* Interpret function as PC */
                let pc = function.as_ref().instructions.first().unwrap().get_pc();
                let src_value = value::Value::PointerValue(pointer_value::PointerValue {
                    ptr: core::ptr::null_mut(),
                    ty: function.as_ref().typed(),
                    val: pc as *mut u8,
                });
                (src_value, false)
            }
            crate::bitcode::operand::Operand::GlobalVariable(global_var) => {
                let mut src_value = self.global_var_values.get(global_var).unwrap().clone();
                self.read_value(&mut src_value);
                (src_value, true)
            }
            crate::bitcode::operand::Operand::LocalVariable(local_var) => {
                let function = self.lookup_function(cast_op.get_pc()).unwrap();
                let stack_frame = self.stack_frames.get(&function).unwrap();
                let mut src_value = self.get_value(local_var.clone(), stack_frame).unwrap();
                self.read_value(&mut src_value);
                (src_value, false)
            }
            crate::bitcode::operand::Operand::__UNINITIALIZED => {
                panic!("Unable to get value from uninitialized source operand!");
            }
        };

        log::debug!("Value of '{}': {}", src_operand, src_value);

        /* Get Destination operand */
        let dst_operand = &cast_op.dst_operand;

        /* Get value for destination operand */
        let mut dst_value = match &*dst_operand.as_ref() {
            crate::bitcode::operand::Operand::Constant(_) => {
                panic!("Destination operand of binOp instruction must not be a constant!")
            }
            crate::bitcode::operand::Operand::Function(_) => {
                panic!("Destination operand of binOp instruction must not be a function!")
            }
            crate::bitcode::operand::Operand::GlobalVariable(_) => todo!(),
            crate::bitcode::operand::Operand::LocalVariable(local_var) => {
                let function = self.lookup_function(cast_op.get_pc()).unwrap();
                let stack_frame = self.stack_frames.get(&function).unwrap();
                self.get_value(local_var.clone(), stack_frame).unwrap()
            }
            crate::bitcode::operand::Operand::__UNINITIALIZED => {
                panic!("Unable to get value from uninitialized destination operand!");
            }
        };

        /* Perform actual cast */
        let result = match cast_op.opcode {
            codes::opcode::CastOpcode::Trunc => {
                self.perform_trunc(&mut dst_value, &src_value, src_is_global)
            }
            codes::opcode::CastOpcode::ZExt => {
                self.perform_zext(&mut dst_value, &src_value, src_is_global)
            }
            codes::opcode::CastOpcode::SExt => {
                self.perform_sext(&mut dst_value, &src_value, src_is_global)
            }
            codes::opcode::CastOpcode::FpToUi => todo!(),
            codes::opcode::CastOpcode::FpToSi => todo!(),
            codes::opcode::CastOpcode::UiToFp => todo!(),
            codes::opcode::CastOpcode::SiToFp => todo!(),
            codes::opcode::CastOpcode::FpTrunc => todo!(),
            codes::opcode::CastOpcode::FpExt => todo!(),
            codes::opcode::CastOpcode::PtrToInt => todo!(),
            codes::opcode::CastOpcode::IntToPtr => {
                self.perform_inttoptr(&mut dst_value, &src_value, src_is_global)
            }
            codes::opcode::CastOpcode::BitCast => {
                self.perform_bitcast(&mut dst_value, &src_value, src_is_global)
            }
            codes::opcode::CastOpcode::AddrspaceCast => todo!(),
        };

        /* Check return value */
        if let Err(error) = result {
            log::error!("Unable to perform cast operation: {}", error);
            return Err(error);
        }

        /* Write result back to memory */
        self.write_value(&dst_value);

        log::debug!("Value of '{}': {}", dst_operand, dst_value);

        /* Increment program counter */
        self.pc += 1;

        return Ok(());
    }

    fn perform_bitcast(
        &mut self,
        dst_value: &mut value::Value,
        src_value: &value::Value,
        src_is_global: bool,
    ) -> Result<(), error::JitError> {
        match dst_value {
            value::Value::FloatValue(dst_value) => match src_value {
                value::Value::FloatValue(src_value) => dst_value.val = src_value.val,
                _ => return Err(error::JitError::NonCompatibleType),
            },
            value::Value::DoubleValue(dst_value) => match src_value {
                value::Value::DoubleValue(src_value) => dst_value.val = src_value.val,
                _ => return Err(error::JitError::NonCompatibleType),
            },
            value::Value::BoolValue(dst_value) => match src_value {
                value::Value::BoolValue(src_value) => dst_value.val = src_value.val,
                _ => return Err(error::JitError::NonCompatibleType),
            },
            value::Value::Int8Value(dst_value) => match src_value {
                value::Value::Int8Value(src_value) => dst_value.val = src_value.val,
                _ => return Err(error::JitError::NonCompatibleType),
            },
            value::Value::Int16Value(dst_value) => match src_value {
                value::Value::Int16Value(src_value) => dst_value.val = src_value.val,
                _ => return Err(error::JitError::NonCompatibleType),
            },
            value::Value::Int32Value(dst_value) => match src_value {
                value::Value::Int32Value(src_value) => dst_value.val = src_value.val,
                _ => return Err(error::JitError::NonCompatibleType),
            },
            value::Value::Int64Value(dst_value) => match src_value {
                value::Value::Int64Value(src_value) => dst_value.val = src_value.val,
                _ => return Err(error::JitError::NonCompatibleType),
            },
            value::Value::PointerValue(dst_value) => match src_value {
                value::Value::FloatValue(src_value) => {
                    if !src_is_global {
                        return Err(error::JitError::NonCompatibleType);
                    }

                    dst_value.val = src_value.ptr.cast();
                }
                value::Value::DoubleValue(src_value) => {
                    if !src_is_global {
                        return Err(error::JitError::NonCompatibleType);
                    }

                    dst_value.val = src_value.ptr.cast();
                }
                value::Value::BoolValue(src_value) => {
                    if !src_is_global {
                        return Err(error::JitError::NonCompatibleType);
                    }

                    dst_value.val = src_value.ptr.cast();
                }
                value::Value::Int8Value(src_value) => {
                    if !src_is_global {
                        return Err(error::JitError::NonCompatibleType);
                    }

                    dst_value.val = src_value.ptr.cast();
                }
                value::Value::Int16Value(src_value) => {
                    if !src_is_global {
                        return Err(error::JitError::NonCompatibleType);
                    }

                    dst_value.val = src_value.ptr.cast();
                }
                value::Value::Int32Value(src_value) => {
                    if !src_is_global {
                        return Err(error::JitError::NonCompatibleType);
                    }

                    dst_value.val = src_value.ptr.cast();
                }
                value::Value::Int64Value(src_value) => {
                    if !src_is_global {
                        return Err(error::JitError::NonCompatibleType);
                    }

                    dst_value.val = src_value.ptr.cast();
                }
                value::Value::PointerValue(src_value) => dst_value.val = src_value.val,
                value::Value::ArrayValue(src_value) => {
                    if !src_is_global {
                        return Err(error::JitError::NonCompatibleType);
                    }

                    dst_value.val = src_value.ptr.cast();
                }
                value::Value::StructValue(src_value) => {
                    if !src_is_global {
                        return Err(error::JitError::NonCompatibleType);
                    }

                    dst_value.val = src_value.ptr.cast();
                }
            },
            value::Value::ArrayValue(_dst_value) => return Err(error::JitError::NonCompatibleType),
            value::Value::StructValue(_dst_value) => {
                return Err(error::JitError::NonCompatibleType)
            }
        }

        self.write_value(dst_value);

        return Ok(());
    }

    fn perform_inttoptr(
        &mut self,
        dst_value: &mut value::Value,
        src_value: &value::Value,
        _src_is_global: bool,
    ) -> Result<(), error::JitError> {
        match dst_value {
            value::Value::FloatValue(_dst_value) => return Err(error::JitError::NonCompatibleType),
            value::Value::DoubleValue(__dst_value) => {
                return Err(error::JitError::NonCompatibleType)
            }
            value::Value::BoolValue(_dst_value) => return Err(error::JitError::NonCompatibleType),
            value::Value::Int8Value(_dst_value) => return Err(error::JitError::NonCompatibleType),
            value::Value::Int16Value(_dst_value) => return Err(error::JitError::NonCompatibleType),
            value::Value::Int32Value(_dst_value) => return Err(error::JitError::NonCompatibleType),
            value::Value::Int64Value(_dst_value) => return Err(error::JitError::NonCompatibleType),
            value::Value::PointerValue(dst_value) => match src_value {
                value::Value::Int8Value(src_value) => {
                    dst_value.val = src_value.val as *mut u8;
                }
                value::Value::Int16Value(src_value) => {
                    dst_value.val = src_value.val as *mut u8;
                }
                value::Value::Int32Value(src_value) => {
                    dst_value.val = src_value.val as *mut u8;
                }
                value::Value::Int64Value(src_value) => {
                    dst_value.val = src_value.val as *mut u8;
                }
                _ => return Err(error::JitError::NonCompatibleType),
            },
            value::Value::ArrayValue(_dst_value) => return Err(error::JitError::NonCompatibleType),
            value::Value::StructValue(_dst_value) => {
                return Err(error::JitError::NonCompatibleType)
            }
        }

        self.write_value(dst_value);

        return Ok(());
    }

    fn perform_trunc(
        &mut self,
        dst_value: &mut value::Value,
        src_value: &value::Value,
        _src_is_global: bool,
    ) -> Result<(), error::JitError> {
        match dst_value {
            value::Value::FloatValue(_dst_value) => {
                return Err(error::JitError::NonCompatibleType);
            }
            value::Value::DoubleValue(_dst_value) => {
                return Err(error::JitError::NonCompatibleType);
            }
            value::Value::BoolValue(dst_value) => match src_value {
                value::Value::FloatValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::DoubleValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::BoolValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::Int8Value(src_value) => dst_value.val = src_value.val != 0,
                value::Value::Int16Value(src_value) => dst_value.val = src_value.val != 0,
                value::Value::Int32Value(src_value) => dst_value.val = src_value.val != 0,
                value::Value::Int64Value(src_value) => dst_value.val = src_value.val != 0,
                value::Value::PointerValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::ArrayValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::StructValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
            },
            value::Value::Int8Value(dst_value) => match src_value {
                value::Value::FloatValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::DoubleValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::BoolValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::Int8Value(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::Int16Value(src_value) => dst_value.val = src_value.val as i8,
                value::Value::Int32Value(src_value) => dst_value.val = src_value.val as i8,
                value::Value::Int64Value(src_value) => dst_value.val = src_value.val as i8,
                value::Value::PointerValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::ArrayValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::StructValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
            },
            value::Value::Int16Value(dst_value) => match src_value {
                value::Value::FloatValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::DoubleValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::BoolValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::Int8Value(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::Int16Value(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::Int32Value(src_value) => dst_value.val = src_value.val as i16,
                value::Value::Int64Value(src_value) => dst_value.val = src_value.val as i16,
                value::Value::PointerValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::ArrayValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::StructValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
            },
            value::Value::Int32Value(dst_value) => match src_value {
                value::Value::FloatValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::DoubleValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::BoolValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::Int8Value(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::Int16Value(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::Int32Value(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::Int64Value(src_value) => dst_value.val = src_value.val as i32,
                value::Value::PointerValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::ArrayValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::StructValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
            },
            value::Value::Int64Value(_dst_value) => {
                return Err(error::JitError::NonCompatibleType);
            }
            value::Value::PointerValue(_dst_value) => {
                return Err(error::JitError::NonCompatibleType);
            }
            value::Value::ArrayValue(_dst_value) => {
                return Err(error::JitError::NonCompatibleType);
            }
            value::Value::StructValue(_dst_value) => {
                return Err(error::JitError::NonCompatibleType);
            }
        }

        self.write_value(dst_value);

        return Ok(());
    }

    fn perform_sext(
        &mut self,
        dst_value: &mut value::Value,
        src_value: &value::Value,
        _src_is_global: bool,
    ) -> Result<(), error::JitError> {
        match dst_value {
            value::Value::FloatValue(_dst_value) => {
                return Err(error::JitError::NonCompatibleType);
            }
            value::Value::DoubleValue(_dst_value) => {
                return Err(error::JitError::NonCompatibleType);
            }
            value::Value::BoolValue(_dst_value) => {
                return Err(error::JitError::NonCompatibleType);
            }
            value::Value::Int8Value(dst_value) => match src_value {
                value::Value::FloatValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::DoubleValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::BoolValue(src_value) => {
                    dst_value.val = match src_value.val {
                        true => -1,
                        false => 0,
                    }
                }
                value::Value::Int8Value(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::Int16Value(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::Int32Value(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::Int64Value(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::PointerValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::ArrayValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::StructValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
            },
            value::Value::Int16Value(dst_value) => match src_value {
                value::Value::FloatValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::DoubleValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::BoolValue(src_value) => {
                    dst_value.val = match src_value.val {
                        true => -1,
                        false => 0,
                    }
                }
                value::Value::Int8Value(src_value) => dst_value.val = src_value.val as i16,
                value::Value::Int16Value(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::Int32Value(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::Int64Value(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::PointerValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::ArrayValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::StructValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
            },
            value::Value::Int32Value(dst_value) => match src_value {
                value::Value::FloatValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::DoubleValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::BoolValue(src_value) => {
                    dst_value.val = match src_value.val {
                        true => -1,
                        false => 0,
                    }
                }
                value::Value::Int8Value(src_value) => dst_value.val = src_value.val as i32,
                value::Value::Int16Value(src_value) => dst_value.val = src_value.val as i32,
                value::Value::Int32Value(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::Int64Value(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::PointerValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::ArrayValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::StructValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
            },
            value::Value::Int64Value(dst_value) => match src_value {
                value::Value::FloatValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::DoubleValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::BoolValue(src_value) => {
                    dst_value.val = match src_value.val {
                        true => -1,
                        false => 0,
                    }
                }
                value::Value::Int8Value(src_value) => dst_value.val = src_value.val as i64,
                value::Value::Int16Value(src_value) => dst_value.val = src_value.val as i64,
                value::Value::Int32Value(src_value) => dst_value.val = src_value.val as i64,
                value::Value::Int64Value(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::PointerValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::ArrayValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::StructValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
            },
            value::Value::PointerValue(_dst_value) => {
                return Err(error::JitError::NonCompatibleType);
            }
            value::Value::ArrayValue(_dst_value) => {
                return Err(error::JitError::NonCompatibleType);
            }
            value::Value::StructValue(_dst_value) => {
                return Err(error::JitError::NonCompatibleType);
            }
        }

        self.write_value(dst_value);

        return Ok(());
    }

    fn perform_zext(
        &mut self,
        dst_value: &mut value::Value,
        src_value: &value::Value,
        _src_is_global: bool,
    ) -> Result<(), error::JitError> {
        match dst_value {
            value::Value::FloatValue(_dst_value) => {
                return Err(error::JitError::NonCompatibleType);
            }
            value::Value::DoubleValue(_dst_value) => {
                return Err(error::JitError::NonCompatibleType);
            }
            value::Value::BoolValue(_dst_value) => {
                return Err(error::JitError::NonCompatibleType);
            }
            value::Value::Int8Value(dst_value) => match src_value {
                value::Value::FloatValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::DoubleValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::BoolValue(src_value) => {
                    dst_value.val = match src_value.val {
                        true => -1,
                        false => 0,
                    }
                }
                value::Value::Int8Value(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::Int16Value(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::Int32Value(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::Int64Value(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::PointerValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::ArrayValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::StructValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
            },
            value::Value::Int16Value(dst_value) => match src_value {
                value::Value::FloatValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::DoubleValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::BoolValue(src_value) => {
                    dst_value.val = match src_value.val {
                        true => 1,
                        false => 0,
                    }
                }
                value::Value::Int8Value(src_value) => dst_value.val = (src_value.val as u8) as i16,
                value::Value::Int16Value(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::Int32Value(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::Int64Value(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::PointerValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::ArrayValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::StructValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
            },
            value::Value::Int32Value(dst_value) => match src_value {
                value::Value::FloatValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::DoubleValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::BoolValue(src_value) => {
                    dst_value.val = match src_value.val {
                        true => -1,
                        false => 0,
                    }
                }
                value::Value::Int8Value(src_value) => dst_value.val = (src_value.val as u8) as i32,
                value::Value::Int16Value(src_value) => {
                    dst_value.val = (src_value.val as u16) as i32
                }
                value::Value::Int32Value(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::Int64Value(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::PointerValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::ArrayValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::StructValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
            },
            value::Value::Int64Value(dst_value) => match src_value {
                value::Value::FloatValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::DoubleValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::BoolValue(src_value) => {
                    dst_value.val = match src_value.val {
                        true => -1,
                        false => 0,
                    }
                }
                value::Value::Int8Value(src_value) => dst_value.val = (src_value.val as u8) as i64,
                value::Value::Int16Value(src_value) => {
                    dst_value.val = (src_value.val as u16) as i64
                }
                value::Value::Int32Value(src_value) => {
                    dst_value.val = (src_value.val as u32) as i64
                }
                value::Value::Int64Value(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::PointerValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::ArrayValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
                value::Value::StructValue(_) => {
                    return Err(error::JitError::NonCompatibleType);
                }
            },
            value::Value::PointerValue(_dst_value) => {
                return Err(error::JitError::NonCompatibleType);
            }
            value::Value::ArrayValue(_dst_value) => {
                return Err(error::JitError::NonCompatibleType);
            }
            value::Value::StructValue(_dst_value) => {
                return Err(error::JitError::NonCompatibleType);
            }
        }

        self.write_value(dst_value);

        return Ok(());
    }
}
