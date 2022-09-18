use std::convert::TryFrom;
use std::fmt::Display;

use crate::bitcode::record;
use crate::codes;
use crate::error;

#[derive(Debug)]
pub enum BlockInfo {
    SetBID { id: codes::block_id::BlockID },
    BlockName { name: String },
    SetRecordName { name: String },
}

impl Display for BlockInfo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BlockInfo::SetBID { id } => write!(f, "SetBID({})", id),
            BlockInfo::BlockName { name } => write!(f, "BlockName({})", name),
            BlockInfo::SetRecordName { name } => write!(f, "SetRecordName({})", name),
        }
    }
}

impl TryFrom<record::Record> for BlockInfo {
    type Error = error::JitError;

    fn try_from(value: record::Record) -> Result<Self, Self::Error> {
        match value {
            record::Record::AbbreviatedRecord(record) => Self::try_from(record),
            record::Record::UnabbreviatedRecord(record) => Self::try_from(record),
        }
    }
}

impl TryFrom<record::AbbreviatedRecord> for BlockInfo {
    type Error = error::JitError;

    fn try_from(value: record::AbbreviatedRecord) -> Result<Self, Self::Error> {
        todo!("TODO: Implement BlockInfo::try_from({})", value)
    }
}

impl TryFrom<record::UnabbreviatedRecord> for BlockInfo {
    type Error = error::JitError;

    fn try_from(value: record::UnabbreviatedRecord) -> Result<Self, Self::Error> {
        /* Sanity check: Unabbreviated record must have single operand */
        if value.operands.len() != 1 {
            let error = error::JitError::InvalidRecordOperandNumber;
            log::error!("Unable to parse {} as blockinfo entry: {}", value, error);
            return Err(error);
        }

        /* Parse record code */
        let code = match codes::block_info_code::BlockInfoCode::try_from(value.code) {
            Ok(code) => code,
            Err(error) => {
                log::error!("Unable to parse code of blockinfo entry: {}", error);
                return Err(error);
            }
        };

        /* Further process record based on provided code */
        match code {
            codes::block_info_code::BlockInfoCode::SetBID => {
                let block_id = match codes::block_id::BlockID::try_from(value.operands[0]) {
                    Ok(block_id) => block_id,
                    Err(error) => {
                        log::error!(
                            "Unable to parse block id of SetBID within blockinfo entry: {}",
                            error
                        );
                        return Err(error);
                    }
                };

                return Ok(Self::SetBID { id: block_id });
            }
            codes::block_info_code::BlockInfoCode::BlockName => todo!(),
            codes::block_info_code::BlockInfoCode::SetRecordName => todo!(),
        }
    }
}
