use crate::bitcode::program_counter::ProgramCounter;

use crate::bitcode::instructions::store;
use crate::error;
use crate::interpreter::interpreter;
use crate::interpreter::values::{pointer_value, value};

impl interpreter::Interpreter {
    /// Interpret `store` instruction
    ///
    /// * `store`: Instruction
    pub fn interpret_store(&mut self, store: &store::Store) -> Result<(), error::JitError> {
        /* Get dst_operand */
        let dst_operand = &store.dst_operand;

        /* Get dst_value */
        let mut dst_value = match &*dst_operand.as_ref() {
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
            crate::bitcode::operand::Operand::__UNINITIALIZED => {
                panic!("Unable to get value from uninitialized destination operand!");
            }
        };

        /* Read val of dst_value */
        self.read_value(&mut dst_value);
        log::debug!("Value of '{}': {}", dst_operand, dst_value);

        /* Value must be pointer value */
        let dst_value = match dst_value {
            value::Value::PointerValue(ptr_value) => ptr_value,
            _ => panic!("Destination value of store instruction is pointer value!"),
        };

        /* Get source operand */
        let src_operand = &store.src_operand;

        /* Perform store */
        match &*src_operand.as_ref() {
            crate::bitcode::operand::Operand::Constant(constant) => {
                let mut src_value = self.get_value_from_constant(constant.clone());

                /* Update pointer to store to destination */
                match &mut src_value {
                    value::Value::FloatValue(value) => value.ptr = dst_value.val.cast(),
                    value::Value::DoubleValue(value) => value.ptr = dst_value.val.cast(),
                    value::Value::BoolValue(value) => value.ptr = dst_value.val.cast(),
                    value::Value::Int8Value(value) => value.ptr = dst_value.val.cast(),
                    value::Value::Int16Value(value) => value.ptr = dst_value.val.cast(),
                    value::Value::Int32Value(value) => value.ptr = dst_value.val.cast(),
                    value::Value::Int64Value(value) => value.ptr = dst_value.val.cast(),
                    value::Value::PointerValue(value) => value.ptr = dst_value.val.cast(),
                    value::Value::ArrayValue(value) => value.ptr = dst_value.val.cast(),
                    value::Value::StructValue(value) => value.ptr = dst_value.val.cast(),
                }

                /* Write constant to updated destination */
                self.write_value(&mut src_value);
            }
            crate::bitcode::operand::Operand::Function(function) => {
                /* Get logical PC for function */
                let pc = function.as_ref().instructions.first().unwrap().get_pc();

                /* Update pointer to store to destination */
                let mut src_value = pointer_value::PointerValue::new(
                    dst_value.val.cast(),
                    function.as_ref().ty.clone(),
                );
                src_value.val = (pc as *mut u8).cast();

                /* Write constant to updated destination */
                self.write_value(&mut value::Value::PointerValue(src_value));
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
                log::debug!("Value of '{}': {}", src_operand, src_value);

                /* Update pointer to store to destination */
                match &mut src_value {
                    value::Value::FloatValue(value) => value.ptr = dst_value.val.cast(),
                    value::Value::DoubleValue(value) => value.ptr = dst_value.val.cast(),
                    value::Value::BoolValue(value) => value.ptr = dst_value.val.cast(),
                    value::Value::Int8Value(value) => value.ptr = dst_value.val.cast(),
                    value::Value::Int16Value(value) => value.ptr = dst_value.val.cast(),
                    value::Value::Int32Value(value) => value.ptr = dst_value.val.cast(),
                    value::Value::Int64Value(value) => value.ptr = dst_value.val.cast(),
                    value::Value::PointerValue(value) => value.ptr = dst_value.val.cast(),
                    value::Value::ArrayValue(value) => value.ptr = dst_value.val.cast(),
                    value::Value::StructValue(value) => value.ptr = dst_value.val.cast(),
                }

                /* Write-back read value to updated destination */
                self.write_value(&mut src_value);
            }
            crate::bitcode::operand::Operand::__UNINITIALIZED => {
                panic!("Unable to get value from uninitialized destination operand!");
            }
        };

        /* Increment program counter */
        self.pc += 1;

        Ok(())
    }
}
