use core::convert::TryFrom;
use core::fmt::Display;

use crate::error;

/// Module Block Codes.
///
/// The `module` block is the top-level block for the LLVM bitcode file, which contains information
/// about the module itself.
///
/// See [MODULE_BLOCK Contents](https://www.llvm.org/docs/BitCodeFormat.html#module-block-contents).
#[derive(Debug, PartialEq)]
pub enum ModuleCode {
    /// This record contains a single value indicating the format version.
    Version = 1,
    /// This record contains a variable number of values representing the bytes of the *target triple* specification string.
    Triple = 2,
    /// This record contains a variable number of values representing the bytes of the *target datalayout* specification string.
    DataLayout = 3,
    /// This record contains a variable number of values representing the bytes of *module assembly* strings, with individual assembly blocks separated by the '\n' characters.
    Asm = 4,
    /// This record contains a variable number of values representing the bytes of a single *section name* string.
    SectionName = 5,
    /// This record contains a variable number of values representing the bytes of a single dependent library name string, one of the libraries mentioned in a deplibs declaration.
    Deplib = 6,
    /// The `GLOBALVAR` record marks the declaration or definition of a global variable. See
    /// [GlobalVariable](crate::bitcode::blocks::global_variable::GlobalVariable).
    GlobalVar = 7,
    /// The `GLOBALVAR` record marks the declaration or definition of a function. See
    /// [Function](crate::bitcode::blocks::function::Function).
    Function = 8,
    /// This record contains a variable number of values representing the bytes of a single garbage collector name string.
    GCName = 11,
    // TODO: Add documentation for ModuleCode::Comdat.
    Comdat = 12,
    // TODO: Add documentation for ModuleCode::VSTOffset.
    VSTOffset = 13,
    /// The `Alias` marks the definition of an alias.
    Alias = 14,
    /// This record contains a variable number of values representing the bytes of the source file name string.
    SourceFilename = 16,
    // TODO: Add documentation for ModuleCode::Hash.
    Hash = 17,
    // TODO: Add documentation for ModuleCode::IFunc.
    IFunc = 18,
}

impl Display for ModuleCode {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Version => write!(f, "Version"),
            Self::Triple => write!(f, "Triple"),
            Self::DataLayout => write!(f, "DataLayout"),
            Self::Asm => write!(f, "Asm"),
            Self::SectionName => write!(f, "SectionName"),
            Self::Deplib => write!(f, "Deplib"),
            Self::GlobalVar => write!(f, "GlobalVar"),
            Self::Function => write!(f, "Function"),
            Self::GCName => write!(f, "Gcname"),
            Self::Comdat => write!(f, "Comdat"),
            Self::VSTOffset => write!(f, "VSTOffset"),
            Self::Alias => write!(f, "Alias"),
            Self::SourceFilename => write!(f, "SourceFilename"),
            Self::Hash => write!(f, "Hash"),
            Self::IFunc => write!(f, "IFunc"),
        }
    }
}

impl TryFrom<usize> for ModuleCode {
    type Error = error::ParserError;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        if value == Self::Version as usize {
            Ok(Self::Version)
        } else if value == Self::Triple as usize {
            Ok(Self::Triple)
        } else if value == Self::DataLayout as usize {
            Ok(Self::DataLayout)
        } else if value == Self::Asm as usize {
            Ok(Self::Asm)
        } else if value == Self::SectionName as usize {
            Ok(Self::SectionName)
        } else if value == Self::Deplib as usize {
            Ok(Self::Deplib)
        } else if value == Self::GlobalVar as usize {
            Ok(Self::GlobalVar)
        } else if value == Self::Function as usize {
            Ok(Self::Function)
        } else if value == Self::GCName as usize {
            Ok(Self::GCName)
        } else if value == Self::Comdat as usize {
            Ok(Self::Comdat)
        } else if value == Self::VSTOffset as usize {
            Ok(Self::VSTOffset)
        } else if value == Self::Alias as usize {
            Ok(Self::Alias)
        } else if value == Self::SourceFilename as usize {
            Ok(Self::SourceFilename)
        } else if value == Self::Hash as usize {
            Ok(Self::Hash)
        } else if value == Self::IFunc as usize {
            Ok(Self::IFunc)
        } else {
            let error = error::ParserError::InvalidModuleCode { code: value };
            log::error!("{}", error);
            return Err(error);
        }
    }
}
