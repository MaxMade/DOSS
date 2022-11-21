use core::mem::size_of;

use crate::bitcode::program_counter::ProgramCounter;
use crate::interpreter::values::value::AsPtr;

use crate::bitcode::instructions::call;
use crate::error;
use crate::interpreter::interpreter;
use crate::interpreter::values::value;

impl interpreter::Interpreter {
    /// Interpret `call` instruction
    ///
    /// * `call`: Instruction
    pub fn interpret_call(&mut self, call: &call::Call) -> Result<(), error::JitError> {
        let caller_function = self.lookup_function(call.get_pc()).unwrap();
        let stack_frame = self.stack_frames.get(&caller_function).unwrap();
        let callee_function = match &call.func {
            crate::bitcode::operand::Operand::Function(function) => function,
            _ => panic!("Operand of call instruction must be a function!"),
        };
        assert!(
            !callee_function.as_ref().variadic,
            "Currently variadic functions are not supported!"
        );

        /* Skip internal debugging functions */
        if callee_function.as_ref().identifier.starts_with("llvm.dbg") {
            self.pc += 1;
            return Ok(());
        }

        /* Keep track of old stack pointer for referencing local variables. */
        let saved_sp = self.sp;

        /* Push pointer to return value (if necessary) */
        if let Some(dst_operand) = &call.dst_operand {
            /* Get value for destination operand */
            let value = match dst_operand {
                crate::bitcode::operand::Operand::Constant(_) => {
                    panic!("Destination operand of call instruction must not be constant!")
                }
                crate::bitcode::operand::Operand::Function(_) => {
                    panic!("Destination operand of call instruction must not be a function!")
                }
                crate::bitcode::operand::Operand::GlobalVariable(_) => todo!("TODO: Implement me"),
                crate::bitcode::operand::Operand::LocalVariable(local_var) => self
                    .get_value_explicit_sp(local_var.clone(), &stack_frame, saved_sp)
                    .unwrap(),
            };

            /* Write pointer to memory */
            self.sp = unsafe { self.sp.sub(size_of::<*mut u8>()) };
            let reminder = (self.sp as usize) % interpreter::STACK_ALIGNMENT;
            self.sp = unsafe { self.sp.sub(reminder) };
            self.write_raw_value(value.as_ptr(), self.sp.cast());
        }

        /* Push pointer to parameters */
        for param in call.parameters.iter().rev() {
            /* Get value for parameter */
            let mut value = match param {
                crate::bitcode::operand::Operand::Constant(_) => todo!("TODO: Implement me"),
                crate::bitcode::operand::Operand::Function(_) => todo!("TODO: Implement me"),
                crate::bitcode::operand::Operand::GlobalVariable(_) => todo!("TODO: Implement me"),
                crate::bitcode::operand::Operand::LocalVariable(local_var) => self
                    .get_value_explicit_sp(local_var.clone(), &stack_frame, saved_sp)
                    .unwrap(),
            };

            /* Read value of parameter */
            self.read_value(&mut value);

            /* Create copy of parameter on stack */
            self.sp = unsafe { self.sp.sub(param.size()) };
            let reminder = (self.sp as usize) % interpreter::STACK_ALIGNMENT;
            self.sp = unsafe { self.sp.sub(reminder) };

            /* Write value to allocated memory */
            match &mut value {
                value::Value::FloatValue(value) => value.ptr = self.sp.cast(),
                value::Value::DoubleValue(value) => value.ptr = self.sp.cast(),
                value::Value::BoolValue(value) => value.ptr = self.sp.cast(),
                value::Value::Int8Value(value) => value.ptr = self.sp.cast(),
                value::Value::Int16Value(value) => value.ptr = self.sp.cast(),
                value::Value::Int32Value(value) => value.ptr = self.sp.cast(),
                value::Value::Int64Value(value) => value.ptr = self.sp.cast(),
                value::Value::PointerValue(value) => value.ptr = self.sp.cast(),
                value::Value::ArrayValue(value) => value.ptr = self.sp.cast(),
                value::Value::StructValue(value) => value.ptr = self.sp.cast(),
            }
            self.write_value(&value);
        }

        /* Push return address */
        self.sp = unsafe { self.sp.sub(size_of::<*mut u8>()) };
        let reminder = (self.sp as usize) % interpreter::STACK_ALIGNMENT;
        self.sp = unsafe { self.sp.sub(reminder) };
        self.write_raw_value((self.pc + 1) as *mut u8, self.sp.cast());

        /* Update program counter */
        self.pc = callee_function
            .as_ref()
            .instructions
            .first()
            .unwrap()
            .get_pc();

        /* Push frame pointer */
        self.sp = unsafe { self.sp.sub(size_of::<*mut u8>()) };
        let reminder = (self.sp as usize) % interpreter::STACK_ALIGNMENT;
        self.sp = unsafe { self.sp.sub(reminder) };
        self.write_raw_value(self.fp, self.sp.cast());

        /* Update frame pointer */
        self.fp = self.sp;

        /* Align stack pointer */
        let alignment = stack_frame.alignment();
        let reminder = (self.sp as usize) % alignment;
        self.sp = unsafe { self.sp.sub(reminder) };

        /* Allocate stack frame */
        self.sp = unsafe { self.sp.sub(stack_frame.size()) };

        Ok(())
    }
}
