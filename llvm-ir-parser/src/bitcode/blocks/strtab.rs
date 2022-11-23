use core::marker::PhantomData;

use crate::bitcode::bitcode;
use crate::bitcode::record;
use crate::bitcode::record::ProcessRecord;
use crate::error;

/// String table marker
///
/// The string table of the bitcode file.
#[derive(Debug)]
pub enum Strtab {}

impl ProcessRecord<Strtab> for bitcode::Bitcode {
    /// Process abbreviated record within `STRTAB_BLOCK`.
    ///
    /// * `record`: Abbreviated record
    ///
    /// # Errors
    /// error::JitError::InvalidRecordOperandNumber
    /// error::JitError::InvalidRecordOperandType
    /// error::JitError::UnkownSymbol
    fn process_abbrev_record(
        &mut self,
        record: record::AbbreviatedRecord,
    ) -> Result<PhantomData<Strtab>, error::JitError> {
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
        for mut function in self.declared_functions.iter().map(|e| e.as_mut()) {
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

        for mut global_variable in self.global_variables.iter().map(|e| e.as_mut()) {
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

        self.strtab.push(entry);
        return Ok(PhantomData::default());
    }

    /// Process unabbreviated record within `STRTAB_BLOCK`.
    ///
    /// * `record`: Unabbreviated record
    fn process_unabbrev_record(
        &mut self,
        record: record::UnabbreviatedRecord,
    ) -> Result<core::marker::PhantomData<Strtab>, error::JitError> {
        let mut entry = String::new();
        for character in record.operands.iter() {
            let chararcter = char::from_u32(*character as u32).unwrap_or('�');
            entry.push(chararcter);
        }
        let entry = entry.trim();
        log::info!("\"{}\"", entry);

        self.strtab.push(entry.to_string());
        return Ok(PhantomData::default());
    }
}
