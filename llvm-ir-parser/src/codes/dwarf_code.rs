use std::fmt::Display;

use crate::error;

/// DWARF Language Codes.
///
/// See [`Dwarf.def`](https://github.com/llvm-mirror/llvm/blob/2c4ca6832fa6b306ee6a7010bfb80a3f2596f824/include/llvm/BinaryFormat/Dwarf.def#L656)
#[derive(Debug, Clone, PartialEq)]
pub enum Language {
    C89 = 0x0001,
    C = 0x0002,
    Ada83 = 0x0003,
    CPlusPlus = 0x0004,
    Cobol74 = 0x0005,
    Cobol85 = 0x0006,
    Fortran77 = 0x0007,
    Fortran90 = 0x0008,
    Pascal83 = 0x0009,
    Modula2 = 0x000a,
    Java = 0x000b,
    C99 = 0x000c,
    Ada95 = 0x000d,
    Fortran95 = 0x000e,
    PLI = 0x000f,
    ObjC = 0x0010,
    ObjCPulsPlus = 0x0011,
    UPC = 0x0012,
    D = 0x0013,
    Python = 0x0014,
    OpenCL = 0x0015,
    Go = 0x0016,
    Modula3 = 0x0017,
    Haskell = 0x0018,
    CPlusPlus03 = 0x0019,
    CPlusPlus11 = 0x001a,
    OCaml = 0x001b,
    Rust = 0x001c,
    C11 = 0x001d,
    Swift = 0x001e,
    Julia = 0x001f,
    Dylan = 0x0020,
    CPlusPlus14 = 0x0021,
    Fortran03 = 0x0022,
    Fortran08 = 0x0023,
    RenderScript = 0x0024,
    BLISS = 0x0025,
    MipsAssembler = 0x8001,
    GoogleRenderScript = 0x8e57,
    BorlandDelphi = 0xb000,
}

impl Display for Language {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Language::C89 => write!(f, "DW_LANG_C89"),
            Language::C => write!(f, "DW_LANG_C"),
            Language::Ada83 => write!(f, "DW_LANG_Ada83"),
            Language::CPlusPlus => write!(f, "DW_LANG_C_plus_plus"),
            Language::Cobol74 => write!(f, "DW_LANG_Cobol74"),
            Language::Cobol85 => write!(f, "DW_LANG_Cobol85"),
            Language::Fortran77 => write!(f, "DW_LANG_Fortran77"),
            Language::Fortran90 => write!(f, "DW_LANG_Fortran90"),
            Language::Pascal83 => write!(f, "DW_LANG_Pascal83"),
            Language::Modula2 => write!(f, "DW_LANG_Modula2"),
            Language::Java => write!(f, "DW_LANG_Java"),
            Language::C99 => write!(f, "DW_LANG_C99"),
            Language::Ada95 => write!(f, "DW_LANG_Ada95"),
            Language::Fortran95 => write!(f, "DW_LANG_Fortran95"),
            Language::PLI => write!(f, "DW_LANG_PLI"),
            Language::ObjC => write!(f, "DW_LANG_ObjC"),
            Language::ObjCPulsPlus => write!(f, "DW_LANG_ObjC_plus_plus"),
            Language::UPC => write!(f, "DW_LANG_UPC"),
            Language::D => write!(f, "DW_LANG_D"),
            Language::Python => write!(f, "DW_LANG_Python"),
            Language::OpenCL => write!(f, "DW_LANG_OpenCL"),
            Language::Go => write!(f, "DW_LANG_Go"),
            Language::Modula3 => write!(f, "DW_LANG_Modula3"),
            Language::Haskell => write!(f, "DW_LANG_Haskell"),
            Language::CPlusPlus03 => write!(f, "DW_LANG_C_plus_plus_03"),
            Language::CPlusPlus11 => write!(f, "DW_LANG_C_plus_plus_11"),
            Language::OCaml => write!(f, "DW_LANG_OCaml"),
            Language::Rust => write!(f, "DW_LANG_Rust"),
            Language::C11 => write!(f, "DW_LANG_C11"),
            Language::Swift => write!(f, "DW_LANG_Swift"),
            Language::Julia => write!(f, "DW_LANG_Julia"),
            Language::Dylan => write!(f, "DW_LANG_Dylan"),
            Language::CPlusPlus14 => write!(f, "DW_LANG_C_plus_plus_14"),
            Language::Fortran03 => write!(f, "DW_LANG_Fortran03"),
            Language::Fortran08 => write!(f, "DW_LANG_Fortran08"),
            Language::RenderScript => write!(f, "DW_LANG_RenderScript"),
            Language::BLISS => write!(f, "DW_LANG_BLISS"),
            Language::MipsAssembler => write!(f, "DW_LANG_Mips_Assembler"),
            Language::GoogleRenderScript => write!(f, "DW_LANG_GOOGLE_RenderScript"),
            Language::BorlandDelphi => write!(f, "DW_LANG_BORLAND_Delphi"),
        }
    }
}

