use core::mem::size_of;

use crate::bitcode::program_counter::ProgramCounter;
use crate::interpreter::values::value::AsPtr;

use crate::bitcode::instructions::call;
use crate::interpreter::interpreter;
use crate::interpreter::values::value;
use crate::{error, stringify_address};

impl interpreter::Interpreter {
    /// Interpret `call` instruction
    ///
    /// * `call`: Instruction
    pub fn interpret_call(&mut self, call: &call::Call) -> Result<(), error::JitError> {
        /* Get information about caller */
        let caller_function = self.lookup_function(call.get_pc()).unwrap();
        let caller_stack_frame = self.stack_frames.get(&caller_function).unwrap();

        let callee_function = match &call.func {
            crate::bitcode::operand::Operand::Function(function) => function.clone(),
            crate::bitcode::operand::Operand::GlobalVariable(_) => todo!(),
            crate::bitcode::operand::Operand::LocalVariable(local_var) => {
                match &*local_var.as_ref().ty.as_ref() {
                    crate::bitcode::blocks::r#type::Type::Pointer { ty, addr_space: _ } => {
                        match &*ty.as_ref() {
                            crate::bitcode::blocks::r#type::Type::Function { variadic: _, ret_ty: _, param_tys: _ } => {
                                let mut value = self.get_value(local_var.clone(), &caller_stack_frame).unwrap();
                                self.read_value(&mut value);
                                let pc = match value {
                                    value::Value::PointerValue(value) => value.val as usize,
                                    _ => panic!("Operand of call instruction must be a function or function pointer!"),
                                };

                                self.lookup_function(pc).unwrap().clone()
                            }
                            _ => panic!("Operand of call instruction must be a function or function pointer!"),
                        }
                    }
                    _ => panic!("Operand of call instruction must be a function or function pointer!"),
                }
            }
            _ => panic!("Operand of call instruction must be a function or function pointer!"),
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

        /* Efficient implementaiton of llvm.memcpy */
        if callee_function
            .as_ref()
            .identifier
            .starts_with("llvm.memcpy")
        {
            /* Get source value */
            let dst_operand = match call.parameters.get(0) {
                Some(dst_operand) => dst_operand,
                None => {
                    let error = error::JitError::UnknownParameter;
                    log::error!(
                        "Unable to fetch destination operand of llvm.memcpy: {}",
                        error
                    );
                    return Err(error);
                }
            };

            let dst_value = self.get_value_from_operand(dst_operand);

            let dst_value = match dst_value {
                value::Value::PointerValue(dst_value) => dst_value,
                _ => panic!("Destination operand of llvm.memcpy must be a pointer!"),
            };

            /* Get source value */
            let src_operand = match call.parameters.get(1) {
                Some(src_operand) => src_operand,
                None => {
                    let error = error::JitError::UnknownParameter;
                    log::error!("Unable to fetch source operand of llvm.memcpy: {}", error);
                    return Err(error);
                }
            };

            let src_value = self.get_value_from_operand(src_operand);

            let src_value = match src_value {
                value::Value::PointerValue(src_value) => src_value,
                _ => panic!("Source operand of llvm.memcpy must be a pointer!"),
            };

            /* Get size */
            let size_operand = match call.parameters.get(2) {
                Some(size_operand) => size_operand,
                None => {
                    let error = error::JitError::UnknownParameter;
                    log::error!("Unable to fetch size operand of llvm.memcpy: {}", error);
                    return Err(error);
                }
            };

            let size_value = self.get_value_from_operand(size_operand);

            let size_value = match size_value {
                value::Value::Int8Value(size_value) => size_value.val as isize,
                value::Value::Int16Value(size_value) => size_value.val as isize,
                value::Value::Int32Value(size_value) => size_value.val as isize,
                value::Value::Int64Value(size_value) => size_value.val as isize,
                _ => panic!("Invalid type for operand of llvm.memcpy: {}", size_value),
            };

            self.memcpy(dst_value.val, src_value.val, size_value as usize);

            self.pc += 1;
            return Ok(());
        }

        /* Get associated stack frames */
        let callee_stack_frame = self.stack_frames.get(&callee_function).unwrap();

