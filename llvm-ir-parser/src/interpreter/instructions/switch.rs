use crate::bitcode::instructions::switch;
use crate::error;
use crate::interpreter::interpreter;
use crate::interpreter::values::value;

impl interpreter::Interpreter {
    /// Interpret `switch` instruction
    ///
    /// * `switch`: Instruction
    pub fn interpret_switch(&mut self, switch: &switch::Switch) -> Result<(), error::JitError> {
        /* Get condition operand */
        let condition_operand = &switch.condition;

        /* Get condition operand value */
        let condition_value = self.get_value_from_operand(condition_operand);
        log::debug!("Value of {}: {}", condition_operand, condition_value);

        /* Find matching case */
        assert!(switch.values.len() == switch.labels_dst.len());
        for (value, label) in switch.values.iter().zip(switch.labels_dst.iter()) {
            let value = match &*value.as_ref() {
                crate::bitcode::operand::Operand::Constant(value) => value.clone(),
                _ => panic!("Case operand of switch must be a constant!"),
            };

            let matching = match &condition_value {
                value::Value::FloatValue(float_value) => match &*value.as_ref() {
                    crate::bitcode::blocks::constant::Constant::Null { ty: _ } => {
                        float_value.val == 0.0
                    }
                    crate::bitcode::blocks::constant::Constant::Float { ty: _, value } => {
                        float_value.val == *value as f32
                    }
                    _ => panic!("Expected float constant for float condition operand!"),
                },
                value::Value::DoubleValue(double_value) => match &*value.as_ref() {
                    crate::bitcode::blocks::constant::Constant::Null { ty: _ } => {
                        double_value.val == 0.0
                    }
                    crate::bitcode::blocks::constant::Constant::Float { ty: _, value } => {
                        double_value.val == *value
                    }
                    _ => panic!("Expected double constant for double condition operand!"),
                },
                value::Value::BoolValue(bool_value) => match &*value.as_ref() {
                    crate::bitcode::blocks::constant::Constant::Null { ty: _ } => {
                        bool_value.val == false
                    }
                    crate::bitcode::blocks::constant::Constant::Integer { ty: _, value } => {
                        bool_value.val == (value != &0)
                    }
                    _ => panic!("Expected integer constant for integer condition operand!"),
                },
                value::Value::Int8Value(int_value) => match &*value.as_ref() {
                    crate::bitcode::blocks::constant::Constant::Null { ty: _ } => {
                        int_value.val == 0
                    }
                    crate::bitcode::blocks::constant::Constant::Integer { ty: _, value } => {
                        int_value.val == *value as i8
                    }
                    _ => panic!("Expected integer constant for integer condition operand!"),
                },
                value::Value::Int16Value(int_value) => match &*value.as_ref() {
                    crate::bitcode::blocks::constant::Constant::Null { ty: _ } => {
                        int_value.val == 0
                    }
                    crate::bitcode::blocks::constant::Constant::Integer { ty: _, value } => {
                        int_value.val == *value as i16
                    }
                    _ => panic!("Expected integer constant for integer condition operand!"),
                },
                value::Value::Int32Value(int_value) => match &*value.as_ref() {
                    crate::bitcode::blocks::constant::Constant::Null { ty: _ } => {
                        int_value.val == 0
                    }
                    crate::bitcode::blocks::constant::Constant::Integer { ty: _, value } => {
                        int_value.val == *value as i32
                    }
                    _ => panic!("Expected integer constant for integer condition operand!"),
                },
                value::Value::Int64Value(int_value) => match &*value.as_ref() {
                    crate::bitcode::blocks::constant::Constant::Null { ty: _ } => {
                        int_value.val == 0
                    }
                    crate::bitcode::blocks::constant::Constant::Integer { ty: _, value } => {
                        int_value.val == *value as i64
                    }
                    _ => panic!("Expected integer constant for integer condition operand!"),
                },
                value::Value::PointerValue(pointer_value) => match &*value.as_ref() {
                    crate::bitcode::blocks::constant::Constant::Null { ty: _ } => {
                        pointer_value.val.is_null()
                    }
                    crate::bitcode::blocks::constant::Constant::Integer { ty: _, value } => {
                        pointer_value.val as isize == *value
                    }
                    _ => panic!("Expected integer constant for integer condition operand!"),
                },
                value::Value::ArrayValue(_) => panic!("Expected non-array condition value!"),
                value::Value::StructValue(_) => panic!("Expected non-struct condition value!"),
            };

            /* In case of matching value, update PC */
            if matching {
                self.pc = *label;
                return Ok(());
            }
        }

        /* In case of non-matching values, update PC based on default label */
        self.pc = switch.default_label_dst;
        return Ok(());
    }
}
