use core::mem::size_of;

use crate::{bitcode::program_counter::ProgramCounter, parser::codes};

use crate::bitcode::instructions::bin_op;
use crate::error;
use crate::interpreter::interpreter;
use crate::interpreter::values::value;

use num::traits::{
    CheckedAdd, CheckedDiv, CheckedMul, CheckedRem, CheckedShl, CheckedShr, CheckedSub, One,
    PrimInt, ToPrimitive, WrappingAdd, WrappingMul, WrappingSub, Zero,
};

impl interpreter::Interpreter {
    /// Interpret `binOp` instruction
    ///
    /// * `bin_op`: Instruction
    pub fn interpret_bin_op(&mut self, bin_op: &bin_op::BinOp) -> Result<(), error::JitError> {
        /* Get left source operand */
        let left_src_operand = &bin_op.left_src_operand;

        /* Get value for source operand */
        let left_src_value = match &*left_src_operand.as_ref() {
            crate::bitcode::operand::Operand::Constant(constant) => {
                let left_src_value = self.get_value_from_constant(constant.clone());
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
            crate::bitcode::operand::Operand::__UNINITIALIZED => {
                panic!("Unable to get value from uninitialized left source operand!");
            }
        };

        log::debug!("Value of '{}': {}", left_src_operand, left_src_value);

        /* Get left source operand */
        let right_src_operand = &bin_op.right_src_operand;

        /* Get value for source operand */
        let right_src_value = match &*right_src_operand.as_ref() {
            crate::bitcode::operand::Operand::Constant(constant) => {
                let right_src_value = self.get_value_from_constant(constant.clone());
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
            crate::bitcode::operand::Operand::__UNINITIALIZED => {
                panic!("Unable to get value from uninitialized right source operand!");
            }
        };

        log::debug!("Value of '{}': {}", right_src_operand, right_src_value);

        /* Get Destination operand */
        let dst_operand = &bin_op.dst_operand;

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
                let function = self.lookup_function(bin_op.get_pc()).unwrap();
                let stack_frame = self.stack_frames.get(&function).unwrap();
                self.get_value(local_var.clone(), stack_frame).unwrap()
            }
            crate::bitcode::operand::Operand::__UNINITIALIZED => {
                panic!("Unable to get value from uninitialized destination operand!");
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
                codes::opcode::BinaryOpcode::And => left_src_value.val & right_src_value.val,
                codes::opcode::BinaryOpcode::Or => left_src_value.val | right_src_value.val,
                codes::opcode::BinaryOpcode::Xor => left_src_value.val ^ right_src_value.val,
                _ => panic!(
                    "Unable to compute result of binary operation '{}' for boolean values!",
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
            let result = match &bin_op.opcode {
                codes::opcode::BinaryOpcode::Add => Self::interpreter_bin_op_add(
                    &left_src_value.val,
                    &right_src_value.val,
                    bin_op.poison_signed_overflow,
                    bin_op.poison_unsigned_overflow,
                    bin_op.poison_non_exact,
                ),
                codes::opcode::BinaryOpcode::Sub => Self::interpreter_bin_op_sub(
                    &left_src_value.val,
                    &right_src_value.val,
                    bin_op.poison_signed_overflow,
                    bin_op.poison_unsigned_overflow,
                    bin_op.poison_non_exact,
                ),
                codes::opcode::BinaryOpcode::Mul => Self::interpreter_bin_op_mul(
                    &left_src_value.val,
                    &right_src_value.val,
                    bin_op.poison_signed_overflow,
                    bin_op.poison_unsigned_overflow,
                    bin_op.poison_non_exact,
                ),
                codes::opcode::BinaryOpcode::Udiv => Self::interpreter_bin_op_udiv(
                    &(left_src_value.val as u8),
                    &(right_src_value.val as u8),
                    bin_op.poison_signed_overflow,
                    bin_op.poison_unsigned_overflow,
                    bin_op.poison_non_exact,
                )
                .map(|e| e as i8),
                codes::opcode::BinaryOpcode::Sdiv => Self::interpreter_bin_op_sdiv(
                    &left_src_value.val,
                    &right_src_value.val,
                    bin_op.poison_signed_overflow,
                    bin_op.poison_unsigned_overflow,
                    bin_op.poison_non_exact,
                ),
                codes::opcode::BinaryOpcode::Urem => Self::interpreter_bin_op_urem(
                    &(left_src_value.val as u8),
                    &(right_src_value.val as u8),
                    bin_op.poison_signed_overflow,
                    bin_op.poison_unsigned_overflow,
                    bin_op.poison_non_exact,
                )
                .map(|e| e as i8),
                codes::opcode::BinaryOpcode::Srem => Self::interpreter_bin_op_srem(
                    &left_src_value.val,
                    &right_src_value.val,
                    bin_op.poison_signed_overflow,
                    bin_op.poison_unsigned_overflow,
                    bin_op.poison_non_exact,
                ),
                codes::opcode::BinaryOpcode::Shl => Self::interpreter_bin_op_shl(
                    &left_src_value.val,
                    &right_src_value.val,
                    bin_op.poison_signed_overflow,
                    bin_op.poison_unsigned_overflow,
                    bin_op.poison_non_exact,
                ),
                codes::opcode::BinaryOpcode::Lshr => Self::interpreter_bin_op_lshr(
                    &left_src_value.val,
                    &right_src_value.val,
                    bin_op.poison_signed_overflow,
                    bin_op.poison_unsigned_overflow,
                    bin_op.poison_non_exact,
                ),
                codes::opcode::BinaryOpcode::Ashr => Self::interpreter_bin_op_ashr(
                    &left_src_value.val,
                    &right_src_value.val,
                    bin_op.poison_signed_overflow,
                    bin_op.poison_unsigned_overflow,
                    bin_op.poison_non_exact,
                ),
                codes::opcode::BinaryOpcode::And => Ok(left_src_value.val & right_src_value.val),
                codes::opcode::BinaryOpcode::Or => Ok(left_src_value.val | right_src_value.val),
                codes::opcode::BinaryOpcode::Xor => Ok(left_src_value.val ^ right_src_value.val),
            };

            let result = match result {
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
            let result = match &bin_op.opcode {
                codes::opcode::BinaryOpcode::Add => Self::interpreter_bin_op_add(
                    &left_src_value.val,
                    &right_src_value.val,
                    bin_op.poison_signed_overflow,
                    bin_op.poison_unsigned_overflow,
                    bin_op.poison_non_exact,
                ),
                codes::opcode::BinaryOpcode::Sub => Self::interpreter_bin_op_sub(
                    &left_src_value.val,
                    &right_src_value.val,
                    bin_op.poison_signed_overflow,
                    bin_op.poison_unsigned_overflow,
                    bin_op.poison_non_exact,
                ),
                codes::opcode::BinaryOpcode::Mul => Self::interpreter_bin_op_mul(
                    &left_src_value.val,
                    &right_src_value.val,
                    bin_op.poison_signed_overflow,
                    bin_op.poison_unsigned_overflow,
                    bin_op.poison_non_exact,
                ),
                codes::opcode::BinaryOpcode::Udiv => Self::interpreter_bin_op_udiv(
                    &(left_src_value.val as u16),
                    &(right_src_value.val as u16),
                    bin_op.poison_signed_overflow,
                    bin_op.poison_unsigned_overflow,
                    bin_op.poison_non_exact,
                )
                .map(|e| e as i16),
                codes::opcode::BinaryOpcode::Sdiv => Self::interpreter_bin_op_sdiv(
                    &left_src_value.val,
                    &right_src_value.val,
                    bin_op.poison_signed_overflow,
                    bin_op.poison_unsigned_overflow,
                    bin_op.poison_non_exact,
                ),
                codes::opcode::BinaryOpcode::Urem => Self::interpreter_bin_op_urem(
                    &(left_src_value.val as u16),
                    &(right_src_value.val as u16),
                    bin_op.poison_signed_overflow,
                    bin_op.poison_unsigned_overflow,
                    bin_op.poison_non_exact,
                )
                .map(|e| e as i16),
                codes::opcode::BinaryOpcode::Srem => Self::interpreter_bin_op_srem(
                    &left_src_value.val,
                    &right_src_value.val,
                    bin_op.poison_signed_overflow,
                    bin_op.poison_unsigned_overflow,
                    bin_op.poison_non_exact,
                ),
                codes::opcode::BinaryOpcode::Shl => Self::interpreter_bin_op_shl(
                    &left_src_value.val,
                    &right_src_value.val,
                    bin_op.poison_signed_overflow,
                    bin_op.poison_unsigned_overflow,
                    bin_op.poison_non_exact,
                ),
                codes::opcode::BinaryOpcode::Lshr => Self::interpreter_bin_op_lshr(
                    &left_src_value.val,
                    &right_src_value.val,
                    bin_op.poison_signed_overflow,
                    bin_op.poison_unsigned_overflow,
                    bin_op.poison_non_exact,
                ),
                codes::opcode::BinaryOpcode::Ashr => Self::interpreter_bin_op_ashr(
                    &left_src_value.val,
                    &right_src_value.val,
                    bin_op.poison_signed_overflow,
                    bin_op.poison_unsigned_overflow,
                    bin_op.poison_non_exact,
                ),
                codes::opcode::BinaryOpcode::And => Ok(left_src_value.val & right_src_value.val),
                codes::opcode::BinaryOpcode::Or => Ok(left_src_value.val | right_src_value.val),
                codes::opcode::BinaryOpcode::Xor => Ok(left_src_value.val ^ right_src_value.val),
            };

            let result = match result {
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
            let result = match &bin_op.opcode {
                codes::opcode::BinaryOpcode::Add => Self::interpreter_bin_op_add(
                    &left_src_value.val,
                    &right_src_value.val,
                    bin_op.poison_signed_overflow,
                    bin_op.poison_unsigned_overflow,
                    bin_op.poison_non_exact,
                ),
                codes::opcode::BinaryOpcode::Sub => Self::interpreter_bin_op_sub(
                    &left_src_value.val,
                    &right_src_value.val,
                    bin_op.poison_signed_overflow,
                    bin_op.poison_unsigned_overflow,
                    bin_op.poison_non_exact,
                ),
                codes::opcode::BinaryOpcode::Mul => Self::interpreter_bin_op_mul(
                    &left_src_value.val,
                    &right_src_value.val,
                    bin_op.poison_signed_overflow,
                    bin_op.poison_unsigned_overflow,
                    bin_op.poison_non_exact,
                ),
                codes::opcode::BinaryOpcode::Udiv => Self::interpreter_bin_op_udiv(
                    &(left_src_value.val as u32),
                    &(right_src_value.val as u32),
                    bin_op.poison_signed_overflow,
                    bin_op.poison_unsigned_overflow,
                    bin_op.poison_non_exact,
                )
                .map(|e| e as i32),
                codes::opcode::BinaryOpcode::Sdiv => Self::interpreter_bin_op_sdiv(
                    &left_src_value.val,
                    &right_src_value.val,
                    bin_op.poison_signed_overflow,
                    bin_op.poison_unsigned_overflow,
                    bin_op.poison_non_exact,
                ),
                codes::opcode::BinaryOpcode::Urem => Self::interpreter_bin_op_urem(
                    &(left_src_value.val as u32),
                    &(right_src_value.val as u32),
                    bin_op.poison_signed_overflow,
                    bin_op.poison_unsigned_overflow,
                    bin_op.poison_non_exact,
                )
                .map(|e| e as i32),
                codes::opcode::BinaryOpcode::Srem => Self::interpreter_bin_op_srem(
                    &left_src_value.val,
                    &right_src_value.val,
                    bin_op.poison_signed_overflow,
                    bin_op.poison_unsigned_overflow,
                    bin_op.poison_non_exact,
                ),
                codes::opcode::BinaryOpcode::Shl => Self::interpreter_bin_op_shl(
                    &left_src_value.val,
                    &right_src_value.val,
                    bin_op.poison_signed_overflow,
                    bin_op.poison_unsigned_overflow,
                    bin_op.poison_non_exact,
                ),
                codes::opcode::BinaryOpcode::Lshr => Self::interpreter_bin_op_lshr(
                    &left_src_value.val,
                    &right_src_value.val,
                    bin_op.poison_signed_overflow,
                    bin_op.poison_unsigned_overflow,
                    bin_op.poison_non_exact,
                ),
                codes::opcode::BinaryOpcode::Ashr => Self::interpreter_bin_op_ashr(
                    &left_src_value.val,
                    &right_src_value.val,
                    bin_op.poison_signed_overflow,
                    bin_op.poison_unsigned_overflow,
                    bin_op.poison_non_exact,
                ),
                codes::opcode::BinaryOpcode::And => Ok(left_src_value.val & right_src_value.val),
                codes::opcode::BinaryOpcode::Or => Ok(left_src_value.val | right_src_value.val),
                codes::opcode::BinaryOpcode::Xor => Ok(left_src_value.val ^ right_src_value.val),
            };

            let result = match result {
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
            let result = match &bin_op.opcode {
                codes::opcode::BinaryOpcode::Add => Self::interpreter_bin_op_add(
                    &left_src_value.val,
                    &right_src_value.val,
                    bin_op.poison_signed_overflow,
                    bin_op.poison_unsigned_overflow,
                    bin_op.poison_non_exact,
                ),
                codes::opcode::BinaryOpcode::Sub => Self::interpreter_bin_op_sub(
                    &left_src_value.val,
                    &right_src_value.val,
                    bin_op.poison_signed_overflow,
                    bin_op.poison_unsigned_overflow,
                    bin_op.poison_non_exact,
                ),
                codes::opcode::BinaryOpcode::Mul => Self::interpreter_bin_op_mul(
                    &left_src_value.val,
                    &right_src_value.val,
                    bin_op.poison_signed_overflow,
                    bin_op.poison_unsigned_overflow,
                    bin_op.poison_non_exact,
                ),
                codes::opcode::BinaryOpcode::Udiv => Self::interpreter_bin_op_udiv(
                    &(left_src_value.val as u64),
                    &(right_src_value.val as u64),
                    bin_op.poison_signed_overflow,
                    bin_op.poison_unsigned_overflow,
                    bin_op.poison_non_exact,
                )
                .map(|e| e as i64),
                codes::opcode::BinaryOpcode::Sdiv => Self::interpreter_bin_op_sdiv(
                    &left_src_value.val,
                    &right_src_value.val,
                    bin_op.poison_signed_overflow,
                    bin_op.poison_unsigned_overflow,
                    bin_op.poison_non_exact,
                ),
                codes::opcode::BinaryOpcode::Urem => Self::interpreter_bin_op_urem(
                    &(left_src_value.val as u64),
                    &(right_src_value.val as u64),
                    bin_op.poison_signed_overflow,
                    bin_op.poison_unsigned_overflow,
                    bin_op.poison_non_exact,
                )
                .map(|e| e as i64),
                codes::opcode::BinaryOpcode::Srem => Self::interpreter_bin_op_srem(
                    &left_src_value.val,
                    &right_src_value.val,
                    bin_op.poison_signed_overflow,
                    bin_op.poison_unsigned_overflow,
                    bin_op.poison_non_exact,
                ),
                codes::opcode::BinaryOpcode::Shl => Self::interpreter_bin_op_shl(
                    &left_src_value.val,
                    &right_src_value.val,
                    bin_op.poison_signed_overflow,
                    bin_op.poison_unsigned_overflow,
                    bin_op.poison_non_exact,
                ),
                codes::opcode::BinaryOpcode::Lshr => Self::interpreter_bin_op_lshr(
                    &left_src_value.val,
                    &right_src_value.val,
                    bin_op.poison_signed_overflow,
                    bin_op.poison_unsigned_overflow,
                    bin_op.poison_non_exact,
                ),
                codes::opcode::BinaryOpcode::Ashr => Self::interpreter_bin_op_ashr(
                    &left_src_value.val,
                    &right_src_value.val,
                    bin_op.poison_signed_overflow,
                    bin_op.poison_unsigned_overflow,
                    bin_op.poison_non_exact,
                ),
                codes::opcode::BinaryOpcode::And => Ok(left_src_value.val & right_src_value.val),
                codes::opcode::BinaryOpcode::Or => Ok(left_src_value.val | right_src_value.val),
                codes::opcode::BinaryOpcode::Xor => Ok(left_src_value.val ^ right_src_value.val),
            };

            let result = match result {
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
    fn interpreter_bin_op_add<T: Ord + Zero + WrappingAdd + CheckedAdd>(
        left: &T,
        right: &T,
        poison_signed_overflow: bool,
        poison_unsigned_overflow: bool,
        _poison_non_exact: bool,
    ) -> Result<T, error::JitError> {
        if poison_signed_overflow {
            if left < &T::zero() && right < &T::zero() || left > &T::zero() && right > &T::zero() {
                match left.checked_add(right) {
                    Some(result) => return Ok(result),
                    None => return Err(error::JitError::PoisonValue),
                };
            }
        }

        if poison_unsigned_overflow {
            if left > &T::zero() && right > &T::zero() {
                match left.checked_add(right) {
                    Some(result) => return Ok(result),
                    None => return Err(error::JitError::PoisonValue),
                };
            }
        }

        return Ok(left.wrapping_add(right));
    }

    fn interpreter_bin_op_sub<T: Ord + Zero + WrappingSub + CheckedSub>(
        left: &T,
        right: &T,
        poison_signed_overflow: bool,
        poison_unsigned_overflow: bool,
        _poison_non_exact: bool,
    ) -> Result<T, error::JitError> {
        if poison_signed_overflow {
            if left < &T::zero() && right > &T::zero() || left > &T::zero() && right < &T::zero() {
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

    fn interpreter_bin_op_mul<T: Ord + Zero + WrappingMul + CheckedMul>(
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

    fn interpreter_bin_op_udiv<T: Ord + Zero + CheckedDiv + CheckedMul>(
        left: &T,
        right: &T,
        _poison_signed_overflow: bool,
        _poison_unsigned_overflow: bool,
        poison_non_exact: bool,
    ) -> Result<T, error::JitError> {
        let result = match left.checked_div(right) {
            Some(result) => result,
            None => return Err(error::JitError::PoisonValue),
        };

        if poison_non_exact {
            let expected_left = match result.checked_mul(right) {
                Some(expected_left) => expected_left,
                None => return Err(error::JitError::PoisonValue),
            };

            if left != &expected_left {
                return Err(error::JitError::PoisonValue);
            }
        }

        return Ok(result);
    }

    fn interpreter_bin_op_sdiv<T: Ord + Zero + CheckedDiv + CheckedMul>(
        left: &T,
        right: &T,
        _poison_signed_overflow: bool,
        _poison_unsigned_overflow: bool,
        poison_non_exact: bool,
    ) -> Result<T, error::JitError> {
        let result = match left.checked_div(right) {
            Some(result) => result,
            None => return Err(error::JitError::PoisonValue),
        };

        if poison_non_exact {
            let expected_left = match result.checked_mul(right) {
                Some(expected_left) => expected_left,
                None => return Err(error::JitError::PoisonValue),
            };

            if left != &expected_left {
                return Err(error::JitError::PoisonValue);
            }
        }

        return Ok(result);
    }

    fn interpreter_bin_op_urem<T: CheckedRem>(
        left: &T,
        right: &T,
        _poison_signed_overflow: bool,
        _poison_unsigned_overflow: bool,
        _poison_non_exact: bool,
    ) -> Result<T, error::JitError> {
        match left.checked_rem(right) {
            Some(result) => return Ok(result),
            None => return Err(error::JitError::PoisonValue),
        };
    }

    fn interpreter_bin_op_srem<T: CheckedRem>(
        left: &T,
        right: &T,
        _poison_signed_overflow: bool,
        _poison_unsigned_overflow: bool,
        _poison_non_exact: bool,
    ) -> Result<T, error::JitError> {
        match left.checked_rem(right) {
            Some(result) => return Ok(result),
            None => return Err(error::JitError::PoisonValue),
        };
    }

    fn interpreter_bin_op_shl<T: PartialOrd + ToPrimitive + CheckedShl + PrimInt + Zero>(
        left: &T,
        right: &T,
        poison_signed_overflow: bool,
        poison_unsigned_overflow: bool,
        _poison_non_exact: bool,
    ) -> Result<T, error::JitError> {
        let result = match left.checked_shl(right.to_u32().unwrap()) {
            Some(result) => result,
            None => return Err(error::JitError::PoisonValue),
        };

        /* Produces a poison value if it shifts out any non-zero bits */
        if poison_unsigned_overflow {
            if result.count_zeros() != left.count_zeros() {
                return Err(error::JitError::PoisonValue);
            }
        }

        /* Produces a poison value if it shifts out any bits that disagree with the resultant sign bit */
        if poison_signed_overflow {
            if (left >= &T::zero() && &result < &T::zero())
                || (left < &T::zero() && &result >= &T::zero())
            {
                return Err(error::JitError::PoisonValue);
            }
        }

        return Ok(result);
    }

    fn interpreter_bin_op_lshr<T: PartialOrd + ToPrimitive + CheckedShr + PrimInt + Zero>(
        left: &T,
        right: &T,
        _poison_signed_overflow: bool,
        _poison_unsigned_overflow: bool,
        poison_non_exact: bool,
    ) -> Result<T, error::JitError> {
        let result = match left.checked_shr(right.to_u32().unwrap()) {
            Some(result) => result,
            None => return Err(error::JitError::PoisonValue),
        };

        /* Produces a poison value if any of the bits shifted out are non-zero */
        if poison_non_exact {
            if result.count_zeros() != left.count_zeros() {
                return Err(error::JitError::PoisonValue);
            }
        }

        return Ok(result);
    }

    fn interpreter_bin_op_ashr<
        T: PartialOrd + ToPrimitive + CheckedShr + CheckedShl + PrimInt + Zero + One,
    >(
        left: &T,
        right: &T,
        _poison_signed_overflow: bool,
        _poison_unsigned_overflow: bool,
        poison_non_exact: bool,
    ) -> Result<T, error::JitError> {
        let mut result = match left.checked_shr(right.to_u32().unwrap()) {
            Some(result) => result,
            None => return Err(error::JitError::PoisonValue),
        };

        /* XXX: Turn logical shift into arithmetic one */
        let bit = T::one()
            .checked_shl((size_of::<T>() * 8) as u32 - 1)
            .unwrap();
        let bit = *left & bit;
        result = result | bit;

        /* Produces a poison value if any of the bits shifted out are non-zero */
        if poison_non_exact {
            if result.count_zeros() != left.count_zeros() {
                return Err(error::JitError::PoisonValue);
            }
        }

        return Ok(result);
    }
}
