use core::sync::atomic;

use crate::bitcode::instructions::atomicrmw;
use crate::error;
use crate::interpreter::interpreter;
use crate::interpreter::values::value;
use crate::parser::codes;

impl interpreter::Interpreter {
    /// Interpret `atomicrmw` instruction
    ///
    /// * `atomic_rmw`: Instruction
    pub fn interpret_atomic_rmw(
        &mut self,
        op: &atomicrmw::AtomicRMW,
    ) -> Result<(), error::JitError> {
        loop {
            /* Get source operand */
            let src_operand = &op.src_operand;

            /* Get value of source operand */
            let src_value = self.get_value_from_operand(src_operand);
            log::debug!("Value of '{}': {}", src_operand, src_value);

            /* Get next operand */
            let next_operand = &op.next_value;

            /* Get value of next operand */
            let next_value = self.get_value_from_operand(next_operand);
            log::debug!("Value of '{}': {}", next_operand, next_value);

            /* Get destination operand */
            let dst_operand = &op.dst_operand;

            /* Get value of destination operand */
            let mut dst_value = self.get_value_from_operand(dst_operand);
            log::debug!("Value of '{}': {}", dst_operand, dst_value);

            /* Get memory location of src_operand */
            let raw_src_ptr = match src_value {
                value::Value::PointerValue(value) => value.val,
                _ => panic!("Source operand of `atomicrmw` instruction must be a pointer!"),
            };

            /* Lookup required ordering */
            let ordering = match op.ordering {
                codes::opcode::AtomicOrderingCode::NotAtomic => atomic::Ordering::Relaxed,
                codes::opcode::AtomicOrderingCode::Unordered => atomic::Ordering::Relaxed,
                codes::opcode::AtomicOrderingCode::Monotonic => atomic::Ordering::Relaxed,
                codes::opcode::AtomicOrderingCode::Acquire => atomic::Ordering::Acquire,
                codes::opcode::AtomicOrderingCode::Release => atomic::Ordering::Release,
                codes::opcode::AtomicOrderingCode::AcqRel => atomic::Ordering::AcqRel,
                codes::opcode::AtomicOrderingCode::SeqCst => atomic::Ordering::SeqCst,
            };

            /* Perform atomic operation! */
            match op.opcode {
                codes::opcode::RMWOperation::Xchg => {
                    todo!("TODO: Implement interpretation of RMWOperation::Xchg!")
                }
                codes::opcode::RMWOperation::Add => match next_value {
                    value::Value::FloatValue(_) => {
                        panic!("Unable to implement interpretation of atomic add for FloatValue")
                    }
                    value::Value::DoubleValue(_) => {
                        panic!("Unable to implement interpretation of atomic add for DoubleValue")
                    }
                    value::Value::BoolValue(_) => {
                        panic!("Unable to implement interpretation of atomic add for BoolValue")
                    }
                    value::Value::Int8Value(value) => {
                        let old = atomic::AtomicI8::from_mut(unsafe {
                            raw_src_ptr.cast::<i8>().as_mut().unwrap()
                        })
                        .fetch_add(value.val, ordering);
                        match &mut dst_value {
                                value::Value::Int8Value(value) => value.val = old,
                                _ => panic!("Expected 8-bit integer destination operand for 8-bit add atomicrmw"),
                            };
                        self.write_value(&dst_value);
                        break;
                    }
                    value::Value::Int16Value(value) => {
                        let old = atomic::AtomicI16::from_mut(unsafe {
                            raw_src_ptr.cast::<i16>().as_mut().unwrap()
                        })
                        .fetch_add(value.val, ordering);
                        match &mut dst_value {
                                value::Value::Int16Value(value) => value.val = old,
                                _ => panic!("Expected 16-bit integer destination operand for 16-bit add atomicrmw"),
                            };
                        self.write_value(&dst_value);
                        break;
                    }
                    value::Value::Int32Value(value) => {
                        let old = atomic::AtomicI32::from_mut(unsafe {
                            raw_src_ptr.cast::<i32>().as_mut().unwrap()
                        })
                        .fetch_add(value.val, ordering);
                        match &mut dst_value {
                                value::Value::Int32Value(value) => value.val = old,
                                _ => panic!("Expected 32-bit integer destination operand for 32-bit add atomicrmw"),
                            };
                        self.write_value(&dst_value);
                        break;
                    }
                    value::Value::Int64Value(value) => {
                        let old = atomic::AtomicI64::from_mut(unsafe {
                            raw_src_ptr.cast::<i64>().as_mut().unwrap()
                        })
                        .fetch_add(value.val, ordering);
                        match &mut dst_value {
                                value::Value::Int64Value(value) => value.val = old,
                                _ => panic!("Expected 64-bit integer destination operand for 64-bit add atomicrmw"),
                            };
                        self.write_value(&dst_value);
                        break;
                    }
                    value::Value::PointerValue(_) => {
                        todo!("TODO: Implement interpretation of atomic add for PointerValue")
                    }
                    value::Value::ArrayValue(_) => {
                        panic!("Unable to implement interpretation of atomic add for ArrayValue")
                    }
                    value::Value::StructValue(_) => {
                        panic!("Unable to implement interpretation of atomic add for StructValue")
                    }
                },
                codes::opcode::RMWOperation::Sub => {
                    todo!("TODO: Implement interpretation of RMWOperation::Sub!")
                }
                codes::opcode::RMWOperation::And => {
                    todo!("TODO: Implement interpretation of RMWOperation::And!")
                }
                codes::opcode::RMWOperation::Nand => {
                    todo!("TODO: Implement interpretation of RMWOperation::Nand!")
                }
                codes::opcode::RMWOperation::Or => {
                    todo!("TODO: Implement interpretation of RMWOperation::Or!")
                }
                codes::opcode::RMWOperation::Xor => {
                    todo!("TODO: Implement interpretation of RMWOperation::Xor!")
                }
                codes::opcode::RMWOperation::Max => {
                    todo!("TODO: Implement interpretation of RMWOperation::Max!")
                }
                codes::opcode::RMWOperation::Min => {
                    todo!("TODO: Implement interpretation of RMWOperation::Min!")
                }
                codes::opcode::RMWOperation::Umax => {
                    todo!("TODO: Implement interpretation of RMWOperation::Umax!")
                }
                codes::opcode::RMWOperation::Umin => {
                    todo!("TODO: Implement interpretation of RMWOperation::Umin!")
                }
                codes::opcode::RMWOperation::Fadd => {
                    todo!("TODO: Implement interpretation of RMWOperation::Fadd!")
                }
                codes::opcode::RMWOperation::Fsub => {
                    todo!("TODO: Implement interpretation of RMWOperation::Fsub!")
                }
                codes::opcode::RMWOperation::Fmax => {
                    todo!("TODO: Implement interpretation of RMWOperation::Fmax!")
                }
                codes::opcode::RMWOperation::Fmin => {
                    todo!("TODO: Implement interpretation of RMWOperation::Fmin!")
                }
            }
        }

        /* Increment program counter */
        self.pc += 1;

        Ok(())
    }
}
