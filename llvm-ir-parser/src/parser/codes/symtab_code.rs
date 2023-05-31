#![allow(missing_docs)] /* TODO: A lot of these constant are non-documented by LLVM ... */

//! Symbol table entry codes.

use core::convert::TryFrom;
use core::fmt::Display;

use crate::error;

/// Symbol table entry codes.
#[derive(Debug, PartialEq)]
pub enum SymtabCode {
    /// Blob of data.
    Blob = 1,
}

impl Display for SymtabCode {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "Blob")
    }
}

impl TryFrom<usize> for SymtabCode {
    type Error = error::ParserError;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        if value == Self::Blob as usize {
            Ok(Self::Blob)
        } else {
            let error = error::ParserError::InvalidSymtabCode { code: value };
            log::error!("{}", error);
            return Err(error);
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum ValueSymtabCode {
    Entry = 1,
    BbEntry = 2,
    FnEntry = 3,
    CombinedEntry = 5,
}

impl Display for ValueSymtabCode {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Entry => write!(f, "Entry"),
            Self::BbEntry => write!(f, "BbEntry"),
            Self::FnEntry => write!(f, "FnEntry"),
            Self::CombinedEntry => write!(f, "CombinedEntry"),
        }
    }
}

impl TryFrom<usize> for ValueSymtabCode {
    type Error = error::ParserError;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        if value == Self::Entry as usize {
            Ok(Self::Entry)
        } else if value == Self::BbEntry as usize {
            Ok(Self::BbEntry)
        } else if value == Self::FnEntry as usize {
            Ok(Self::FnEntry)
        } else if value == Self::CombinedEntry as usize {
            Ok(Self::CombinedEntry)
        } else {
            let error = error::ParserError::InvalidSymtabCode { code: value };
            log::error!("{}", error);
            return Err(error);
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum ModulePathSymtabCode {
    Entry = 1,
    Hash = 2,
}

impl Display for ModulePathSymtabCode {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Entry => write!(f, "Entry"),
            Self::Hash => write!(f, "Hash"),
        }
    }
}

impl TryFrom<usize> for ModulePathSymtabCode {
    type Error = error::ParserError;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        if value == Self::Entry as usize {
            Ok(Self::Entry)
        } else if value == Self::Hash as usize {
            Ok(Self::Hash)
        } else {
            let error = error::ParserError::InvalidSymtabCode { code: value };
            log::error!("{}", error);
            return Err(error);
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum GlobalValueSummarySymtabCode {
    PerModule = 1,
    PerModuleProfile = 2,
    PerModuleGlobalVarInitRefs = 3,
    Combined = 4,
    CombinedProfile = 5,
    CombinedGlobalVarInitRefs = 6,
    Alias = 7,
    CombinedAlias = 8,
    CombinedOriginalName = 9,
    Version = 10,
    TypeTests = 11,
    TypeTestAssumeVCalls = 12,
    TypeCheckedLoadVCalls = 13,
    TypeTestAssumeConstVCall = 14,
    TypeCheckedLoadConstVCall = 15,
    ValueGuid = 16,
    CfiFunctionDefs = 17,
    CfiFunctionDecls = 18,
    PermoduleRelbf = 19,
    Flags = 20,
    TypeId = 21,
    TypeIdMetadata = 22,
    PermoduleVTableGlobalVarInitRefs = 23,
    BlockCount = 24,
    ParamAccess = 25,
}

impl Display for GlobalValueSummarySymtabCode {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::PerModule => write!(f, "PerModule"),
            Self::PerModuleProfile => write!(f, "PerModuleProfile"),
            Self::PerModuleGlobalVarInitRefs => write!(f, "PerModuleGlobalVarInitRefs"),
            Self::Combined => write!(f, "Combined"),
            Self::CombinedProfile => write!(f, "CombinedProfile"),
            Self::CombinedGlobalVarInitRefs => write!(f, "CombinedGlobalVarInitRefs"),
            Self::Alias => write!(f, "Alias"),
            Self::CombinedAlias => write!(f, "CombinedAlias"),
            Self::CombinedOriginalName => write!(f, "CombinedOriginalName"),
            Self::Version => write!(f, "Version"),
            Self::TypeTests => write!(f, "TypeTests"),
            Self::TypeTestAssumeVCalls => write!(f, "TypeTestAssumeVCalls"),
            Self::TypeCheckedLoadVCalls => write!(f, "TypeCheckedLoadVCalls"),
            Self::TypeTestAssumeConstVCall => write!(f, "TypeTestAssumeConstVCall"),
            Self::TypeCheckedLoadConstVCall => write!(f, "TypeCheckedLoadConstVCall"),
            Self::ValueGuid => write!(f, "ValueGuid"),
            Self::CfiFunctionDefs => write!(f, "CfiFunctionDefs"),
            Self::CfiFunctionDecls => write!(f, "CfiFunctionDecls"),
            Self::PermoduleRelbf => write!(f, "PermoduleRelbf"),
            Self::Flags => write!(f, "Flags"),
            Self::TypeId => write!(f, "TypeId"),
            Self::TypeIdMetadata => write!(f, "TypeIdMetadata"),
            Self::PermoduleVTableGlobalVarInitRefs => write!(f, "PermoduleVTableGlobalVarInitRefs"),
            Self::BlockCount => write!(f, "BlockCount"),
            Self::ParamAccess => write!(f, "ParamAccess"),
        }
    }
}

