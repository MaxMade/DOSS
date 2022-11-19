use crate::bitcode::program_counter::ProgramCounter;

use crate::bitcode::instructions::bin_op;
use crate::interpreter::interpreter;
use crate::interpreter::values::value;
use crate::{codes, error};

use num::traits::{CheckedAdd, CheckedMul, CheckedSub, WrappingAdd, WrappingMul, WrappingSub};

impl interpreter::Interpreter {
    /// Interpret `binOp` instruction
    ///
    /// * `bin_op`: Instruction
    pub fn interpret_bin_op(&mut self, bin_op: &bin_op::BinOp) -> Result<(), error::JitError> {
        /* Get left source operand */
        let left_src_operand = &bin_op.left_src_operand;

        /* Get value for source operand */
        let left_src_value = match left_src_operand {
            crate::bitcode::operand::Operand::Constant(constant) => {
                let left_src_value = value::Value::from(constant.clone());
                left_src_value
            }
            crate::bitcode::operand::Operand::Function(_) => {
                panic!("Left source operand of store instruction is function!")
            }
            crate::bitcode::operand::Operand::GlobalVariable(global_var) => {
                let mut left_src_value = self.global_var_values.get(global_var).unwrap().clone();
                self.read_value(&mut left_src_value);
                left_src_value
            }
            crate::bitcode::operand::Operand::LocalVariable(local_var) => {
                let function = self.lookup_function(bin_op.get_pc()).unwrap();
                let stack_frame = self.stack_frames.get(&function).unwrap();
                let mut left_src_value = self.get_value(local_var.clone(), stack_frame).unwrap();
                self.read_value(&mut left_src_value);
                left_src_value
            }
        };

        log::debug!("Value of '{}': {}", left_src_operand, left_src_value);

        /* Get left source operand */
        let right_src_operand = &bin_op.right_src_operand;

        /* Get value for source operand */
        let right_src_value = match right_src_operand {
            crate::bitcode::operand::Operand::Constant(constant) => {
                let right_src_value = value::Value::from(constant.clone());
                right_src_value
            }
            crate::bitcode::operand::Operand::Function(_) => {
                panic!("Right source operand of store instruction is function!")
            }
            crate::bitcode::operand::Operand::GlobalVariable(global_var) => {
                let mut right_src_value = self.global_var_values.get(global_var).unwrap().clone();
                self.read_value(&mut right_src_value);
                right_src_value
            }
            crate::bitcode::operand::Operand::LocalVariable(local_var) => {
                let function = self.lookup_function(bin_op.get_pc()).unwrap();
                let stack_frame = self.stack_frames.get(&function).unwrap();
                let mut right_src_value = self.get_value(local_var.clone(), stack_frame).unwrap();
                self.read_value(&mut right_src_value);
                right_src_value
            }
        };

        log::debug!("Value of '{}': {}", right_src_operand, right_src_value);

        /* Get Destination operand */
        let dst_operand = &bin_op.dst_operand;

        /* Get value for destination operand */
        let mut dst_value = match dst_operand {
            crate::bitcode::operand::Operand::Constant(_) => {
                panic!("Destination operand of binOp instruction must not be a constant!")
            }
            crate::bitcode::operand::Operand::Function(_) => {
                panic!("Destination operand of binOp instruction must not be a function!")
            }
            crate::bitcode::operand::Operand::GlobalVariable(_) => todo!(),
            crate::bitcode::operand::Operand::LocalVariable(local_var) => {
                let function = self.lookup_function(bin_op.get_pc()).unwrap();
                let stack_frame = self.stack_frames.get(&function).unwrap();
                self.get_value(local_var.clone(), stack_frame).unwrap()
            }
        };

        /* Perform arithmetic-logical operation */
        if let (
            value::Value::BoolValue(left_src_value),
            value::Value::BoolValue(right_src_value),
            value::Value::BoolValue(dst_value),
        ) = (&left_src_value, &right_src_value, &mut dst_value)
        {
            let result = match &bin_op.opcode {
                codes::opcode::BinaryOpcode::And => left_src_value.val && right_src_value.val,
                codes::opcode::BinaryOpcode::Or => left_src_value.val || right_src_value.val,
                codes::opcode::BinaryOpcode::Xor => left_src_value.val ^ right_src_value.val,
                _ => panic!(
                    "Unable to perform {} binary operation between two boolean values!",
                    bin_op.opcode
                ),
            };

            dst_value.val = result;
            self.write_value(&value::Value::BoolValue(dst_value.clone()));
        } else if let (
            value::Value::Int8Value(left_src_value),
            value::Value::Int8Value(right_src_value),
            value::Value::Int8Value(dst_value),
        ) = (&left_src_value, &right_src_value, &mut dst_value)
        {
            let result = match Self::interpreter_bin_op_opcode(
                &left_src_value.val,
                &right_src_value.val,
                &bin_op.opcode,
                bin_op.poison_signed_overflow,
                bin_op.poison_unsigned_overflow,
                bin_op.poison_non_exact,
            ) {
                Ok(result) => result,
                Err(error) => {
                    log::error!("Unable to compute result of binary operation: {}", error);
                    return Err(error);
                }
            };

            dst_value.val = result;
            self.write_value(&value::Value::Int8Value(dst_value.clone()));
        } else if let (
            value::Value::Int16Value(left_src_value),
            value::Value::Int16Value(right_src_value),
            value::Value::Int16Value(dst_value),
        ) = (&left_src_value, &right_src_value, &mut dst_value)
        {
            let result = match Self::interpreter_bin_op_opcode(
                &left_src_value.val,
                &right_src_value.val,
                &bin_op.opcode,
                bin_op.poison_signed_overflow,
                bin_op.poison_unsigned_overflow,
                bin_op.poison_non_exact,
            ) {
                Ok(result) => result,
                Err(error) => {
                    log::error!("Unable to compute result of binary operation: {}", error);
                    return Err(error);
                }
            };

            dst_value.val = result;
            self.write_value(&value::Value::Int16Value(dst_value.clone()));
        } else if let (
            value::Value::Int32Value(left_src_value),
            value::Value::Int32Value(right_src_value),
            value::Value::Int32Value(dst_value),
        ) = (&left_src_value, &right_src_value, &mut dst_value)
        {
            let result = match Self::interpreter_bin_op_opcode(
                &left_src_value.val,
                &right_src_value.val,
                &bin_op.opcode,
                bin_op.poison_signed_overflow,
                bin_op.poison_unsigned_overflow,
                bin_op.poison_non_exact,
            ) {
                Ok(result) => result,
                Err(error) => {
                    log::error!("Unable to compute result of binary operation: {}", error);
                    return Err(error);
                }
            };

            dst_value.val = result;
            self.write_value(&value::Value::Int32Value(dst_value.clone()));
        } else if let (
            value::Value::Int64Value(left_src_value),
            value::Value::Int64Value(right_src_value),
            value::Value::Int64Value(dst_value),
        ) = (&left_src_value, &right_src_value, &mut dst_value)
        {
            let result = match Self::interpreter_bin_op_opcode(
                &left_src_value.val,
                &right_src_value.val,
                &bin_op.opcode,
                bin_op.poison_signed_overflow,
                bin_op.poison_unsigned_overflow,
                bin_op.poison_non_exact,
            ) {
                Ok(result) => result,
                Err(error) => {
                    log::error!("Unable to compute result of binary operation: {}", error);
                    return Err(error);
                }
            };

            dst_value.val = result;
            self.write_value(&value::Value::Int64Value(dst_value.clone()));
        } else {
            let error = error::JitError::NonCompatibleType;
            log::error!(
                "Unable to perform binary operation on non-integer values: {}",
                error
            );
            return Err(error);
        }

        /* Increment program counter */
        self.pc += 1;

        Ok(())
    }

