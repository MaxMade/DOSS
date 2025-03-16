//! Symbol table block.

use alloc::string::String;
use core::marker::PhantomData;

use crate::error;
use crate::internal_bitcode::bitcode::Bitcode;
use crate::internal_bitcode::record;
use crate::internal_bitcode::record::ProcessRecord;
use crate::parser::bitcode_reader;

/// Symbol table.
#[derive(Debug)]
pub enum Symtab {}

impl<'a> ProcessRecord<Symtab> for bitcode_reader::BitcodeReader<'a> {
    fn process_abbrev_record(
        &mut self,
        _: &mut Bitcode,
        record: record::AbbreviatedRecord,
    ) -> Result<PhantomData<Symtab>, error::ParserError> {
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

        self.symtab.push(entry);
        return Ok(PhantomData::default());
    }
}