impl TryFrom<usize> for GlobalValueSummarySymtabCode {
    type Error = error::ParserError;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        if value == Self::PerModule as usize {
            Ok(Self::PerModule)
        } else if value == Self::PerModuleProfile as usize {
            Ok(Self::PerModuleProfile)
        } else if value == Self::PerModuleGlobalVarInitRefs as usize {
            Ok(Self::PerModuleGlobalVarInitRefs)
        } else if value == Self::Combined as usize {
            Ok(Self::Combined)
        } else if value == Self::CombinedProfile as usize {
            Ok(Self::CombinedProfile)
        } else if value == Self::CombinedGlobalVarInitRefs as usize {
            Ok(Self::CombinedGlobalVarInitRefs)
        } else if value == Self::Alias as usize {
            Ok(Self::Alias)
        } else if value == Self::CombinedAlias as usize {
            Ok(Self::CombinedAlias)
        } else if value == Self::CombinedOriginalName as usize {
            Ok(Self::CombinedOriginalName)
        } else if value == Self::Version as usize {
            Ok(Self::Version)
        } else if value == Self::TypeTests as usize {
            Ok(Self::TypeTests)
        } else if value == Self::TypeTestAssumeVCalls as usize {
            Ok(Self::TypeTestAssumeVCalls)
        } else if value == Self::TypeCheckedLoadVCalls as usize {
            Ok(Self::TypeCheckedLoadVCalls)
        } else if value == Self::TypeTestAssumeConstVCall as usize {
            Ok(Self::TypeTestAssumeConstVCall)
        } else if value == Self::TypeCheckedLoadConstVCall as usize {
            Ok(Self::TypeCheckedLoadConstVCall)
        } else if value == Self::ValueGuid as usize {
            Ok(Self::ValueGuid)
        } else if value == Self::CfiFunctionDefs as usize {
            Ok(Self::CfiFunctionDefs)
        } else if value == Self::CfiFunctionDecls as usize {
            Ok(Self::CfiFunctionDecls)
        } else if value == Self::PermoduleRelbf as usize {
            Ok(Self::PermoduleRelbf)
        } else if value == Self::Flags as usize {
            Ok(Self::Flags)
        } else if value == Self::TypeId as usize {
            Ok(Self::TypeId)
        } else if value == Self::TypeIdMetadata as usize {
            Ok(Self::TypeIdMetadata)
        } else if value == Self::PermoduleVTableGlobalVarInitRefs as usize {
            Ok(Self::PermoduleVTableGlobalVarInitRefs)
        } else if value == Self::BlockCount as usize {
            Ok(Self::BlockCount)
        } else if value == Self::ParamAccess as usize {
            Ok(Self::ParamAccess)
        } else {
            let error = error::ParserError::InvalidSymtabCode { code: value };
            log::error!("{}", error);
            return Err(error);
        }
    }
}
