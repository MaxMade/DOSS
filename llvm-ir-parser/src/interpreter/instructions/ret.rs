use crate::bitcode::program_counter::ProgramCounter;

use crate::bitcode::blocks::r#type::Typed;
use crate::bitcode::instructions::ret;
use crate::interpreter::interpreter;
use crate::interpreter::values::value;
use crate::{error, stringify_address};

impl interpreter::Interpreter {
    /// Interpret `ret` instruction
    ///
    /// * `ret`: Instruction
    pub fn interpret_ret(&mut self, ret: &ret::Ret) -> Result<(), error::JitError> {
        let function = self.lookup_function(ret.get_pc()).unwrap();
        let stack_frame = self.stack_frames.get(&function).unwrap();

        /* Store return value */
        if let Some(operand) = &ret.operand {
            assert_eq!(function.as_ref().ret_ty.clone(), operand.as_ref().typed());

            /* Get src/dst value */
            let mut dst_value = self.get_ret_value(function.clone(), stack_frame).unwrap();
            self.read_value(&mut dst_value);

            let mut src_value = match &*operand.as_ref() {
                crate::bitcode::operand::Operand::Constant(constant) => {
                    let src_value = self.get_value_from_constant(constant.clone());
                    src_value
                }
                crate::bitcode::operand::Operand::Function(_) => {
                    panic!("Destination of return instruction must not be function operand!")
                }
                crate::bitcode::operand::Operand::GlobalVariable(var) => {
                    let mut src_value = self.global_var_values.get(var).unwrap().clone();
                    self.read_value(&mut src_value);
                    src_value
                }
                crate::bitcode::operand::Operand::LocalVariable(var) => {
                    let mut src_value = self.get_value(var.clone(), stack_frame).unwrap();
                    self.read_value(&mut src_value);
                    src_value
                }
                crate::bitcode::operand::Operand::__UNINITIALIZED => {
                    panic!("Unable to get value from uninitialized operand!");
                }
            };
            log::info!("Value of '{}': {}", operand, src_value);

            /* Assign src to dst */
            value::Value::assign_val(&mut dst_value, &mut src_value);

            /* Write dst value */
            self.write_value(&dst_value);
        }

        /* Pop stack frame */
        let old_sp = self.sp;
        self.sp = self.fp;

        /* Pop frame pointer */
        log::debug!("Old Frame Pointer: {}", stringify_address!(self.fp));
        self.fp = self.pop_ptr();
        log::debug!("New Frame Pointer: {}", stringify_address!(self.fp));

        /* Pop return address */
        let ptr_ret_addr = self.sp;
        let pc = self.pop_ptr() as usize;
        log::info!(
            "Return address: {} (@{})",
            pc,
            stringify_address!(ptr_ret_addr)
        );

        /* Optionally: Cleanup of pointer to return value */
        if let Some(_operand) = &ret.operand {
            self.pop_ptr();
        }

        /* Cleanup of pointers to parameters */
        if !function.as_ref().variadic {
            for param in &function.as_ref().parameters {
                self.sp = unsafe { self.sp.add(param.as_ref().size()) };
                let reminder = (self.sp as usize) % interpreter::STACK_ALIGNMENT;
                if reminder != 0 {
                    self.sp = unsafe { self.sp.add(interpreter::STACK_ALIGNMENT - reminder) };
                }
            }
        } else {
            let prev_call_instr = match self.bitcode.instructions.get(pc - 1) {
                Some(prev_call_instr) => prev_call_instr,
                None => {
                    let error = error::JitError::InvalidPC;
                    log::error!(
                        "Unable to process parameters of variadic call in ret instruction: {}",
                        error
                    );
                    return Err(error);
                }
            };

            match &*prev_call_instr.as_ref() {
                crate::bitcode::instructions::instruction::Instruction::Call(call) => {
                    for param in &call.parameters {
                        self.sp = unsafe { self.sp.add(param.as_ref().size()) };
                        let reminder = (self.sp as usize) % interpreter::STACK_ALIGNMENT;
                        if reminder != 0 {
                            self.sp =
                                unsafe { self.sp.add(interpreter::STACK_ALIGNMENT - reminder) };
                        }
                    }
                }
                _ => panic!(
                    "Preceeding instruction relative to return address must be call instruction"
                ),
            }
        }

        log::debug!("Old Stack Pointer: {}", stringify_address!(old_sp));
        log::debug!("New Stack Pointer: {}", stringify_address!(self.sp));

        /* Perform ret */
        self.pc = pc;

        Ok(())
    }

    fn pop_ptr(&mut self) -> *mut u8 {
        let ret = self.read_raw_value(self.sp.cast());

        self.sp = unsafe { self.sp.add(core::mem::size_of::<*mut u8>()) };
        let reminder = (self.sp as usize) % interpreter::STACK_ALIGNMENT;
        if reminder != 0 {
            self.sp = unsafe { self.sp.add(interpreter::STACK_ALIGNMENT - reminder) };
        }

        ret
    }
}
