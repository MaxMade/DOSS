use crate::bitcode::alloca;
use crate::bitcode::program_counter::ProgramCounter;
use crate::error;
use crate::interpreter::interpreter;

use log::Level::Debug;

impl interpreter::Interpreter {
    /// Interpret `alloca` instruction
    ///
    /// * `_alloc`: Instruction
    pub fn interpret_alloca(&mut self, alloca: &alloca::Alloca) -> Result<(), error::JitError> {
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
            log::debug!(
                "value of '{}': {}",
                dst_operand,
                dst_operand_value
            );
        }

        Ok(())
    }
}
