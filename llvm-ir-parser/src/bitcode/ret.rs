use crate::bitcode::r#type::Typed;
use std::fmt::Display;
use std::marker::PhantomData;

use crate::bitcode::bitcode;
use crate::bitcode::instruction;
use crate::bitcode::operand;
use crate::bitcode::record;
use crate::bitcode::record::ProcessRecord;
use crate::error;

#[derive(Debug, PartialEq, Eq)]
pub struct Ret {
    operand: Option<operand::Operand>,
}

impl Display for Ret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if let Some(operand) = &self.operand {
            write!(f, "ret {}", operand)
        } else {
            write!(f, "ret void")
        }
    }
}

impl ProcessRecord<Ret> for bitcode::Bitcode {
    fn process_abbrev_record(
        &mut self,
        record: record::AbbreviatedRecord,
    ) -> Result<std::marker::PhantomData<Ret>, error::JitError> {
        /* Get surrounding function */
        let function = match self.functions.get(self.current_function_idx) {
            Some(function) => function,
            None => {
                let error = error::JitError::UnknownFunction;
                log::error!(
                    "Unable to allocate local variable for result of ret: {}",
                    error
                );
                return Err(error);
            }
        };

        /* Get (optional) operand */
        let operand = match record.values.get(1) {
            Some(operand) => operand,
            None => {
                let ret = instruction::Instruction::Ret(Ret { operand: None });
                log::info!("{}", ret);

                let ret = instruction::InstructionRef::new(ret);
                function.as_ref().borrow_mut().instructions.push(ret);
                return Ok(PhantomData::default());
            }
        };
        let operand = match operand {
            record::AbbreviatedRecordOperand::FixedWidthOperand { value }
            | record::AbbreviatedRecordOperand::VariableWidthOperand { value } => *value,
            _ => {
                let error = error::JitError::InvalidRecordOperandType;
                log::error!("Unable to read operand of ret: {}", error);
                return Err(error);
            }
        };
        let operand = match bitcode::Bitcode::get_operand(self, operand) {
            Ok(operand) => operand,
            Err(error) => {
                log::error!("Unable to read operand of ret: {}", error);
                return Err(error);
            }
        };

        let ret = instruction::Instruction::Ret(Ret {
            operand: Some(operand),
        });
        log::info!("{}", ret);

        let ret = instruction::InstructionRef::new(ret);
        function.as_ref().borrow_mut().instructions.push(ret);
        return Ok(PhantomData::default());
    }
}
