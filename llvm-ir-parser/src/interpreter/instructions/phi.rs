use crate::bitcode::instructions::phi;
use crate::bitcode::program_counter::ProgramCounter;
use crate::error;
use crate::interpreter::interpreter;
use crate::interpreter::values::value;

impl interpreter::Interpreter {
    /// Interpret `phi` instruction
    ///
    /// * `alloc`: Instruction
    pub fn interpret_phi(&mut self, phi: &phi::Phi) -> Result<(), error::JitError> {
        /* Get associated stack frame */
        let function = self.lookup_function(phi.get_pc()).unwrap();
        let stack_frame = self.stack_frames.get(&function).unwrap();

        /* Get destintation operand/value */
        let dst_operand = match &*phi.dst_operand.as_ref() {
            crate::bitcode::operand::Operand::LocalVariable(dst_operand) => dst_operand.clone(),
            _ => panic!("Destintation operand of phi instruction must be a local operand!"),
        };
        let mut dst_value = self.get_value(dst_operand.clone(), &stack_frame).unwrap();

        /* Get source operand/value */
        let src_operand = match phi
            .src_operands
            .iter()
            .find(|(basic_block_id, _operand)| *basic_block_id == self.prev_basic_block)
        {
            Some((_src_basic_block_id, src_operand)) => src_operand,
            None => {
                let error = error::JitError::UnknownOperand;
                log::error!(
                    "Unable to process source operand of phi instruction: {}",
                    error
                );
                return Err(error);
            }
        };
        let src_value = self.get_value_from_operand(src_operand);

        /* Update destintation operand */
        value::Value::assign_val(&mut dst_value, &src_value);
        self.write_value(&dst_value);

        log::debug!("Value of '{}': {}", src_operand, src_value);
        log::debug!("Value of '{}': {}", dst_operand, dst_value);

        /* Increment program counter */
        self.pc += 1;

        Ok(())
    }
}
