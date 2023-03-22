use crate::bitcode::blocks::r#type::Typed;
use crate::bitcode::program_counter::ProgramCounter;

use crate::bitcode::instructions::icmp;
use crate::error;
use crate::interpreter::interpreter;
use crate::interpreter::values::value;
use crate::parser::codes;

impl interpreter::Interpreter {
    /// Interpret `icmp` instruction
    ///
    /// * `icmp`: Instruction
    pub fn interpret_icmp(&mut self, icmp: &icmp::ICmp) -> Result<(), error::JitError> {
        /* Get left source operand */
        let left_src_operand = &icmp.left_src_operand;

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
                let function = self.lookup_function(icmp.get_pc()).unwrap();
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
        let right_src_operand = &icmp.right_src_operand;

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
                let function = self.lookup_function(icmp.get_pc()).unwrap();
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

        /* Perform actual comparision */
        let result = Self::compare(&icmp.kind, &left_src_value, &right_src_value);

        /* Get destination operand */
        let dst_operand = &icmp.dst_operand;

        /* Write restult back */
        match &*dst_operand.as_ref() {
            crate::bitcode::operand::Operand::Constant(_) => {
                panic!("Destination operand of icmp instruction must not be a constant!")
            }
            crate::bitcode::operand::Operand::Function(_) => {
                panic!("Destination operand of icmp instruction must not be a function!")
            }
            crate::bitcode::operand::Operand::GlobalVariable(_) => todo!(),
            crate::bitcode::operand::Operand::LocalVariable(local_var) => {
                let function = self.lookup_function(icmp.get_pc()).unwrap();
                let stack_frame = self.stack_frames.get(&function).unwrap();
                let mut dst_value = self.get_value(local_var.clone(), stack_frame).unwrap();

                /* Update internal value */
                match &mut dst_value {
                    value::Value::BoolValue(value) => value.val = result,
                    _ => panic!("Destination operand must be boolean value!"),
                }

                /* Write value to memory */
                self.write_value(&dst_value);

                log::debug!("Value of '{}': {}", dst_operand, dst_value);
            }
            crate::bitcode::operand::Operand::__UNINITIALIZED => {
                panic!("Unable to get value from uninitialized destination operand!");
            }
        };

        /* Increment program counter */
        self.pc += 1;

        Ok(())
    }

