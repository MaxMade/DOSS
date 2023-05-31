//! Codes for constants table entries.

use crate::error;
use core::convert::TryFrom;
use core::fmt::Display;

/// Codes for constants table entries
///
/// See [ConstantsCodes](https://llvm.org/doxygen/namespacellvm_1_1bitc.html#a2f7b2c9070dd196b7bad476149a7ece1).
#[derive(Debug, PartialEq)]
pub enum ConstantCode {
    /// Set type of following constants table entries.
    Settype = 1,
    /// NULL entry.
    Null = 2,
    /// Undefined entry.
    Undef = 3,
    /// Integer Entry.
    Integer = 4,
    /// Wide integer entry.
    WideInteger = 5,
    /// Floating pointer entry.
    Float = 6,
    /// Aggregated entry (`struct`, `array`, ...).
    Aggregate = 7,
    /// String entry.
    String = 8,
    /// C-style string entry.
    CString = 9,
    /// Result of binary operation.
    CeBinop = 10,
    /// Result of cast operation.
    CeCast = 11,
    /// Result of get-element-pointer operation.
    CeGep = 12,
    /// Result of select operation.
    CeSelect = 13,
    /// Result of extract-element operation.
    CeExtractElt = 14,
    /// Result of insert-element operation.
    CeInsertElt = 15,
    /// Result of shuffle-vector operation.
    CeShuffleVec = 16,
    /// Result of compare operation.
    CeCmp = 17,
    /// Result of extract-element operation.
    CeShufVecEx = 19,
    /// Result of in-bounds get-element-pointer operation.
    CeInboundsGep = 20,
    /// Block address entry.
    Blockaddress = 21,
    /// Data entry.
    Data = 22,
    /// Result of get-element-pointer in-range operation.
    CeGepWithInrangeIndex = 24,
    /// Result of unary operation.
    CeUnop = 25,
    /// Poison entry (result of erroneous operation).
    Poison = 26,
    /// Function which is functionally equivalent to a given function.
    DSOLocalEquivalent = 27,
    /// No control flow integrity value
    NoCfiValue = 29,
    /// Inline assembly value.
    Inlineasm = 30,
}

impl Display for ConstantCode {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Settype => write!(f, "Settype"),
            Self::Null => write!(f, "Null"),
            Self::Undef => write!(f, "Undef"),
            Self::Integer => write!(f, "Integer"),
            Self::WideInteger => write!(f, "WideInteger"),
            Self::Float => write!(f, "Float"),
            Self::Aggregate => write!(f, "Aggregate"),
            Self::String => write!(f, "String"),
            Self::CString => write!(f, "CString"),
            Self::CeBinop => write!(f, "CeBinop"),
            Self::CeCast => write!(f, "CeCast"),
            Self::CeGep => write!(f, "CeGep"),
            Self::CeSelect => write!(f, "CeSelect"),
            Self::CeExtractElt => write!(f, "CeExtractElt"),
            Self::CeInsertElt => write!(f, "CeInsertElt"),
            Self::CeShuffleVec => write!(f, "CeShuffleVec"),
            Self::CeCmp => write!(f, "CeCmp"),
            Self::CeShufVecEx => write!(f, "CeShufVecEx"),
            Self::CeInboundsGep => write!(f, "CeInboundsGep"),
            Self::Blockaddress => write!(f, "Blockaddress"),
            Self::Data => write!(f, "Data"),
            Self::CeGepWithInrangeIndex => write!(f, "CeGepWithInrangeIndex"),
            Self::CeUnop => write!(f, "CeUnop"),
            Self::Poison => write!(f, "Poison"),
            Self::DSOLocalEquivalent => write!(f, "DSOLocalEquivalent"),
            Self::NoCfiValue => write!(f, "NoCfiValue"),
            Self::Inlineasm => write!(f, "Inlineasm"),
        }
    }
}

impl TryFrom<usize> for ConstantCode {
    type Error = error::ParserError;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        if value == Self::Settype as usize {
            Ok(Self::Settype)
        } else if value == Self::Null as usize {
            Ok(Self::Null)
        } else if value == Self::Undef as usize {
            Ok(Self::Undef)
        } else if value == Self::Integer as usize {
            Ok(Self::Integer)
        } else if value == Self::WideInteger as usize {
            Ok(Self::WideInteger)
        } else if value == Self::Float as usize {
            Ok(Self::Float)
        } else if value == Self::Aggregate as usize {
            Ok(Self::Aggregate)
        } else if value == Self::String as usize {
            Ok(Self::String)
        } else if value == Self::CString as usize {
            Ok(Self::CString)
        } else if value == Self::CeBinop as usize {
            Ok(Self::CeBinop)
        } else if value == Self::CeCast as usize {
            Ok(Self::CeCast)
        } else if value == Self::CeGep as usize {
            Ok(Self::CeGep)
        } else if value == Self::CeSelect as usize {
            Ok(Self::CeSelect)
        } else if value == Self::CeExtractElt as usize {
            Ok(Self::CeExtractElt)
        } else if value == Self::CeInsertElt as usize {
            Ok(Self::CeInsertElt)
        } else if value == Self::CeShuffleVec as usize {
            Ok(Self::CeShuffleVec)
        } else if value == Self::CeCmp as usize {
            Ok(Self::CeCmp)
        } else if value == Self::CeShufVecEx as usize {
            Ok(Self::CeShufVecEx)
        } else if value == Self::CeInboundsGep as usize {
            Ok(Self::CeInboundsGep)
        } else if value == Self::Blockaddress as usize {
            Ok(Self::Blockaddress)
        } else if value == Self::Data as usize {
            Ok(Self::Data)
        } else if value == Self::CeGepWithInrangeIndex as usize {
            Ok(Self::CeGepWithInrangeIndex)
        } else if value == Self::CeUnop as usize {
            Ok(Self::CeUnop)
        } else if value == Self::Poison as usize {
            Ok(Self::Poison)
        } else if value == Self::DSOLocalEquivalent as usize {
            Ok(Self::DSOLocalEquivalent)
        } else if value == Self::NoCfiValue as usize {
            Ok(Self::NoCfiValue)
        } else if value == Self::Inlineasm as usize {
            Ok(Self::Inlineasm)
        } else {
            let error = error::ParserError::InvalidConstantCode { code: value };
            log::error!("{}", error);
            return Err(error);
        }
    }
}