        /* Keep track of old stack pointer for referencing local variables. */
        let saved_sp = self.sp;

        /* Push pointer to return value (if necessary) */
        if let Some(dst_operand) = &call.dst_operand {
            /* Get value for destination operand */
            let dst_value = match dst_operand {
                crate::bitcode::operand::Operand::Constant(_) => {
                    panic!("Destination operand of call instruction must not be constant!")
                }
                crate::bitcode::operand::Operand::Function(_) => {
                    panic!("Destination operand of call instruction must not be a function!")
                }
                crate::bitcode::operand::Operand::GlobalVariable(_) => todo!("TODO: Implement me"),
                crate::bitcode::operand::Operand::LocalVariable(local_var) => self
                    .get_value_explicit_sp(local_var.clone(), &caller_stack_frame, saved_sp)
                    .unwrap(),
            };

            /* Write pointer to memory */
            self.sp = unsafe { self.sp.sub(size_of::<*mut u8>()) };
            let reminder = (self.sp as usize) % interpreter::STACK_ALIGNMENT;
            self.sp = unsafe { self.sp.sub(reminder) };
            self.write_raw_value(dst_value.as_ptr(), self.sp.cast());

            log::debug!(
                "Value of {}: {} (Accessible via pointer: {})",
                dst_operand,
                dst_value,
                stringify_address!(self.sp)
            );
        }

        /* Push copy of parameters */
        for param in call.parameters.iter().rev() {
            /* Get value for parameter */
            let mut value = match param {
                crate::bitcode::operand::Operand::Constant(_) => self.get_value_from_operand(param),
                crate::bitcode::operand::Operand::Function(_) => todo!("TODO: Implement me"),
                crate::bitcode::operand::Operand::GlobalVariable(_) => {
                    self.get_value_from_operand(param)
                }
                crate::bitcode::operand::Operand::LocalVariable(local_var) => {
                    let mut value = self
                        .get_value_explicit_sp(local_var.clone(), &caller_stack_frame, saved_sp)
                        .unwrap();
                    self.read_value(&mut value);
                    value
                }
            };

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

            log::debug!("Copied value of {}: {}", param, value);
        }

        /* Push return address */
        self.sp = unsafe { self.sp.sub(size_of::<*mut u8>()) };
        let reminder = (self.sp as usize) % interpreter::STACK_ALIGNMENT;
        self.sp = unsafe { self.sp.sub(reminder) };
        self.write_raw_value((self.pc + 1) as *mut u8, self.sp.cast());
        log::debug!(
            "Return address: {} (Accessible via pointer: {})",
            self.pc + 1,
            stringify_address!(self.sp)
        );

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
        log::debug!("Old Frame Pointer: {}", stringify_address!(self.fp));
        self.fp = self.sp;
        log::debug!(
            "New Frame Pointer: {} (Accessible via pointer: {})",
            stringify_address!(self.fp),
            stringify_address!(self.sp)
        );

        /* Align stack pointer */
        let alignment = callee_stack_frame.alignment();
        let reminder = (self.sp as usize) % alignment;
        self.sp = unsafe { self.sp.sub(reminder) };

        /* Allocate stack frame */
        self.sp = unsafe { self.sp.sub(callee_stack_frame.size()) };
        log::debug!("Old Stack Pointer: {}", stringify_address!(saved_sp));
        log::debug!("New Stack Pointer: {}", stringify_address!(self.sp));
        log::debug!("Stack Frame Size: {}", callee_stack_frame.size());

        /* Dump location of local variablies */
        if log::log_enabled!(log::Level::Debug) {
            for param in callee_function.as_ref().parameters.iter() {
                let value = self.get_value(param.clone(), callee_stack_frame).unwrap();
                log::debug!(
                    "Callee value of {}: {} (Type: {})",
                    param,
                    value,
                    param.as_ref().ty
                );
            }

            for local_var in callee_function.as_ref().local_variables.iter() {
                let value = self
                    .get_value(local_var.clone(), callee_stack_frame)
                    .unwrap();
                log::debug!(
                    "Callee value of {}: {} (Type: {})",
                    local_var,
                    value,
                    local_var.as_ref().ty
                );
            }
        }

        Ok(())
    }
}
