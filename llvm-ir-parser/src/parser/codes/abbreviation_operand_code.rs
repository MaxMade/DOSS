//! Abbreviation Definiton Operands

use crate::error;
use core::convert::TryFrom;
use core::fmt::Display;

#[derive(Debug, Copy, Clone, PartialEq)]
/// Abbreviation Definiton Operands
///
/// Each abbreviation definition may consists of serval abbrevation operands. These operands come in three forms:
/// * Literal operands: `[1 (1), litvalue (vbr8)]` — Literal operands specify that the value in the result is always a single specific value.
/// * Encoding info without data: `[0 (1), encoding (3)]` — Operand encodings that do not have extra data are just emitted as their code.
/// * Encoding info with data: `[0 (1), encoding (3), value (vbr5)]` — Operand encodings that do have extra data are emitted as their code, followed by the extra data.
///
/// See [DEFINE_ABBREV_ENCODING](https://www.llvm.org/docs/BitCodeFormat.html#define-abbrev-encoding).
pub enum AbbreviationOperandCode {
    /// Fixed-width Operand
    ///
    /// Encoding: `[0 (1), FIXED_ENCODING (3), width (vbr5)]`.
    FixedEncodedOperand = 1,
    /// Variable-width Operand
    ///
    /// Encoding: `[0 (1), VARIABLE_ENCODING (3), width (vbr5)]`.
    VariableEncodedOperand = 2,
    /// Array Operand
    ///
    /// The array operand takes no extra data, but expects another operand to follow it, indicating
    /// the element type of the array. Its length is described by the first entry (as vbr6) of the
    /// abbreviation.
    ///
    /// Encoding: `[0 (1), ARRAY_ENCODING (3)]`.
    ArrayEncodedOperand = 3,
    /// Character Operand
    ///
    /// This operand takes no extra data, but is emitted as a fixed-width 6 bit value, encoding
    /// character as follows:
    ///
    /// | Character | Numeric value |
    /// |:---------:|:-------------:|
    /// | `a` - `z` |  0 - 25       |
    /// | `A` - `Z` | 26 - 51       |
    /// | `0` - `9` | 52 - 61       |
    /// | `.`       | 62            |
    /// | `_`       | 63            |
    ///
    /// The Char6EncodedOperand will typically follow the ArrayEncodedOperand to be used as a
    /// artificial string operand.
    ///
    /// Encoding: `[0, CHAR6_ENCODING (3)]`
    Char6EncodedOperand = 4,
    /// Blob Operand
    ///
    /// The blob operand takes no extra data. The length of 8-bit object array is indicated by its
    /// first entry (as vbr6).
    ///
    /// Encoding: `[0 (1), BLOB_ENCODING (3)]`.
    BlobEncodedOperand = 5,
}

impl Display for AbbreviationOperandCode {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            AbbreviationOperandCode::FixedEncodedOperand => write!(f, "FixedEncodedOperand"),
            AbbreviationOperandCode::VariableEncodedOperand => write!(f, "VariableEncodedOperand"),
            AbbreviationOperandCode::ArrayEncodedOperand => write!(f, "ArrayEncodedOperand"),
            AbbreviationOperandCode::Char6EncodedOperand => write!(f, "Char6EncodedOperand"),
            AbbreviationOperandCode::BlobEncodedOperand => write!(f, "BlobEncodedOperand"),
        }
    }
}

impl TryFrom<usize> for AbbreviationOperandCode {
    type Error = error::ParserError;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        if value == Self::FixedEncodedOperand as usize {
            Ok(Self::FixedEncodedOperand)
        } else if value == Self::VariableEncodedOperand as usize {
            Ok(Self::VariableEncodedOperand)
        } else if value == Self::ArrayEncodedOperand as usize {
            Ok(Self::ArrayEncodedOperand)
        } else if value == Self::Char6EncodedOperand as usize {
            Ok(Self::Char6EncodedOperand)
        } else if value == Self::BlobEncodedOperand as usize {
            Ok(Self::BlobEncodedOperand)
        } else {
            let error = error::ParserError::InvalidAbbreviationOperandCode { code: value };
            log::error!("{}", error);
            return Err(error);
        }
    }
}
