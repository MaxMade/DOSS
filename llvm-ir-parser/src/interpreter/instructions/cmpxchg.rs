use core::sync::atomic;

use crate::bitcode::instructions::cmpxchg;
use crate::error;
use crate::interpreter::interpreter;
use crate::interpreter::values::value;
use crate::parser::codes;

impl interpreter::Interpreter {
    /// Interpret `cmpxchg` instruction
    ///
    /// * `cmpxchg`: Instruction
    pub fn interpret_cmpxchg(
        &mut self,
        op: &cmpxchg::CompareExchange,
    ) -> Result<(), error::JitError> {
        /* Get source operand */
        let src_operand = &op.src_operand;

        /* Get value of source operand */
        let src_value = self.get_value_from_operand(src_operand);
        log::debug!("Value of '{}': {}", src_operand, src_value);

        /* Get expected operand */
        let expected_operand = &op.expected_value;

        /* Get value of expected operand */
        let expected_value = self.get_value_from_operand(expected_operand);
        log::debug!("Value of '{}': {}", expected_operand, expected_value);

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
            _ => panic!("Source operand of `cmpxchg` instruction must be a pointer!"),
        };

        /* Lookup required ordering */
        let success_ordering = match op.success_ordering {
            codes::opcode::AtomicOrderingCode::NotAtomic => atomic::Ordering::Relaxed,
            codes::opcode::AtomicOrderingCode::Unordered => atomic::Ordering::Relaxed,
            codes::opcode::AtomicOrderingCode::Monotonic => atomic::Ordering::Relaxed,
            codes::opcode::AtomicOrderingCode::Acquire => atomic::Ordering::Acquire,
            codes::opcode::AtomicOrderingCode::Release => atomic::Ordering::Release,
            codes::opcode::AtomicOrderingCode::AcqRel => atomic::Ordering::AcqRel,
            codes::opcode::AtomicOrderingCode::SeqCst => atomic::Ordering::SeqCst,
        };

        let failure_ordering = match op.failure_ordering {
            codes::opcode::AtomicOrderingCode::NotAtomic => atomic::Ordering::Relaxed,
            codes::opcode::AtomicOrderingCode::Unordered => atomic::Ordering::Relaxed,
            codes::opcode::AtomicOrderingCode::Monotonic => atomic::Ordering::Relaxed,
            codes::opcode::AtomicOrderingCode::Acquire => atomic::Ordering::Acquire,
            codes::opcode::AtomicOrderingCode::Release => atomic::Ordering::Release,
            codes::opcode::AtomicOrderingCode::AcqRel => atomic::Ordering::AcqRel,
            codes::opcode::AtomicOrderingCode::SeqCst => atomic::Ordering::SeqCst,
        };

