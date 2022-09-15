use std::convert::TryFrom;
use std::fmt::Display;

use crate::error;

#[derive(Debug, PartialEq)]
pub enum TypeCode {
    Numentry = 1,
    Void = 2,
    Float = 3,
    Double = 4,
    Label = 5,
    Opaque = 6,
    Integer = 7,
    Pointer = 8,
    Half = 10,
    Array = 11,
    Vector = 12,
    X86FP80 = 13,
    FP128 = 14,
    PPCFP128 = 15,
    Metadata = 16,
    X86MMX = 17,
    StructAnon = 18,
    StructName = 19,
    StructNamed = 20,
    Function = 21,
    Token = 22,
    Bfloat = 23,
    X86AMX = 24,
    OpaquePointer = 25,
}

impl Display for TypeCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Numentry => write!(f, "Numentry Code"),
            Self::Void => write!(f, "Void Code"),
            Self::Float => write!(f, "Float Code"),
            Self::Double => write!(f, "Double Code"),
            Self::Label => write!(f, "Label Code"),
            Self::Opaque => write!(f, "Opaque Code"),
            Self::Integer => write!(f, "Integer Code"),
            Self::Pointer => write!(f, "Pointer Code"),
            Self::Half => write!(f, "Half Code"),
            Self::Array => write!(f, "Array Code"),
            Self::Vector => write!(f, "Vector Code"),
            Self::X86FP80 => write!(f, "X86FP80 Code"),
            Self::FP128 => write!(f, "FP128 Code"),
            Self::PPCFP128 => write!(f, "PPCFP128 Code"),
            Self::Metadata => write!(f, "Metadata Code"),
            Self::X86MMX => write!(f, "X86MMX Code"),
            Self::StructAnon => write!(f, "StructAnon Code"),
            Self::StructName => write!(f, "StructName Code"),
            Self::StructNamed => write!(f, "StructNamed Code"),
            Self::Function => write!(f, "Function Code"),
            Self::Token => write!(f, "Token Code"),
            Self::Bfloat => write!(f, "Bfloat Code"),
            Self::X86AMX => write!(f, "X86AMX Code"),
            Self::OpaquePointer => write!(f, "OpaquePointer Code"),
        }
    }
}

impl TryFrom<usize> for TypeCode {
    type Error = error::JitError;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        if value == Self::Numentry as usize {
            Ok(Self::Numentry)
        } else if value == Self::Void as usize {
            Ok(Self::Void)
        } else if value == Self::Float as usize {
            Ok(Self::Float)
        } else if value == Self::Double as usize {
            Ok(Self::Double)
        } else if value == Self::Label as usize {
            Ok(Self::Label)
        } else if value == Self::Opaque as usize {
            Ok(Self::Opaque)
        } else if value == Self::Integer as usize {
            Ok(Self::Integer)
        } else if value == Self::Pointer as usize {
            Ok(Self::Pointer)
        } else if value == Self::Half as usize {
            Ok(Self::Half)
        } else if value == Self::Array as usize {
            Ok(Self::Array)
        } else if value == Self::Vector as usize {
            Ok(Self::Vector)
        } else if value == Self::X86FP80 as usize {
            Ok(Self::X86FP80)
        } else if value == Self::FP128 as usize {
            Ok(Self::FP128)
        } else if value == Self::PPCFP128 as usize {
            Ok(Self::PPCFP128)
        } else if value == Self::Metadata as usize {
            Ok(Self::Metadata)
        } else if value == Self::X86MMX as usize {
            Ok(Self::X86MMX)
        } else if value == Self::StructAnon as usize {
            Ok(Self::StructAnon)
        } else if value == Self::StructName as usize {
            Ok(Self::StructName)
        } else if value == Self::StructNamed as usize {
            Ok(Self::StructNamed)
        } else if value == Self::Function as usize {
            Ok(Self::Function)
        } else if value == Self::Token as usize {
            Ok(Self::Token)
        } else if value == Self::Bfloat as usize {
            Ok(Self::Bfloat)
        } else if value == Self::X86AMX as usize {
            Ok(Self::X86AMX)
        } else if value == Self::OpaquePointer as usize {
            Ok(Self::OpaquePointer)
        } else {
            let error = error::JitError::InvalidTypeCode { code: value };
            log::error!("{}", error);
            return Err(error);
        }
    }
}