    fn interpreter_bin_op_opcode<
        T: Ord
            + From<i8>
            + WrappingAdd
            + CheckedAdd
            + WrappingSub
            + CheckedSub
            + WrappingMul
            + CheckedMul,
    >(
        left: &T,
        right: &T,
        opcode: &codes::opcode::BinaryOpcode,
        poison_signed_overflow: bool,
        poison_unsigned_overflow: bool,
        poison_non_exact: bool,
    ) -> Result<T, error::JitError> {
        match opcode {
            codes::opcode::BinaryOpcode::Add => {
                return Self::interpreter_bin_op_add(
                    left,
                    right,
                    poison_signed_overflow,
                    poison_unsigned_overflow,
                    poison_non_exact,
                )
            }
            codes::opcode::BinaryOpcode::Sub => {
                return Self::interpreter_bin_op_sub(
                    left,
                    right,
                    poison_signed_overflow,
                    poison_unsigned_overflow,
                    poison_non_exact,
                )
            }
            codes::opcode::BinaryOpcode::Mul => {
                return Self::interpreter_bin_op_mul(
                    left,
                    right,
                    poison_signed_overflow,
                    poison_unsigned_overflow,
                    poison_non_exact,
                )
            }
            codes::opcode::BinaryOpcode::Udiv => todo!(),
            codes::opcode::BinaryOpcode::Sdiv => todo!(),
            codes::opcode::BinaryOpcode::Urem => todo!(),
            codes::opcode::BinaryOpcode::Srem => todo!(),
            codes::opcode::BinaryOpcode::Shl => todo!(),
            codes::opcode::BinaryOpcode::Lshr => todo!(),
            codes::opcode::BinaryOpcode::Ashr => todo!(),
            codes::opcode::BinaryOpcode::And => todo!(),
            codes::opcode::BinaryOpcode::Or => todo!(),
            codes::opcode::BinaryOpcode::Xor => todo!(),
        }
    }

