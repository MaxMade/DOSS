use std::convert::TryFrom;
use std::fmt::Display;

use crate::error;

#[derive(Debug, PartialEq)]
pub enum ModuleCode {
    Version = 1,
    Triple = 2,
    DataLayout = 3,
    Asm = 4,
    SectionName = 5,
    Deplib = 6,
    GlobalVar = 7,
    Function = 8,
    Gcname = 11,
    Comdat = 12,
    VSTOffset = 13,
    Alias = 14,
    SourceFilename = 16,
    Hash = 17,
    IFunc = 18,
}

impl Display for ModuleCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Version => write!(f, "Version"),
            Self::Triple => write!(f, "Triple"),
            Self::DataLayout => write!(f, "DataLayout"),
            Self::Asm => write!(f, "Asm"),
            Self::SectionName => write!(f, "SectionName"),
            Self::Deplib => write!(f, "Deplib"),
            Self::GlobalVar => write!(f, "GlobalVar"),
            Self::Function => write!(f, "Function"),
            Self::Gcname => write!(f, "Gcname"),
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
    type Error = error::JitError;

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
        } else if value == Self::Gcname as usize {
            Ok(Self::Gcname)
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
            let error = error::JitError::InvalidModuleCode { code: value };
            log::error!("{}", error);
            return Err(error);
        }
    }
}
