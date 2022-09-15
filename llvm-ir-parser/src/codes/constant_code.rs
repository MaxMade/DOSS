use crate::error;
use std::convert::TryFrom;
use std::fmt::Display;

#[derive(Debug, PartialEq)]
pub enum ConstantCode {
    Settype = 1,
    Null = 2,
    Undef = 3,
    Integer = 4,
    WideInteger = 5,
    Float = 6,
    Aggregate = 7,
    String = 8,
    CString = 9,
    CeBinop = 10,
    CeCast = 11,
    CeGep = 12,
    CeSelect = 13,
    CeExtractElt = 14,
    CeInsertElt = 15,
    CeShuffleVec = 16,
    CeCmp = 17,
    CeShufVecEx = 19,
    CeInboundsGep = 20,
    Blockaddress = 21,
    Data = 22,
    CeGepWithInrangeIndex = 24,
    CeUnop = 25,
    Poison = 26,
    DSOLocalEquivalent = 27,
    NoCfiValue = 29,
    Inlineasm = 30,
}

impl Display for ConstantCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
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
    type Error = error::JitError;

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
            let error = error::JitError::InvalidConstantCode { code: value };
            log::error!("{}", error);
            return Err(error);
        }
    }
}
