//! Abstraction of Abbreviation ID Codes

use core::fmt::Display;

/// Abstraction of Abbreviation ID Codes
///
/// The container format of the LLVM bitcode is implemented by the generic bitstream format that
/// consists of [blocks](crate::parser::codes::block_id) and [data records](crate::internal_bitcode::record). Each
/// of its entries start with an `AbbreviationID`.
///
/// See [Abbreviation IDs](https://www.llvm.org/docs/BitCodeFormat.html#abbreviation-ids).
#[derive(Debug, Copy, Clone, PartialEq)]
pub enum AbbreviationID {
    /// End current block.
    ///
    /// Encoding: `[END_BLOCK, <align32bits>]`.
    EndBlock,
    /// Enter new subblock.
    ///
    /// Encoding: `[ENTER_SUBBLOCK, blockid (vbr8), newabbrevlen (vbr4), <align32bits>, blocklen (32)]`.
    EnterSubblock,
    /// Define new abbreviation.
    ///
    /// Encoding: `[DEFINE_ABBREV, numabbrevops (vbr5), abbrevop0, abbrevop1, ...]`.
    /// See [AbbreviationOperandCode](crate::parser::codes::abbreviation_operand_code::AbbreviationOperandCode) for encoding of
    /// abbrevation operands.
    DefineAbbreviation,
    /// Add new unabbreviated record.
    ///
    /// Encoding: `[UNABBREV_RECORD, code (vbr6), numops (vbr6), op0 (vbr6), op1 (vbr6), ...].
    UnabbreviatedRecord,
    /// Add new (application-specific) abbreviated record.
    ///
    /// Encoding: `[<abbrevid>, fields...]`. The assocaited ID is implicitly derived (starting
    /// from 4).
    AbbreviatedRecord(usize),
}

impl Display for AbbreviationID {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            AbbreviationID::EndBlock => write!(f, "EndBlock"),
            AbbreviationID::EnterSubblock => write!(f, "EnterSubblock"),
            AbbreviationID::DefineAbbreviation => write!(f, "DefineAbbreviation"),
            AbbreviationID::UnabbreviatedRecord => write!(f, "UnabbreviatedRecord"),
            AbbreviationID::AbbreviatedRecord(id) => write!(f, "AbbreviatedRecord({})", id),
        }
    }
}

impl From<usize> for AbbreviationID {
    fn from(id: usize) -> Self {
        match id {
            0 => Self::EndBlock,
            1 => Self::EnterSubblock,
            2 => Self::DefineAbbreviation,
            3 => Self::UnabbreviatedRecord,
            id => Self::AbbreviatedRecord(id),
        }
    }
}