    fn compare(
        kind: &codes::opcode::CmpPredicateCodes,
        left: &value::Value,
        right: &value::Value,
    ) -> bool {
        if let (value::Value::BoolValue(left), value::Value::BoolValue(right)) = (left, right) {
            match kind {
                codes::opcode::CmpPredicateCodes::ICmpEq => return left.val == right.val,
                codes::opcode::CmpPredicateCodes::ICmpNe => return left.val != right.val,
                codes::opcode::CmpPredicateCodes::ICmpUgt => panic!(
                    "Unexpected comparision predicate for icmp between two boolean values: {}",
                    kind
                ),
                codes::opcode::CmpPredicateCodes::ICmpUge => panic!(
                    "Unexpected comparision predicate for icmp between two boolean values: {}",
                    kind
                ),
                codes::opcode::CmpPredicateCodes::ICmpUlt => panic!(
                    "Unexpected comparision predicate for icmp between two boolean values: {}",
                    kind
                ),
                codes::opcode::CmpPredicateCodes::ICmpUle => panic!(
                    "Unexpected comparision predicate for icmp between two boolean values: {}",
                    kind
                ),
                codes::opcode::CmpPredicateCodes::ICmpSgt => panic!(
                    "Unexpected comparision predicate for icmp between two boolean values: {}",
                    kind
                ),
                codes::opcode::CmpPredicateCodes::ICmpSge => panic!(
                    "Unexpected comparision predicate for icmp between two boolean values: {}",
                    kind
                ),
                codes::opcode::CmpPredicateCodes::ICmpSlt => panic!(
                    "Unexpected comparision predicate for icmp between two boolean values: {}",
                    kind
                ),
                codes::opcode::CmpPredicateCodes::ICmpSle => panic!(
                    "Unexpected comparision predicate for icmp between two boolean values: {}",
                    kind
                ),
                _ => panic!("Unexpected comparision predicate for icmp instruction!"),
            }
        }

        if let (value::Value::Int8Value(left), value::Value::Int8Value(right)) = (left, right) {
            match kind {
                codes::opcode::CmpPredicateCodes::ICmpEq => return left.val == right.val,
                codes::opcode::CmpPredicateCodes::ICmpNe => return left.val != right.val,
                codes::opcode::CmpPredicateCodes::ICmpUgt => {
                    return (left.val as u8) > (right.val as u8)
                }
                codes::opcode::CmpPredicateCodes::ICmpUge => {
                    return (left.val as u8) >= (right.val as u8)
                }
                codes::opcode::CmpPredicateCodes::ICmpUlt => {
                    return (left.val as u8) < (right.val as u8)
                }
                codes::opcode::CmpPredicateCodes::ICmpUle => {
                    return (left.val as u8) <= (right.val as u8)
                }
                codes::opcode::CmpPredicateCodes::ICmpSgt => {
                    return (left.val as i8) > (right.val as i8)
                }
                codes::opcode::CmpPredicateCodes::ICmpSge => {
                    return (left.val as i8) >= (right.val as i8)
                }
                codes::opcode::CmpPredicateCodes::ICmpSlt => {
                    return (left.val as i8) < (right.val as i8)
                }
                codes::opcode::CmpPredicateCodes::ICmpSle => {
                    return (left.val as i8) <= (right.val as i8)
                }
                _ => panic!("Unexpected comparision predicate for icmp instruction!"),
            }
        }

        if let (value::Value::Int16Value(left), value::Value::Int16Value(right)) = (left, right) {
            match kind {
                codes::opcode::CmpPredicateCodes::ICmpEq => return left.val == right.val,
                codes::opcode::CmpPredicateCodes::ICmpNe => return left.val != right.val,
                codes::opcode::CmpPredicateCodes::ICmpUgt => {
                    return (left.val as u16) > (right.val as u16)
                }
                codes::opcode::CmpPredicateCodes::ICmpUge => {
                    return (left.val as u16) >= (right.val as u16)
                }
                codes::opcode::CmpPredicateCodes::ICmpUlt => {
                    return (left.val as u16) < (right.val as u16)
                }
                codes::opcode::CmpPredicateCodes::ICmpUle => {
                    return (left.val as u16) <= (right.val as u16)
                }
                codes::opcode::CmpPredicateCodes::ICmpSgt => {
                    return (left.val as i16) > (right.val as i16)
                }
                codes::opcode::CmpPredicateCodes::ICmpSge => {
                    return (left.val as i16) >= (right.val as i16)
                }
                codes::opcode::CmpPredicateCodes::ICmpSlt => {
                    return (left.val as i16) < (right.val as i16)
                }
                codes::opcode::CmpPredicateCodes::ICmpSle => {
                    return (left.val as i16) <= (right.val as i16)
                }
                _ => panic!("Unexpected comparision predicate for icmp instruction!"),
            }
        }

        if let (value::Value::Int32Value(left), value::Value::Int32Value(right)) = (left, right) {
            match kind {
                codes::opcode::CmpPredicateCodes::ICmpEq => return left.val == right.val,
                codes::opcode::CmpPredicateCodes::ICmpNe => return left.val != right.val,
                codes::opcode::CmpPredicateCodes::ICmpUgt => {
                    return (left.val as u32) > (right.val as u32)
                }
                codes::opcode::CmpPredicateCodes::ICmpUge => {
                    return (left.val as u32) >= (right.val as u32)
                }
                codes::opcode::CmpPredicateCodes::ICmpUlt => {
                    return (left.val as u32) < (right.val as u32)
                }
                codes::opcode::CmpPredicateCodes::ICmpUle => {
                    return (left.val as u32) <= (right.val as u32)
                }
                codes::opcode::CmpPredicateCodes::ICmpSgt => {
                    return (left.val as i32) > (right.val as i32)
                }
                codes::opcode::CmpPredicateCodes::ICmpSge => {
                    return (left.val as i32) >= (right.val as i32)
                }
                codes::opcode::CmpPredicateCodes::ICmpSlt => {
                    return (left.val as i32) < (right.val as i32)
                }
                codes::opcode::CmpPredicateCodes::ICmpSle => {
                    return (left.val as i32) <= (right.val as i32)
                }
                _ => panic!("Unexpected comparision predicate for icmp instruction!"),
            }
        }

        if let (value::Value::Int64Value(left), value::Value::Int64Value(right)) = (left, right) {
            match kind {
                codes::opcode::CmpPredicateCodes::ICmpEq => return left.val == right.val,
                codes::opcode::CmpPredicateCodes::ICmpNe => return left.val != right.val,
                codes::opcode::CmpPredicateCodes::ICmpUgt => {
                    return (left.val as u64) > (right.val as u64)
                }
                codes::opcode::CmpPredicateCodes::ICmpUge => {
                    return (left.val as u64) >= (right.val as u64)
                }
                codes::opcode::CmpPredicateCodes::ICmpUlt => {
                    return (left.val as u64) < (right.val as u64)
                }
                codes::opcode::CmpPredicateCodes::ICmpUle => {
                    return (left.val as u64) <= (right.val as u64)
                }
                codes::opcode::CmpPredicateCodes::ICmpSgt => {
                    return (left.val as i64) > (right.val as i64)
                }
                codes::opcode::CmpPredicateCodes::ICmpSge => {
                    return (left.val as i64) >= (right.val as i64)
                }
                codes::opcode::CmpPredicateCodes::ICmpSlt => {
                    return (left.val as i64) < (right.val as i64)
                }
                codes::opcode::CmpPredicateCodes::ICmpSle => {
                    return (left.val as i64) <= (right.val as i64)
                }
                _ => panic!("Unexpected comparision predicate for icmp instruction!"),
            }
        }

        if let (value::Value::PointerValue(left), value::Value::PointerValue(right)) = (left, right)
        {
            match kind {
                codes::opcode::CmpPredicateCodes::ICmpEq => return left.val == right.val,
                codes::opcode::CmpPredicateCodes::ICmpNe => return left.val != right.val,
                codes::opcode::CmpPredicateCodes::ICmpUgt => {
                    return (left.val as *const u8) > (right.val as *const u8)
                }
                codes::opcode::CmpPredicateCodes::ICmpUge => {
                    return (left.val as *const u8) >= (right.val as *const u8)
                }
                codes::opcode::CmpPredicateCodes::ICmpUlt => {
                    return (left.val as *const u8) < (right.val as *const u8)
                }
                codes::opcode::CmpPredicateCodes::ICmpUle => {
                    return (left.val as *const u8) <= (right.val as *const u8)
                }
                codes::opcode::CmpPredicateCodes::ICmpSgt => {
                    return (left.val as *const i8) > (right.val as *const i8)
                }
                codes::opcode::CmpPredicateCodes::ICmpSge => {
                    return (left.val as *const i8) >= (right.val as *const i8)
                }
                codes::opcode::CmpPredicateCodes::ICmpSlt => {
                    return (left.val as *const i8) < (right.val as *const i8)
                }
                codes::opcode::CmpPredicateCodes::ICmpSle => {
                    return (left.val as *const i8) <= (right.val as *const i8)
                }
                _ => panic!("Unexpected comparision predicate for icmp instruction!"),
            }
        }

        panic!("Unexpected type for imcp instruction: {}", left.typed());
    }
}