    fn interpreter_bin_op_add<T: Ord + From<i8> + WrappingAdd + CheckedAdd>(
        left: &T,
        right: &T,
        poison_signed_overflow: bool,
        poison_unsigned_overflow: bool,
        _poison_non_exact: bool,
    ) -> Result<T, error::JitError> {
        if poison_signed_overflow {
            if left < &T::from(0) && right < &T::from(0)
                || left > &T::from(0) && right > &T::from(0)
            {
                match left.checked_add(right) {
                    Some(result) => return Ok(result),
                    None => return Err(error::JitError::PoisonValue),
                };
            }
        }

        if poison_unsigned_overflow {
            if left > &T::from(0) && right > &T::from(0) {
                match left.checked_add(right) {
                    Some(result) => return Ok(result),
                    None => return Err(error::JitError::PoisonValue),
                };
            }
        }

        return Ok(left.wrapping_add(right));
    }

    fn interpreter_bin_op_sub<T: Ord + From<i8> + WrappingSub + CheckedSub>(
        left: &T,
        right: &T,
        poison_signed_overflow: bool,
        poison_unsigned_overflow: bool,
        _poison_non_exact: bool,
    ) -> Result<T, error::JitError> {
        if poison_signed_overflow {
            if left < &T::from(0) && right > &T::from(0)
                || left > &T::from(0) && right < &T::from(0)
            {
                match left.checked_sub(right) {
                    Some(result) => return Ok(result),
                    None => return Err(error::JitError::PoisonValue),
                };
            }
        }

        if poison_unsigned_overflow {
            match left.checked_sub(right) {
                Some(result) => return Ok(result),
                None => return Err(error::JitError::PoisonValue),
            };
        }

        return Ok(left.wrapping_sub(right));
    }

    fn interpreter_bin_op_mul<T: Ord + From<i8> + WrappingMul + CheckedMul>(
        left: &T,
        right: &T,
        poison_signed_overflow: bool,
        poison_unsigned_overflow: bool,
        _poison_non_exact: bool,
    ) -> Result<T, error::JitError> {
        if poison_signed_overflow || poison_unsigned_overflow {
            match left.checked_mul(right) {
                Some(result) => return Ok(result),
                None => return Err(error::JitError::PoisonValue),
            };
        }

        return Ok(left.wrapping_mul(right));
    }
}
