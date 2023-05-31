//! Record Codes within BLOCKINFO block.

use crate::error;
use core::convert::TryFrom;
use core::fmt::Display;

/// Record Codes within BLOCKINFO block.
///
/// See [BLOCKINFO Block](https://www.llvm.org/docs/BitCodeFormat.html#blockinfo-block).
#[derive(Debug, Clone, Copy, Eq, Hash, PartialEq)]
pub enum BlockInfoCode {
    /// The `SETBID` record (code 1) indicates which block ID is being described.
    ///
    /// Encoding: `[SETBID, blockid]`.
    SetBID = 1,
    /// The `BLOCKNAME` record (code 2) specifies the block name.
    ///
    /// Encoding: `[BLOCKNAME, ...name...]`.
    BlockName = 2,
    /// The `SETRECORDNAME` record (code 3) specifies a record ID and its associated name.
    ///
    /// Encoding: `[SETRECORDNAME, RecordID, ...name...]`.
    SetRecordName = 3,
}

impl Display for BlockInfoCode {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            BlockInfoCode::SetBID => write!(f, "SetBID"),
            BlockInfoCode::BlockName => write!(f, "BlockName"),
            BlockInfoCode::SetRecordName => write!(f, "SetRecordName"),
        }
    }
}

impl TryFrom<usize> for BlockInfoCode {
    type Error = error::ParserError;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        if value == Self::SetBID as usize {
            return Ok(Self::SetBID);
        } else if value == Self::BlockName as usize {
            return Ok(Self::BlockName);
        } else if value == Self::SetRecordName as usize {
            return Ok(Self::SetRecordName);
        } else {
            let error = error::ParserError::InvalidBlockInfoCode { code: value };
            log::error!("{}", error);
            return Err(error);
        }
    }
}
