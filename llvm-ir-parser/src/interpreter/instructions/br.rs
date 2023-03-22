use crate::bitcode::program_counter::ProgramCounter;

use crate::bitcode::instructions::br;
use crate::error;
use crate::interpreter::interpreter;
use crate::interpreter::values::value;

impl interpreter::Interpreter {
    /// Interpret `br` instruction
    ///
    /// * `br`: Instruction
    pub fn interpret_br(&mut self, br: &br::Br) -> Result<(), error::JitError> {
        /* Conditional branch */
        if let Some(condition) = &br.condition {
            let condition = match &*condition.as_ref() {
                crate::bitcode::operand::Operand::Constant(_) => {
                    panic!("Condition of br instruction must not be a constant!")
                }
                crate::bitcode::operand::Operand::Function(_) => {
                    panic!("Condition of br instruction must not be a function!")
                }
                crate::bitcode::operand::Operand::GlobalVariable(_) => todo!(),
                crate::bitcode::operand::Operand::LocalVariable(local_var) => {
                    let function = self.lookup_function(br.get_pc()).unwrap();
                    let stack_frame = self.stack_frames.get(&function).unwrap();
                    let mut condition_value =
                        self.get_value(local_var.clone(), stack_frame).unwrap();
                    self.read_value(&mut condition_value);

                    log::debug!("Value of '{}': {}", condition, condition_value);

                    /* Update pointer to load from source */
                    match &mut condition_value {
                        value::Value::BoolValue(value) => value.val,
                        _ => panic!("Unexected "),
                    }
                }
                crate::bitcode::operand::Operand::__UNINITIALIZED => {
                    panic!("Unable to get value from uninitialized condition operand!");
                }
            };

            /* Evaluate if-/else-branch */
            let pc = match condition {
                true => br.if_true_dst.unwrap(),
                false => br.if_false_dst.unwrap(),
            };

            self.pc = pc;

        /* Unconditional branch */
        } else {
            self.pc = br.dst.unwrap();
        }

        Ok(())
    }
}
