use crate::bitcode::program_counter::ProgramCounter;

use crate::bitcode::instructions::store;
use crate::error;
use crate::interpreter::interpreter;
use crate::interpreter::values::value;

impl interpreter::Interpreter {
    /// Interpret `store` instruction
    ///
    /// * `store`: Instruction
    pub fn interpret_store(&mut self, store: &store::Store) -> Result<(), error::JitError> {
        match &store.dst_operand {
            crate::bitcode::operand::Operand::Constant(_) => {
                panic!("Destination operand of store instruction is constant!")
            }
            crate::bitcode::operand::Operand::Function(_) => {
                panic!("Destination operand of store instruction is function!")
            }
            crate::bitcode::operand::Operand::GlobalVariable(_) => {
                return self.interpret_store_global_var(store);
            }
            crate::bitcode::operand::Operand::LocalVariable(_) => {
                return self.interpret_store_local_var(store);
            }
        };
    }

    pub fn interpret_store_global_var(
        &mut self,
        store: &store::Store,
    ) -> Result<(), error::JitError> {
        /* Get destination operand */
        let dst_operand = &store.dst_operand;

        /* Get value for destination operand */
        let mut dst_value = match dst_operand {
            crate::bitcode::operand::Operand::GlobalVariable(global_var) => {
                self.global_var_values.get(global_var).unwrap().clone()
            }
            _ => panic!(),
        };

        /* Read val of dst_value */
        self.read_value(&mut dst_value);
        log::debug!("Value of '{}': {}", dst_operand, dst_value);

        /* Get source operand */
        let src_operand = &store.src_operand;

        /* Perform store */
        match src_operand {
            crate::bitcode::operand::Operand::Constant(constant) => {
                let src_value = value::Value::from(constant.clone());
                value::Value::assign_val(&mut dst_value, &src_value);

                /* Write constant to updated destination */
                self.write_value(&mut dst_value);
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
                log::debug!("Value of '{}': {}", src_operand, src_value);

                value::Value::assign_val(&mut dst_value, &src_value);

                /* Write-back read value to updated destination */
                self.write_value(&mut dst_value);
            }
        };

        /* Increment program counter */
        self.pc += 1;

        Ok(())
    }

    pub fn interpret_store_local_var(
        &mut self,
        store: &store::Store,
    ) -> Result<(), error::JitError> {
        /* Get destination operand */
        let dst_operand = &store.dst_operand;

        /* Get value for destination operand */
        let mut dst_value = match dst_operand {
            crate::bitcode::operand::Operand::LocalVariable(local_var) => {
                let function = self.lookup_function(store.get_pc()).unwrap();
                let stack_frame = self.stack_frames.get(&function).unwrap();
                self.get_value(local_var.clone(), stack_frame).unwrap()
            }
            _ => panic!(),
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
        match src_operand {
            crate::bitcode::operand::Operand::Constant(constant) => {
                let mut src_value = value::Value::from(constant.clone());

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
        };

        /* Increment program counter */
        self.pc += 1;

        Ok(())
    }
}
