use std::mem::size_of;

use crate::bitcode::program_counter::ProgramCounter;
use crate::interpreter::value::AsPtr;

use crate::bitcode::call;
use crate::error;
use crate::interpreter::interpreter;
use crate::interpreter::value;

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

        /* Skip internal functions */
        if callee_function.as_ref().identifier.starts_with("llvm.") {
            self.pc += 1;
            return Ok(());
        }

        /* XXX:
         * The Interpreter::get_value(...) function depends on the precise location of the stack
         * pointer. However, pushing values (such as the return value) will inevitable lead to an
         * invalid state. Therefore, the following will use a second pseudo-stack pointer (similiar
         * to red-zones).
         */
        let mut red_zone = self.sp;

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
                crate::bitcode::operand::Operand::LocalVariable(local_var) => {
                    self.get_value(local_var.clone(), &stack_frame).unwrap()
                }
            };

            /* Write pointer to memory */
            red_zone = unsafe { red_zone.sub(size_of::<*mut u8>()) };
            let reminder = (red_zone as usize) % interpreter::STACK_ALIGNMENT;
            red_zone = unsafe { red_zone.sub(reminder) };
            self.write_raw_value(value.as_ptr(), red_zone.cast());
        }

        /* Push pointer to parameters */
        for param in call.parameters.iter().rev() {
            /* Get value for parameter */
            let mut value = match param {
                crate::bitcode::operand::Operand::Constant(_) => todo!("TODO: Implement me"),
                crate::bitcode::operand::Operand::Function(_) => todo!("TODO: Implement me"),
                crate::bitcode::operand::Operand::GlobalVariable(_) => todo!("TODO: Implement me"),
                crate::bitcode::operand::Operand::LocalVariable(local_var) => {
                    self.get_value(local_var.clone(), &stack_frame).unwrap()
                }
            };

            /* Read value of parameter */
            self.read_value(&mut value);

            /* Create copy of parameter on stack */
            red_zone = unsafe { red_zone.sub(param.size()) };
            let reminder = (red_zone as usize) % interpreter::STACK_ALIGNMENT;
            red_zone = unsafe { red_zone.sub(reminder) };

            /* Write value to allocated memory */
            match &mut value {
                value::Value::FloatValue(value) => value.ptr = red_zone.cast(),
                value::Value::DoubleValue(value) => value.ptr = red_zone.cast(),
                value::Value::BoolValue(value) => value.ptr = red_zone.cast(),
                value::Value::Int8Value(value) => value.ptr = red_zone.cast(),
                value::Value::Int16Value(value) => value.ptr = red_zone.cast(),
                value::Value::Int32Value(value) => value.ptr = red_zone.cast(),
                value::Value::Int64Value(value) => value.ptr = red_zone.cast(),
                value::Value::PointerValue(value) => value.ptr = red_zone.cast(),
                value::Value::ArrayValue(value) => value.ptr = red_zone.cast(),
                value::Value::StructValue(value) => value.ptr = red_zone.cast(),
            }
            self.write_value(&value);
        }

        /* Merge stack pointer and red zone */
        self.sp = red_zone;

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
