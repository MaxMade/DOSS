use core::mem::size_of;
use core::ptr;

use crate::bitcode::blocks::r#type::Typed;
use crate::bitcode::blocks::{constant, r#type as ty};
use crate::bitcode::operand;
use crate::bitcode::program_counter::ProgramCounter;
use crate::interpreter::values::value::AsPtr;

use crate::bitcode::instructions::call;
use crate::interpreter::interpreter;
use crate::interpreter::values::{pointer_value, struct_value, value};
use crate::{error, stringify_address};

impl interpreter::Interpreter {
    /// Interpret `call` instruction
    ///
    /// * `call`: Instruction
    pub fn interpret_call(&mut self, call: &call::Call) -> Result<(), error::JitError> {
        /* Get information about caller */
        let caller_function = self.lookup_function(call.get_pc()).unwrap();
        let caller_stack_frame = self.stack_frames.get(&caller_function).unwrap();

        let callee_function = match &*call.func.as_ref() {
            crate::bitcode::operand::Operand::Function(function) => function.clone(),
            crate::bitcode::operand::Operand::GlobalVariable(_) => todo!(),
            crate::bitcode::operand::Operand::LocalVariable(local_var) => {
                match &*local_var.as_ref().ty.as_ref() {
                    crate::bitcode::blocks::r#type::Type::Pointer { .. }
                    | crate::bitcode::blocks::r#type::Type::OpaquePointer { .. } => {
                        match &*call.ty.as_ref() {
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
                    _ => panic!(
                        "Operand of call instruction must be a function or function pointer!"
                    ),
                }
            }
            _ => panic!("Operand of call instruction must be a function or function pointer!"),
        };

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
        } else if callee_function
            .as_ref()
            .identifier
            .starts_with("llvm.va_start")
        {
            /* Get source value */
            let src_operand = match call.parameters.get(0) {
                Some(src_operand) => src_operand,
                None => {
                    let error = error::JitError::UnknownParameter;
                    log::error!("Unable to fetch source operand of llvm.va_start: {}", error);
                    return Err(error);
                }
            };

            let src_value = self.get_value_from_operand(src_operand);
            let src_value = match src_value {
                value::Value::PointerValue(src_value) => src_value,
                _ => panic!("Source operand of llvm.memcpy must be a pointer!"),
            };

            /* Search for definition of `struct __va_list_tag` */
            let list_tag_ty = self.bitcode.types.iter().find(|e| {
                if let ty::Type::Struct {
                    name,
                    packed: _,
                    tys: _,
                } = &*e.as_ref()
                {
                    if let Some(name) = name {
                        if name == "struct.__va_list_tag" {
                            return true;
                        }
                    }
                }
                return false;
            });

            let list_tag_ty = match list_tag_ty {
                Some(list_tag_ty) => list_tag_ty,
                None => {
                    let error = error::JitError::UnknownType;
                    log::error!(
                        "Unable to find __va_list_tag definition for call void @llvm.va_start: {}",
                        error
                    );
                    return Err(error);
                }
            };

            /* Get base pointer to variable arguments */
            let base = match caller_function.as_ref().parameters.last() {
                Some(non_variadic_parameter) => {
                    /* Get pointer to last non-variadic parameter */
                    let non_variadic_parameter_value = self
                        .get_value(non_variadic_parameter.clone(), &caller_stack_frame)
                        .unwrap();
                    let mut ptr = non_variadic_parameter_value.as_ptr();

                    /* Skip parameter */
                    ptr = unsafe { ptr.add(non_variadic_parameter.as_ref().size()) };

                    /* Align pointer */
                    let reminder = (ptr as usize) % interpreter::STACK_ALIGNMENT;
                    if reminder != 0 {
                        ptr = unsafe { ptr.add(interpreter::STACK_ALIGNMENT - reminder) };
                    }

                    ptr
                }
                None => {
                    /* Get current frame pointer */
                    let mut ptr = self.fp;

                    /* Skip frame poitner and pointer to return value */
                    for _i in 0..2 {
                        /* Skip pointer */
                        ptr = unsafe { ptr.add(size_of::<*mut u8>()) };

                        /* Align pointer */
                        let reminder = (ptr as usize) % interpreter::STACK_ALIGNMENT;
                        if reminder != 0 {
                            ptr = unsafe { ptr.add(interpreter::STACK_ALIGNMENT - reminder) };
                        }
                    }

                    ptr
                }
            };

            /* Get types of members
             * TODO: Sanity check!
             */
            let (gp_offset_ty, fp_offset_ty, overflow_arg_area_ty, reg_save_area_ty) =
                match &*list_tag_ty.as_ref() {
                    ty::Type::Struct {
                        name: _,
                        packed: _,
                        tys,
                    } => (
                        tys.get(0).unwrap().clone(),
                        tys.get(1).unwrap().clone(),
                        tys.get(2).unwrap().clone(),
                        tys.get(3).unwrap().clone(),
                    ),
                    _ => panic!("Type of __va_list_tag must be a structure!"),
                };

            /* Prepare gp_offset (integer value) */
            let gp_offset_constant = constant::Constant::Null { ty: gp_offset_ty };
            let gp_offset_constant = constant::ConstantRef::new(gp_offset_constant);

            /* Prepare fp_offset (integer value) */
            let fp_offset_constant = constant::Constant::Null { ty: fp_offset_ty };
            let fp_offset_constant = constant::ConstantRef::new(fp_offset_constant);

            /* Prepare overflow_arg_area (pointer value) */
            let overflow_arg_area_constant = constant::Constant::Integer {
                ty: overflow_arg_area_ty,
                value: unsafe { base.add(48) } as isize,
            };
            let overflow_arg_area_constant = constant::ConstantRef::new(overflow_arg_area_constant);

            /* Prepare reg_save_area (pointer value) */
            let reg_save_area_constant = constant::Constant::Integer {
                ty: reg_save_area_ty,
                value: base as isize,
            };
            let reg_save_area_constant = constant::ConstantRef::new(reg_save_area_constant);

            /* Prepare struct __va_list_tag */
            let list_tag_constant = constant::Constant::Aggregate {
                ty: list_tag_ty.clone(),
                values: vec![
                    operand::OperandRef::new(operand::Operand::Constant(gp_offset_constant)),
                    operand::OperandRef::new(operand::Operand::Constant(fp_offset_constant)),
                    operand::OperandRef::new(operand::Operand::Constant(
                        overflow_arg_area_constant,
                    )),
                    operand::OperandRef::new(operand::Operand::Constant(reg_save_area_constant)),
                ],
            };
            let list_tag_constant = constant::ConstantRef::new(list_tag_constant);

            /* Perform actual write */
            let mut list_tag_value = value::Value::StructValue(struct_value::StructValue::new(
                src_value.val,
                list_tag_ty.clone(),
            ));
            let tmp_list_tag_value = self.get_value_from_constant(list_tag_constant);
            value::Value::assign_val(&mut list_tag_value, &tmp_list_tag_value);
            log::debug!("Value of {}: {}", src_operand, list_tag_value);
            self.write_value(&list_tag_value);

            self.pc += 1;
            return Ok(());
        } else if callee_function
            .as_ref()
            .identifier
            .starts_with("llvm.va_end")
        {
            /* Nothing to do here! */
            self.pc += 1;
            return Ok(());
        }

        /* XXX: Check if function call to shared libary */
        if callee_function.as_ref().identifier.eq("write") {
            /* Get fd */
            let fd = match call.parameters.get(0) {
                Some(fd) => fd,
                None => {
                    let error = error::JitError::UnknownParameter;
                    log::error!(
                        "Unable to fetch file descriptor operand of write: {}",
                        error
                    );
                    return Err(error);
                }
            };

            let fd = self.get_value_from_operand(fd);

            let fd = match fd {
                value::Value::Int8Value(fd) => fd.val as i32,
                value::Value::Int16Value(fd) => fd.val as i32,
                value::Value::Int32Value(fd) => fd.val as i32,
                value::Value::Int64Value(fd) => fd.val as i32,
                _ => panic!("file descriptor operand of write must be a integer value"),
            };

            /* Get buf value */
            let buf = match call.parameters.get(1) {
                Some(buf) => buf,
                None => {
                    let error = error::JitError::UnknownParameter;
                    log::error!("Unable to fetch buffer operand of llvm.memcpy: {}", error);
                    return Err(error);
                }
            };

            let buf = self.get_value_from_operand(buf);

            let buf = match buf {
                value::Value::PointerValue(buf) => buf.val,
                _ => panic!("Buffer operand of write must be a pointer!"),
            };

            /* Get len */
            let len = match call.parameters.get(2) {
                Some(len) => len,
                None => {
                    let error = error::JitError::UnknownParameter;
                    log::error!("Unable to fetch length operand of write: {}", error);
                    return Err(error);
                }
            };

            let len = self.get_value_from_operand(len);

            let len = match len {
                value::Value::Int8Value(len) => len.val as usize,
                value::Value::Int16Value(len) => len.val as usize,
                value::Value::Int32Value(len) => len.val as usize,
                value::Value::Int64Value(len) => len.val as usize,
                _ => panic!("length operand of write must be a integer value"),
            };

            if let Some(write_callback) = self.write_callback {
                /* Perform write */
                let result = write_callback(fd, buf, len);

                /* Get destination operand */
                let destination_operand = match &call.dst_operand {
                    Some(dst_operand) => dst_operand,
                    None => {
                        let error = error::JitError::NonCompatibleType;
                        log::error!(
                            "Unable to write result of `write` back to destination operand: {}",
                            error
                        );
                        return Err(error);
                    }
                };

                /* Get destination value for destination operand */
                let mut destination_value = self.get_value_from_operand(&destination_operand);

                /* Update destination value */
                match &mut destination_value {
                    value::Value::Int8Value(value) => value.val = result as i8,
                    value::Value::Int16Value(value) => value.val = result as i16,
                    value::Value::Int32Value(value) => value.val = result as i32,
                    value::Value::Int64Value(value) => value.val = result as i64,
                    _ => panic!(
                        "Expected type of destination operand for `write` to be an integer value"
                    ),
                };

                /* Write back value */
                self.write_value(&destination_value);

                /* Update PC */
                self.pc += 1;

                return Ok(());
            }
        }

        /* Get associated stack frames */
        let callee_stack_frame = self.stack_frames.get(&callee_function).unwrap();

        /* Keep track of old stack pointer for referencing local variables. */
        let saved_sp = self.sp;

        /* Push copy of parameters */
        for param in call.parameters.iter().rev() {
            let mut value = match &*param.as_ref() {
                crate::bitcode::operand::Operand::Constant(_) => self.get_value_from_operand(param),
                crate::bitcode::operand::Operand::Function(function) => {
                    /* Interpret function as PC */
                    let pc = function.as_ref().instructions.first().unwrap().get_pc();
                    value::Value::PointerValue(pointer_value::PointerValue {
                        ptr: core::ptr::null_mut(),
                        ty: function.as_ref().typed(),
                        val: pc as *mut u8,
                    })
                }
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
                crate::bitcode::operand::Operand::__UNINITIALIZED => {
                    panic!("Unable to get value from uninitialized parameter operand!");
                }
            };

            /* Create copy of parameter on stack */
            self.sp = unsafe { self.sp.sub(param.as_ref().size()) };
            let reminder = (self.sp as usize) % interpreter::STACK_ALIGNMENT;
            self.sp = unsafe { self.sp.sub(reminder) };

            /* Zero memory */
            unsafe { ptr::write_bytes(self.sp, 0, param.as_ref().size() + reminder) };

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

        /* Push pointer to return value (if necessary) */
        if let Some(dst_operand) = &call.dst_operand {
            /* Get value for destination operand */
            let dst_value = match &*dst_operand.as_ref() {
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
                crate::bitcode::operand::Operand::__UNINITIALIZED => {
                    panic!("Unable to get value from uninitialized destination operand!");
                }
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