impl TryFrom<usize> for Language {
    type Error = error::JitError;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        if value == Self::C89 as usize {
            return Ok(Self::C89);
        } else if value == Self::C as usize {
            return Ok(Self::C);
        } else if value == Self::Ada83 as usize {
            return Ok(Self::Ada83);
        } else if value == Self::CPlusPlus as usize {
            return Ok(Self::CPlusPlus);
        } else if value == Self::Cobol74 as usize {
            return Ok(Self::Cobol74);
        } else if value == Self::Cobol85 as usize {
            return Ok(Self::Cobol85);
        } else if value == Self::Fortran77 as usize {
            return Ok(Self::Fortran77);
        } else if value == Self::Fortran90 as usize {
            return Ok(Self::Fortran90);
        } else if value == Self::Pascal83 as usize {
            return Ok(Self::Pascal83);
        } else if value == Self::Modula2 as usize {
            return Ok(Self::Modula2);
        } else if value == Self::Java as usize {
            return Ok(Self::Java);
        } else if value == Self::C99 as usize {
            return Ok(Self::C99);
        } else if value == Self::Ada95 as usize {
            return Ok(Self::Ada95);
        } else if value == Self::Fortran95 as usize {
            return Ok(Self::Fortran95);
        } else if value == Self::PLI as usize {
            return Ok(Self::PLI);
        } else if value == Self::ObjC as usize {
            return Ok(Self::ObjC);
        } else if value == Self::ObjCPulsPlus as usize {
            return Ok(Self::ObjCPulsPlus);
        } else if value == Self::UPC as usize {
            return Ok(Self::UPC);
        } else if value == Self::D as usize {
            return Ok(Self::D);
        } else if value == Self::Python as usize {
            return Ok(Self::Python);
        } else if value == Self::OpenCL as usize {
            return Ok(Self::OpenCL);
        } else if value == Self::Go as usize {
            return Ok(Self::Go);
        } else if value == Self::Modula3 as usize {
            return Ok(Self::Modula3);
        } else if value == Self::Haskell as usize {
            return Ok(Self::Haskell);
        } else if value == Self::CPlusPlus03 as usize {
            return Ok(Self::CPlusPlus03);
        } else if value == Self::CPlusPlus11 as usize {
            return Ok(Self::CPlusPlus11);
        } else if value == Self::OCaml as usize {
            return Ok(Self::OCaml);
        } else if value == Self::Rust as usize {
            return Ok(Self::Rust);
        } else if value == Self::C11 as usize {
            return Ok(Self::C11);
        } else if value == Self::Swift as usize {
            return Ok(Self::Swift);
        } else if value == Self::Julia as usize {
            return Ok(Self::Julia);
        } else if value == Self::Dylan as usize {
            return Ok(Self::Dylan);
        } else if value == Self::CPlusPlus14 as usize {
            return Ok(Self::CPlusPlus14);
        } else if value == Self::Fortran03 as usize {
            return Ok(Self::Fortran03);
        } else if value == Self::Fortran08 as usize {
            return Ok(Self::Fortran08);
        } else if value == Self::RenderScript as usize {
            return Ok(Self::RenderScript);
        } else if value == Self::BLISS as usize {
            return Ok(Self::BLISS);
        } else if value == Self::MipsAssembler as usize {
            return Ok(Self::MipsAssembler);
        } else if value == Self::GoogleRenderScript as usize {
            return Ok(Self::GoogleRenderScript);
        } else if value == Self::BorlandDelphi as usize {
            return Ok(Self::BorlandDelphi);
        } else {
            let error = error::JitError::InvalidDwarfLanguageCode { code: value };
            log::error!("{}", error);
            return Err(error);
        }
    }
}

