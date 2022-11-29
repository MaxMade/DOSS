use crate::bitcode::instructions::alloca;
use crate::bitcode::program_counter::ProgramCounter;
use crate::error;
use crate::interpreter::interpreter;
use crate::interpreter::values::value;

use log::Level::Debug;

impl interpreter::Interpreter {
    /// Interpret `alloca` instruction
    ///
    /// * `alloc`: Instruction
    pub fn interpret_alloca(&mut self, alloca: &alloca::Alloca) -> Result<(), error::JitError> {
        /* Get associated stack frame */
        let function = self.lookup_function(alloca.get_pc()).unwrap();
        let stack_frame = self.stack_frames.get(&function).unwrap();

        /* Get destintation operand/value */
        let dst_operand = match &alloca.dst_operand {
            crate::bitcode::operand::Operand::LocalVariable(dst_operand) => dst_operand,
            _ => panic!("Destintation operand of alloca instruction must be a local operand!"),
        };
        let mut dst_value = self.get_value(dst_operand.clone(), &stack_frame).unwrap();

        /* Update pointer */
        let offset = stack_frame
            .offset_alloca
            .get(&dst_operand.as_ref().get_identifier())
            .unwrap();
        match &mut dst_value {
            value::Value::PointerValue(ptr_value) => {
                ptr_value.val = unsafe { self.sp.add(*offset) }
            }
            _ => panic!("Destintation of alloca instruction must be pointer value!"),
        }
        self.write_value(&dst_value);

        /* Increment program counter */
        self.pc += 1;

        if log::log_enabled!(Debug) {
            let function = self.lookup_function(alloca.get_pc()).unwrap();
            let stack_frame = self.stack_frames.get(&function).unwrap();

            let dst_operand = match &alloca.dst_operand {
                crate::bitcode::operand::Operand::LocalVariable(local_variable) => local_variable,
                _ => panic!(
                    "Target of alloca instruction must be local variable (instead of {})!",
                    alloca.dst_operand
                ),
            };

            let dst_operand_value = self.get_value(dst_operand.clone(), stack_frame).unwrap();
            log::debug!("value of '{}': {}", dst_operand, dst_operand_value);
        }

        Ok(())
    }
}
