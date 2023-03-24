use crate::bitcode::instructions::extract_val;
use crate::error;
use crate::interpreter::interpreter;
use crate::interpreter::values::value;

impl interpreter::Interpreter {
    /// Interpret `extract_val` instruction
    ///
    /// * `extract_val`: Instruction
    pub fn interpret_extract_val(
        &mut self,
        extract_val: &extract_val::ExtractValue,
    ) -> Result<(), error::JitError> {
        /* Get source value */
        let src_operand = &extract_val.src_operand;
        let src_value = self.get_value_from_operand(src_operand);
        log::debug!("Value of '{}': {}", src_operand, src_value);

        /* Get destination value */
        let dst_operand = &extract_val.dst_operand;
        let mut dst_value = self.get_value_from_operand(dst_operand);

        /* Extract value */
        let mut drag_value = src_value;
        for index in &extract_val.indices {
            drag_value = match drag_value {
                value::Value::ArrayValue(array_value) => array_value.vals[*index].clone(),
                value::Value::StructValue(struct_value) => struct_value.vals[*index].clone(),
                _ => panic!(
                    "Unable to extract value at index {} from value {}!",
                    index, drag_value
                ),
            }
        }

        /* Assign value to destination value */
        value::Value::assign_val(&mut dst_value, &drag_value);
        log::debug!("Value of '{}': {}", dst_operand, dst_value);

        /* Write destination value back */
        self.write_value(&dst_value);

        /* Increment program counter */
        self.pc += 1;

        Ok(())
    }
}
