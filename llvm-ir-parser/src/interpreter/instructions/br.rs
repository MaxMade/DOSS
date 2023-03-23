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
            /* Get value */
            let condition_value = self.get_value_from_operand(condition);
            let value = match condition_value {
                value::Value::BoolValue(value) => value.val,
                _ => panic!("Unexected boolean value for condition of br instruction"),
            };

            /* Evaluate if-/else-branch */
            let pc = match value {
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