/// DWARF attribute type codes.
///
/// See [`Dwarf.def`](https://github.com/llvm-mirror/llvm/blob/2c4ca6832fa6b306ee6a7010bfb80a3f2596f824/include/llvm/BinaryFormat/Dwarf.def#L702).
#[derive(Debug, Clone, PartialEq)]
pub enum AttributeType {
    Address = 0x01,
    Boolean = 0x02,
    ComplexFloat = 0x03,
    Float = 0x04,
    Signed = 0x05,
    SignedChar = 0x06,
    Unsigned = 0x07,
    UnsignedChar = 0x08,
    ImaginaryFloat = 0x09,
    PackedDecimal = 0x0a,
    NumericString = 0x0b,
    Edited = 0x0c,
    SignedFixed = 0x0d,
    UnsignedFixed = 0x0e,
    DecimalFloat = 0x0f,
    Utf = 0x10,
    Ucs = 0x11,
    Ascii = 0x12,
}

impl Display for AttributeType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AttributeType::Address => write!(f, "DW_ATE_address"),
            AttributeType::Boolean => write!(f, "DW_ATE_boolean"),
            AttributeType::ComplexFloat => write!(f, "DW_ATE_complex_float"),
            AttributeType::Float => write!(f, "DW_ATE_flaot"),
            AttributeType::Signed => write!(f, "DW_ATE_signed"),
            AttributeType::SignedChar => write!(f, "DW_ATE_signed_char"),
            AttributeType::Unsigned => write!(f, "DW_ATE_unsigned"),
            AttributeType::UnsignedChar => write!(f, "DW_ATE_unsigned_char"),
            AttributeType::ImaginaryFloat => write!(f, "DW_ATE_imaginary_float"),
            AttributeType::PackedDecimal => write!(f, "DW_ATE_packed_decimal"),
            AttributeType::NumericString => write!(f, "DW_ATE_numeric_string"),
            AttributeType::Edited => write!(f, "DW_ATE_edited"),
            AttributeType::SignedFixed => write!(f, "DW_ATE_signed_fixed"),
            AttributeType::UnsignedFixed => write!(f, "DW_ATE_unsigned_fixed"),
            AttributeType::DecimalFloat => write!(f, "DW_ATE_decimal_float"),
            AttributeType::Utf => write!(f, "DW_ATE_UTF"),
            AttributeType::Ucs => write!(f, "DW_ATE_UCS"),
            AttributeType::Ascii => write!(f, "DW_ATE_ASCII"),
        }
    }
}

impl TryFrom<usize> for AttributeType {
    type Error = error::JitError;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        if value == Self::Address as usize {
            return Ok(Self::Address);
        } else if value == Self::Boolean as usize {
            return Ok(Self::Boolean);
        } else if value == Self::ComplexFloat as usize {
            return Ok(Self::ComplexFloat);
        } else if value == Self::Float as usize {
            return Ok(Self::Float);
        } else if value == Self::Signed as usize {
            return Ok(Self::Signed);
        } else if value == Self::SignedChar as usize {
            return Ok(Self::SignedChar);
        } else if value == Self::Unsigned as usize {
            return Ok(Self::Unsigned);
        } else if value == Self::UnsignedChar as usize {
            return Ok(Self::UnsignedChar);
        } else if value == Self::ImaginaryFloat as usize {
            return Ok(Self::ImaginaryFloat);
        } else if value == Self::PackedDecimal as usize {
            return Ok(Self::PackedDecimal);
        } else if value == Self::NumericString as usize {
            return Ok(Self::NumericString);
        } else if value == Self::Edited as usize {
            return Ok(Self::Edited);
        } else if value == Self::SignedFixed as usize {
            return Ok(Self::SignedFixed);
        } else if value == Self::UnsignedFixed as usize {
            return Ok(Self::UnsignedFixed);
        } else if value == Self::DecimalFloat as usize {
            return Ok(Self::DecimalFloat);
        } else if value == Self::Utf as usize {
            return Ok(Self::Utf);
        } else if value == Self::Ucs as usize {
            return Ok(Self::Ucs);
        } else if value == Self::Ascii as usize {
            return Ok(Self::Ascii);
        } else {
            return Err(error::JitError::InvalidDwarfAttributeCode { code: value });
        }
    }
}