        /* Perform atomic operation! */
        match &next_value {
            value::Value::FloatValue(_) => {
                panic!("Unable to implement interpretation of atomic add for FloatValue")
            }
            value::Value::DoubleValue(_) => {
                panic!("Unable to implement interpretation of atomic add for DoubleValue")
            }
            value::Value::BoolValue(_) => {
                /* Convert to atomic value */
                let atomic_value = atomic::AtomicBool::from_mut(unsafe {
                    raw_src_ptr.cast::<bool>().as_mut().unwrap()
                });

                /* Get plain expected value */
                let expected = match expected_value {
                    value::Value::BoolValue(value) => value.val,
                    _ => panic!("Expected boolean expected operand for boolean cmpxchg"),
                };

                /* Get plain next value */
                let next = match next_value {
                    value::Value::BoolValue(value) => value.val,
                    _ => panic!("Expected boolean next operand for boolean cmpxchg"),
                };

                /* Perform atomic compare and exchange */
                let result = match op.weak {
                    true => atomic_value.compare_exchange_weak(
                        expected,
                        next,
                        success_ordering,
                        failure_ordering,
                    ),
                    false => atomic_value.compare_exchange(
                        expected,
                        next,
                        success_ordering,
                        failure_ordering,
                    ),
                };

                /* Parse result */
                let (original, success) = match result {
                    Ok(original) => (original, true),
                    Err(original) => (original, false),
                };

                /* Write back value */
                match &mut dst_value {
                    value::Value::StructValue(struct_value) => {
                        if struct_value.vals.len() != 2 {
                            panic!("Expected struct {{ i1, i8 }} as destination operand for boolean cmpxchg");
                        }

                        match &mut struct_value.vals[0] {
                            value::Value::BoolValue(original_value) => {
                                original_value.val = original;
                            }
                            _ => panic!("Expected struct {{ i1, i8 }} as destination operand for boolean cmpxchg"),
                        }

                        match &mut struct_value.vals[1] {
                            value::Value::BoolValue(success_value) => {
                                success_value.val = success;
                            }
                            _ => panic!("Expected struct {{ i1, i8 }} as destination operand for boolean cmpxchg"),
                        }
                    }
                    _ => panic!(
                        "Expected struct {{ i1, i8 }} as destination operand for boolean cmpxchg"
                    ),
                };
                self.write_value(&dst_value);
            }
            value::Value::Int8Value(_) => {
                /* Convert to atomic value */
                let atomic_value = atomic::AtomicI8::from_mut(unsafe {
                    raw_src_ptr.cast::<i8>().as_mut().unwrap()
                });

                /* Get plain expected value */
                let expected = match expected_value {
                    value::Value::Int8Value(value) => value.val,
                    _ => panic!("Expected 8-bit integer expected operand for 8-bit cmpxchg"),
                };

                /* Get plain next value */
                let next = match next_value {
                    value::Value::Int8Value(value) => value.val,
                    _ => panic!("Expected 8-bit integer next operand for 8-bit cmpxchg"),
                };

                /* Perform atomic compare and exchange */
                let result = match op.weak {
                    true => atomic_value.compare_exchange_weak(
                        expected,
                        next,
                        success_ordering,
                        failure_ordering,
                    ),
                    false => atomic_value.compare_exchange(
                        expected,
                        next,
                        success_ordering,
                        failure_ordering,
                    ),
                };

                /* Parse result */
                let (original, success) = match result {
                    Ok(original) => (original, true),
                    Err(original) => (original, false),
                };

                /* Write back value */
                match &mut dst_value {
                    value::Value::StructValue(struct_value) => {
                        if struct_value.vals.len() != 2 {
                            panic!("Expected struct {{ i8, i8 }} as destination operand for 8-bit cmpxchg");
                        }

                        match &mut struct_value.vals[0] {
                            value::Value::Int8Value(original_value) => {
                                original_value.val = original;
                            }
                            _ => panic!("Expected struct {{ i8, i8 }} as destination operand for 8-bit cmpxchg"),
                        }

                        match &mut struct_value.vals[1] {
                            value::Value::BoolValue(success_value) => {
                                success_value.val = success;
                            }
                            _ => panic!("Expected struct {{ i8, i8 }} as destination operand for 8-bit cmpxchg"),
                        }
                    }
                    _ => panic!(
                        "Expected struct {{ i8, i8 }} as destination operand for 8-bit cmpxchg"
                    ),
                };
                self.write_value(&dst_value);
            }
            value::Value::Int16Value(_) => {
                /* Convert to atomic value */
                let atomic_value = atomic::AtomicI16::from_mut(unsafe {
                    raw_src_ptr.cast::<i16>().as_mut().unwrap()
                });

                /* Get plain expected value */
                let expected = match expected_value {
                    value::Value::Int16Value(value) => value.val,
                    _ => panic!("Expected 16-bit integer expected operand for 16-bit cmpxchg"),
                };

                /* Get plain next value */
                let next = match next_value {
                    value::Value::Int16Value(value) => value.val,
                    _ => panic!("Expected 16-bit integer next operand for 16-bit cmpxchg"),
                };

                /* Perform atomic compare and exchange */
                let result = match op.weak {
                    true => atomic_value.compare_exchange_weak(
                        expected,
                        next,
                        success_ordering,
                        failure_ordering,
                    ),
                    false => atomic_value.compare_exchange(
                        expected,
                        next,
                        success_ordering,
                        failure_ordering,
                    ),
                };

                /* Parse result */
                let (original, success) = match result {
                    Ok(original) => (original, true),
                    Err(original) => (original, false),
                };

                /* Write back value */
                match &mut dst_value {
                    value::Value::StructValue(struct_value) => {
                        if struct_value.vals.len() != 2 {
                            panic!("Expected struct {{ i16, i8 }} as destination operand for 16-bit cmpxchg");
                        }

                        match &mut struct_value.vals[0] {
                            value::Value::Int16Value(original_value) => {
                                original_value.val = original;
                            }
                            _ => panic!("Expected struct {{ i16, i8 }} as destination operand for 16-bit cmpxchg"),
                        }

                        match &mut struct_value.vals[1] {
                            value::Value::BoolValue(success_value) => {
                                success_value.val = success;
                            }
                            _ => panic!("Expected struct {{ i16, i8 }} as destination operand for 16-bit cmpxchg"),
                        }
                    }
                    _ => panic!(
                        "Expected struct {{ i16, i8 }} as destination operand for 16-bit cmpxchg"
                    ),
                };
                self.write_value(&dst_value);
            }
            value::Value::Int32Value(_) => {
                /* Convert to atomic value */
                let atomic_value = atomic::AtomicI32::from_mut(unsafe {
                    raw_src_ptr.cast::<i32>().as_mut().unwrap()
                });

                /* Get plain expected value */
                let expected = match expected_value {
                    value::Value::Int32Value(value) => value.val,
                    _ => panic!("Expected 32-bit integer expected operand for 32-bit cmpxchg"),
                };

                /* Get plain next value */
                let next = match next_value {
                    value::Value::Int32Value(value) => value.val,
                    _ => panic!("Expected 32-bit integer next operand for 32-bit cmpxchg"),
                };

                /* Perform atomic compare and exchange */
                let result = match op.weak {
                    true => atomic_value.compare_exchange_weak(
                        expected,
                        next,
                        success_ordering,
                        failure_ordering,
                    ),
                    false => atomic_value.compare_exchange(
                        expected,
                        next,
                        success_ordering,
                        failure_ordering,
                    ),
                };

                /* Parse result */
                let (original, success) = match result {
                    Ok(original) => (original, true),
                    Err(original) => (original, false),
                };

                /* Write back value */
                match &mut dst_value {
                    value::Value::StructValue(struct_value) => {
                        if struct_value.vals.len() != 2 {
                            panic!("Expected struct {{ i32, i8 }} as destination operand for 32-bit cmpxchg");
                        }

                        match &mut struct_value.vals[0] {
                            value::Value::Int32Value(original_value) => {
                                original_value.val = original;
                            }
                            _ => panic!("Expected struct {{ i32, i8 }} as destination operand for 32-bit cmpxchg"),
                        }

                        match &mut struct_value.vals[1] {
                            value::Value::BoolValue(success_value) => {
                                success_value.val = success;
                            }
                            _ => panic!("Expected struct {{ i32, i8 }} as destination operand for 32-bit cmpxchg"),
                        }
                    }
                    _ => panic!(
                        "Expected struct {{ i32, i8 }} as destination operand for 32-bit cmpxchg"
                    ),
                };
                self.write_value(&dst_value);
            }
            value::Value::Int64Value(_) => {
                /* Convert to atomic value */
                let atomic_value = atomic::AtomicI64::from_mut(unsafe {
                    raw_src_ptr.cast::<i64>().as_mut().unwrap()
                });

                /* Get plain expected value */
                let expected = match expected_value {
                    value::Value::Int64Value(value) => value.val,
                    _ => panic!("Expected 64-bit integer expected operand for 64-bit cmpxchg"),
                };

                /* Get plain next value */
                let next = match next_value {
                    value::Value::Int64Value(value) => value.val,
                    _ => panic!("Expected 64-bit integer next operand for 64-bit cmpxchg"),
                };

                /* Perform atomic compare and exchange */
                let result = match op.weak {
                    true => atomic_value.compare_exchange_weak(
                        expected,
                        next,
                        success_ordering,
                        failure_ordering,
                    ),
                    false => atomic_value.compare_exchange(
                        expected,
                        next,
                        success_ordering,
                        failure_ordering,
                    ),
                };

                /* Parse result */
                let (original, success) = match result {
                    Ok(original) => (original, true),
                    Err(original) => (original, false),
                };

                /* Write back value */
                match &mut dst_value {
                    value::Value::StructValue(struct_value) => {
                        if struct_value.vals.len() != 2 {
                            panic!("Expected struct {{ i64, i8 }} as destination operand for 64-bit cmpxchg");
                        }

                        match &mut struct_value.vals[0] {
                            value::Value::Int64Value(original_value) => {
                                original_value.val = original;
                            }
                            _ => panic!("Expected struct {{ i64, i8 }} as destination operand for 64-bit cmpxchg"),
                        }

                        match &mut struct_value.vals[1] {
                            value::Value::BoolValue(success_value) => {
                                success_value.val = success;
                            }
                            _ => panic!("Expected struct {{ i64, i8 }} as destination operand for 64-bit cmpxchg"),
                        }
                    }
                    _ => panic!(
                        "Expected struct {{ i64, i8 }} as destination operand for 64-bit cmpxchg"
                    ),
                };
                self.write_value(&dst_value);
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
        }

        /* Increment program counter */
        self.pc += 1;

        Ok(())
    }
}
