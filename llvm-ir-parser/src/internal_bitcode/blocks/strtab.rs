//! String table block.

use alloc::string::String;
use alloc::string::ToString;
use core::marker::PhantomData;

use crate::error;
use crate::internal_bitcode::bitcode::Bitcode;
use crate::internal_bitcode::record;
use crate::internal_bitcode::record::ProcessRecord;
use crate::parser::bitcode_reader;

/// String table marker
///
/// The string table of the bitcode file.
#[derive(Debug)]
pub enum Strtab {}

impl<'a> ProcessRecord<Strtab> for bitcode_reader::BitcodeReader<'a> {
    /// Process abbreviated record within `STRTAB_BLOCK`.
    ///
    /// * `record`: Abbreviated record
    ///
    /// # Errors
    /// error::ParserError::InvalidRecordOperandNumber
    /// error::ParserError::InvalidRecordOperandType
    /// error::ParserError::UnkownSymbol
    fn process_abbrev_record(
        &mut self,
        _: &mut Bitcode,
        record: record::AbbreviatedRecord,
    ) -> Result<PhantomData<Strtab>, error::ParserError> {
        let operand = match record.values.get(1) {
            Some(operand) => operand,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to read operand of symtab: {}", error);
                return Err(error);
            }
        };
        let operand = match operand {
            record::AbbreviatedRecordOperand::BlobOperand { values } => values,
            _ => {
                let error = error::ParserError::InvalidRecordOperandType;
                log::error!("Unable to read operand of symtab: {}", error);
                return Err(error);
            }
        };
        let mut entry = String::new();
        for character in operand.iter() {
            let chararcter = char::from_u32(*character as u32).unwrap_or('�');
            entry.push(chararcter);
        }
        log::debug!("\"{}\"", entry);

        self.strtab.push(entry);
        return Ok(PhantomData::default());
    }

    /// Process unabbreviated record within `STRTAB_BLOCK`.
    ///
    /// * `record`: Unabbreviated record
    fn process_unabbrev_record(
        &mut self,
        _: &mut Bitcode,
        record: record::UnabbreviatedRecord,
    ) -> Result<core::marker::PhantomData<Strtab>, error::ParserError> {
        let mut entry = String::new();
        for character in record.operands.iter() {
            let chararcter = char::from_u32(*character as u32).unwrap_or('�');
            entry.push(chararcter);
        }
        let entry = entry.trim();
        log::debug!("\"{}\"", entry);

        self.strtab.push(entry.to_string());
        return Ok(PhantomData::default());
    }
}
