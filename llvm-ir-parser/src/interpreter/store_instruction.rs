use std::fmt::Display;

use crate::bitcode::instruction::ProgramCounter;

use crate::bitcode::store;
use crate::error;
use crate::interpreter::interpreter;
use crate::interpreter::value;

impl interpreter::Interpreter {
    /// Interpret `store` instruction
    ///
    /// * `store`: Instruction
    pub fn interpret_store(&mut self, store: &store::Store) -> Result<(), error::JitError> {
        /* Get destination operand */
        let dst_operand = &store.dst_operand;

        /* Get value for destination operand */
        let mut dst_value = match dst_operand {
            crate::bitcode::operand::Operand::Constant(_) => {
                panic!("Destination operand of store instruction is constant!")
            }
            crate::bitcode::operand::Operand::Function(_) => {
                panic!("Destination operand of store instruction is function!")
            }
            crate::bitcode::operand::Operand::GlobalVariable(global_var) => {
                self.global_var_values.get(global_var).unwrap().clone()
            }
            crate::bitcode::operand::Operand::LocalVariable(local_var) => {
                let function = self.lookup_function(store.get_pc()).unwrap();
                let stack_frame = self.stack_frames.get(&function).unwrap();
                self.get_value(local_var.clone(), stack_frame).unwrap()
            }
        };

        /* Read val of dst_value */
        self.read_value(&mut dst_value);

        /* Value must be pointer value */
        let dst_value = match dst_value {
            super::value::Value::PointerValue(ptr_value) => ptr_value,
            _ => panic!("Destination value of store instruction is pointer value!"),
        };

        /* Get source operand */
        let src_operand = &store.src_operand;

        /* Perform store */
        match src_operand {
            crate::bitcode::operand::Operand::Constant(constant) => {
                let mut src_value = value::Value::from(constant.clone());
                match &mut src_value {
                    value::Value::FloatValue(value) => {
                        value.ptr = self.read_raw_value(self.read_raw_value(dst_value.ptr.cast()))
                    }
                    value::Value::DoubleValue(value) => {
                        value.ptr = self.read_raw_value(dst_value.ptr.cast())
                    }
                    value::Value::BoolValue(value) => {
                        value.ptr = self.read_raw_value(dst_value.ptr.cast())
                    }
                    value::Value::Int8Value(value) => {
                        value.ptr = self.read_raw_value(dst_value.ptr.cast())
                    }
                    value::Value::Int16Value(value) => {
                        value.ptr = self.read_raw_value(dst_value.ptr.cast())
                    }
                    value::Value::Int32Value(value) => {
                        value.ptr = self.read_raw_value(dst_value.ptr.cast())
                    }
                    value::Value::Int64Value(value) => {
                        value.ptr = self.read_raw_value(dst_value.ptr.cast())
                    }
                    value::Value::PointerValue(value) => {
                        value.ptr = self.read_raw_value(dst_value.ptr.cast())
                    }
                    value::Value::ArrayValue(value) => {
                        value.ptr = self.read_raw_value(dst_value.ptr.cast())
                    }
                    value::Value::StructValue(value) => {
                        value.ptr = self.read_raw_value(dst_value.ptr.cast())
                    }
                }

                self.write_value(&src_value);
            }
            crate::bitcode::operand::Operand::Function(_) => {
                panic!("Source operand of store instruction is function!")
            }
            crate::bitcode::operand::Operand::GlobalVariable(_) => {
                todo!("TODO: Implement storing of global variables!")
            }
            crate::bitcode::operand::Operand::LocalVariable(local_var) => {
                let function = self.lookup_function(store.get_pc()).unwrap();
                let stack_frame = self.stack_frames.get(&function).unwrap();
                let mut src_value = self.get_value(local_var.clone(), stack_frame).unwrap();

                /* Read source value */
                self.read_value(&mut src_value);

                match &mut src_value {
                    value::Value::FloatValue(value) => {
                        value.ptr = self.read_raw_value(dst_value.ptr.cast())
                    }
                    value::Value::DoubleValue(value) => {
                        value.ptr = self.read_raw_value(dst_value.ptr.cast())
                    }
                    value::Value::BoolValue(value) => {
                        value.ptr = self.read_raw_value(dst_value.ptr.cast())
                    }
                    value::Value::Int8Value(value) => {
                        value.ptr = self.read_raw_value(dst_value.ptr.cast())
                    }
                    value::Value::Int16Value(value) => {
                        value.ptr = self.read_raw_value(dst_value.ptr.cast())
                    }
                    value::Value::Int32Value(value) => {
                        value.ptr = self.read_raw_value(dst_value.ptr.cast())
                    }
                    value::Value::Int64Value(value) => {
                        value.ptr = self.read_raw_value(dst_value.ptr.cast())
                    }
                    value::Value::PointerValue(value) => {
                        value.ptr = self.read_raw_value(dst_value.ptr.cast())
                    }
                    value::Value::ArrayValue(value) => {
                        value.ptr = self.read_raw_value(dst_value.ptr.cast())
                    }
                    value::Value::StructValue(value) => {
                        value.ptr = self.read_raw_value(dst_value.ptr.cast())
                    }
                }

                self.write_value(&src_value);
            }
        };

        /* Increment program counter */
        self.pc += 1;

        Ok(())
    }
}
