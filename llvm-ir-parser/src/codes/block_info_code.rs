use crate::error;
use std::convert::TryFrom;
use std::fmt::Display;

#[derive(Debug, Clone, Copy, Eq, Hash, PartialEq)]
pub enum BlockInfoCode {
    SetBID = 1,
    BlockName = 2,
    SetRecordName = 3,
}

impl Display for BlockInfoCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BlockInfoCode::SetBID => write!(f, "SetBID"),
            BlockInfoCode::BlockName => write!(f, "BlockName"),
            BlockInfoCode::SetRecordName => write!(f, "SetRecordName"),
        }
    }
}

impl TryFrom<usize> for BlockInfoCode {
    type Error = error::JitError;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        if value == Self::SetBID as usize {
            return Ok(Self::SetBID);
        } else if value == Self::BlockName as usize {
            return Ok(Self::BlockName);
        } else if value == Self::SetRecordName as usize {
            return Ok(Self::SetRecordName);
        } else {
            let error = error::JitError::InvalidBlockInfoCode { code: value };
            log::error!("{}", error);
            return Err(error);
        }
    }
}
