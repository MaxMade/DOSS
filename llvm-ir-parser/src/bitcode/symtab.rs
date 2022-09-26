use std::marker::PhantomData;

use crate::bitcode::bitcode;
use crate::bitcode::record;
use crate::bitcode::record::ProcessRecord;
use crate::error;

#[derive(Debug)]
pub enum Symtab {}

impl ProcessRecord<Symtab> for bitcode::Bitcode {
    fn process_abbrev_record(
        &mut self,
        record: record::AbbreviatedRecord,
    ) -> Result<PhantomData<Symtab>, error::JitError> {
        let operand = match record.values.get(1) {
            Some(operand) => operand,
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
                log::error!("Unable to read operand of symtab: {}", error);
                return Err(error);
            }
        };
        let operand = match operand {
            record::AbbreviatedRecordOperand::BlobOperand { values } => values,
            _ => {
                let error = error::JitError::InvalidRecordOperandType;
                log::error!("Unable to read operand of symtab: {}", error);
                return Err(error);
            }
        };
        let mut entry = String::new();
        for character in operand.iter() {
            let chararcter = char::from_u32(*character as u32).unwrap_or('�');
            entry.push(chararcter);
        }
        log::info!("\"{}\"", entry);

        /* Update names */
        for mut function in self.functions.iter().map(|e| e.as_ref().borrow_mut()) {
            let identifier = match entry
                .get(function.strtab_offset..function.strtab_offset + function.strtab_size)
            {
                Some(identifier) => identifier,
                None => {
                    let error = error::JitError::UnknownSymbol;
                    log::error!("Unable to set function name: {}", error);
                    return Err(error);
                }
            };

            function.set_identifier(identifier.to_string());
        }

        for mut global_variable in self
            .global_variables
            .iter()
            .map(|e| e.as_ref().borrow_mut())
        {
            let identifier = match entry.get(
                global_variable.strtab_offset
                    ..global_variable.strtab_offset + global_variable.strtab_size,
            ) {
                Some(identifier) => identifier,
                None => {
                    let error = error::JitError::UnknownSymbol;
                    log::error!("Unable to set global_variable name: {}", error);
                    return Err(error);
                }
            };

            global_variable.set_identifier(identifier.to_string());
        }

        self.symtab.push(entry);
        return Ok(PhantomData::default());
    }
}
