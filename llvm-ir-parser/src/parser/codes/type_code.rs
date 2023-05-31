//! LLVM Types.

use core::convert::TryFrom;
use core::fmt::Display;

use crate::error;

/// LLVM Types
///
/// See [Type System](https://llvm.org/docs/LangRef.html#type-system).
#[derive(Debug, PartialEq)]
pub enum TypeCode {
    /// Pseudo-type indicating number of entries.
    Numentry = 1,
    /// The `void` type does not represent any value and has no size.
    Void = 2,
    /// The `float` type describes a 32-bit floating-point value.
    Float = 3,
    /// The `double` type describes a 64-bit floating-point value.
    Double = 4,
    /// The `label` type represents a code label.
    Label = 5,
    /// The `opaque` type represents a structure types that do not have a body specified.
    Opaque = 6,
    /// The `integer` type describes an arbitrary bit width integer.
    Integer = 7,
    /// The `pointer` type specifies a memory location.
    Pointer = 8,
    /// The `half` type describes a 16-bit floating-point value.
    Half = 10,
    /// The `array` type is a derived type that arranges elements sequentially in memory.
    Array = 11,
    /// The `vector` type is a derived type that arranges elements sequentially in memory which can
    /// be processed in parallel using SIMD instructions.
    Vector = 12,
    /// The `x86_fp80` type describes a 80-bit floating-point value.
    X86FP80 = 13,
    /// The `fp128` type describes a 128-bit floating-point value.
    FP128 = 14,
    /// The `ppc_fp128` type describes a 128-bit floating-point value (two 64-bits).
    PPCFP128 = 15,
    /// The `metadata` represents an embedded metadata.
    Metadata = 16,
    /// The `x86_mmx` type describes a value in a MMX register (of the x86 architecture).
    X86MMX = 17,
    /// The `struct_anon` type describes an unnamed collection of data members together in memory.
    StructAnon = 18,
    /// The `struct_anon` type describes a name for the following `struct_named`/`opaque` entry.
    StructName = 19,
    /// The `struct_named` type describes a named collection of data members together in memory.
    StructNamed = 20,
    /// The `function` type consists of a return type and a list of formal parameter types.
    Function = 21,
    /// Token type.
    Token = 22,
    /// The `bfloat` type describes a 16-bit "brain" floating-point value.
    Bfloat = 23,
    /// The `x86_amx` type describes a value in an AMX tile register (of the x86 architecture).
    X86AMX = 24,
    /// Opaque pointer (`ptr` type).
    OpaquePointer = 25,
}

impl Display for TypeCode {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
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
    type Error = error::ParserError;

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
            let error = error::ParserError::InvalidTypeCode { code: value };
            log::error!("{}", error);
            return Err(error);
        }
    }
}
