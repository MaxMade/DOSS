use crate::bitcode::program_counter::ProgramCounter;
use crate::interpreter::values::value::AsPtr;

use crate::bitcode::instructions::load;
use crate::error;
use crate::interpreter::interpreter;
use crate::interpreter::values::value;

impl interpreter::Interpreter {
    /// Interpret `load` instruction
    ///
    /// * `load`: Instruction
    pub fn interpret_load(&mut self, load: &load::Load) -> Result<(), error::JitError> {
        match load.src_operand {
            crate::bitcode::operand::Operand::Constant(_) => {
                panic!("Source operand of store instruction is constant!")
            }
            crate::bitcode::operand::Operand::Function(_) => {
                panic!("Source operand of store instruction is function!")
            }
            crate::bitcode::operand::Operand::GlobalVariable(_) => {
                return self.interpret_load_global_var(load);
            }
            crate::bitcode::operand::Operand::LocalVariable(_) => {
                return self.interpret_load_local_var(load);
            }
        }
    }

    pub fn interpret_load_global_var(&mut self, load: &load::Load) -> Result<(), error::JitError> {
        /* Get source operand */
        let src_operand = &load.src_operand;

        /* Get value for source operand */
        let mut src_value = match src_operand {
            crate::bitcode::operand::Operand::GlobalVariable(global_var) => {
                self.global_var_values.get(global_var).unwrap().clone()
            }
            _ => panic!("Expected global variable as source value for load instruction"),
        };
        log::debug!("Value of '{}': {}", src_operand, src_value);

        /* Read val of src_value */
        self.read_value(&mut src_value);

        /* Get destination operand */
        let dst_operand = &load.dst_operand;

        /* Perform laod */
        match dst_operand {
            crate::bitcode::operand::Operand::Constant(_) => {
                panic!("Destination operand of load instruction must not be a constant!")
            }
            crate::bitcode::operand::Operand::Function(_) => {
                panic!("Destination operand of load instruction must not be a function!")
            }
            crate::bitcode::operand::Operand::GlobalVariable(_) => todo!(),
            crate::bitcode::operand::Operand::LocalVariable(local_var) => {
                let function = self.lookup_function(load.get_pc()).unwrap();
                let stack_frame = self.stack_frames.get(&function).unwrap();
                let mut dst_value = self.get_value(local_var.clone(), stack_frame).unwrap();
                value::Value::assign_val(&mut dst_value, &src_value);
                self.write_value(&dst_value);
            }
        };

        /* Increment program counter */
        self.pc += 1;

        Ok(())
    }

    pub fn interpret_load_local_var(&mut self, load: &load::Load) -> Result<(), error::JitError> {
        /* Get source operand */
        let src_operand = &load.src_operand;

        /* Get value for source operand */
        let mut src_value = match src_operand {
            crate::bitcode::operand::Operand::LocalVariable(local_var) => {
                let function = self.lookup_function(load.get_pc()).unwrap();
                let stack_frame = self.stack_frames.get(&function).unwrap();
                self.get_value(local_var.clone(), stack_frame).unwrap()
            }
            _ => panic!("Expected local variable as source value for load instruction"),
        };
        log::debug!("Value of '{}': {}", src_operand, src_value);

        /* Read val of src_value */
        self.read_value(&mut src_value);

        /* Value must be pointer value */
        let src_value = match src_value {
            value::Value::PointerValue(ptr_value) => ptr_value,
            _ => panic!("Source value of store instruction is pointer value!"),
        };

        /* Get destination operand */
        let dst_operand = &load.dst_operand;

        /* Perform laod */
        match dst_operand {
            crate::bitcode::operand::Operand::Constant(_) => {
                panic!("Destination operand of load instruction must not be a constant!")
            }
            crate::bitcode::operand::Operand::Function(_) => {
                panic!("Destination operand of load instruction must not be a function!")
            }
            crate::bitcode::operand::Operand::GlobalVariable(_) => todo!(),
            crate::bitcode::operand::Operand::LocalVariable(local_var) => {
                let function = self.lookup_function(load.get_pc()).unwrap();
                let stack_frame = self.stack_frames.get(&function).unwrap();
                let mut dst_value = self.get_value(local_var.clone(), stack_frame).unwrap();
                let saved_ptr = dst_value.as_ptr() as *mut u8;
                log::debug!("Value of '{}': {}", dst_operand, dst_value);

                /* Update pointer to load from source */
                match &mut dst_value {
                    value::Value::FloatValue(value) => value.ptr = src_value.val.cast(),
                    value::Value::DoubleValue(value) => value.ptr = src_value.val.cast(),
                    value::Value::BoolValue(value) => value.ptr = src_value.val.cast(),
                    value::Value::Int8Value(value) => value.ptr = src_value.val.cast(),
                    value::Value::Int16Value(value) => value.ptr = src_value.val.cast(),
                    value::Value::Int32Value(value) => value.ptr = src_value.val.cast(),
                    value::Value::Int64Value(value) => value.ptr = src_value.val.cast(),
                    value::Value::PointerValue(value) => value.ptr = src_value.val.cast(),
                    value::Value::ArrayValue(value) => value.ptr = src_value.val.cast(),
                    value::Value::StructValue(value) => value.ptr = src_value.val.cast(),
                }

                /* Read value from updated source */
                self.read_value(&mut dst_value);

                /* Restore old destination pointer */
                match &mut dst_value {
                    value::Value::FloatValue(value) => value.ptr = saved_ptr.cast(),
                    value::Value::DoubleValue(value) => value.ptr = saved_ptr.cast(),
                    value::Value::BoolValue(value) => value.ptr = saved_ptr.cast(),
                    value::Value::Int8Value(value) => value.ptr = saved_ptr.cast(),
                    value::Value::Int16Value(value) => value.ptr = saved_ptr.cast(),
                    value::Value::Int32Value(value) => value.ptr = saved_ptr.cast(),
                    value::Value::Int64Value(value) => value.ptr = saved_ptr.cast(),
                    value::Value::PointerValue(value) => value.ptr = saved_ptr.cast(),
                    value::Value::ArrayValue(value) => value.ptr = saved_ptr.cast(),
                    value::Value::StructValue(value) => value.ptr = saved_ptr.cast(),
                }

                /* Write-back read value to old destination pointer */
                self.write_value(&dst_value);
            }
        };

        /* Increment program counter */
        self.pc += 1;

        Ok(())
    }
}
