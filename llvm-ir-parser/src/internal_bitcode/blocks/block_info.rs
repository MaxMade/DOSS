//! `BLOCKINFO` block.

use core::convert::TryFrom;
use core::marker::PhantomData;

use crate::error;
use crate::internal_bitcode::bitcode::Bitcode;
use crate::internal_bitcode::record;
use crate::internal_bitcode::record::ProcessRecord;
use crate::parser::bitcode_reader;
use crate::parser::codes;

/// `BLOCKINFO` Marker.
#[derive(Debug)]
pub enum BlockInfo {}

impl<'a> ProcessRecord<BlockInfo> for bitcode_reader::BitcodeReader<'a> {
    /// Process unabbreviated record within `BLOCKINFO` block.
    ///
    /// The `BLOCKINFO` allows the description of metadata (such as names of blocks/records) for
    /// other blocks. Hereby, the `SetBID` record will be used to indicate the target block ID.
    /// Mainly, globally referencable abbreviations will be introduced.
    ///
    /// * `record`: Unabbreviated record
    ///
    /// # Errors
    ///
    /// * [InvalidBlockInfoCode](crate::error::ParserError::InvalidBlockInfoCode)
    /// * [InvalidRecordOperandNumber](crate::error::ParserError::InvalidRecordOperandNumber)
    ///
    /// See [UnexpectedAbbreviatedRecord](https://www.llvm.org/docs/BitCodeFormat.html#blockinfo-block).
    fn process_unabbrev_record(
        &mut self,
        _: &mut Bitcode,
        record: record::UnabbreviatedRecord,
    ) -> Result<core::marker::PhantomData<BlockInfo>, error::ParserError> {
        /* Parse record code */
        let code = match codes::block_info_code::BlockInfoCode::try_from(record.code) {
            Ok(code) => code,
            Err(error) => {
                log::error!("Unable to parse code of blockinfo entry: {}", error);
                return Err(error);
            }
        };

        /* Further process record based on provided code */
        match code {
            codes::block_info_code::BlockInfoCode::SetBID => {
                let block_id = match record.operands.get(0) {
                    Some(block_id) => *block_id,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse {} as blockinfo entry: {}", record, error);
                        return Err(error);
                    }
                };
                let block_id = codes::block_id::BlockID::from(block_id);
                log::debug!("Set Block ID: {}", block_id);
                self.block_info_target = Some(block_id);
            }
            codes::block_info_code::BlockInfoCode::BlockName => todo!(),
            codes::block_info_code::BlockInfoCode::SetRecordName => todo!(),
        }

        Ok(PhantomData::default())
    }
}
