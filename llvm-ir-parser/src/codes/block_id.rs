use crate::error;
use std::convert::TryFrom;
use std::fmt::Display;

#[derive(Debug, Clone, Copy, Eq, Hash, PartialEq)]
pub enum BlockID {
    BlockInfo = 0,
    Module = 8,
    ParamAttr = 9,
    ParamAttrGroup = 10,
    Constants = 11,
    Function = 12,
    Identification = 13,
    ValueSymtab = 14,
    Metadata = 15,
    MetadataAttachmentID = 16,
    Type = 17,
    Uselist = 18,
    ModuleStrtab = 19,
    OperandBundleTags = 20,
    MetadataKind = 21,
    Strtab = 22,
    FullLTOGlobalValSummary = 23,
    Symtab = 24,
    SyncScopeNames = 25,
}

impl Display for BlockID {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BlockInfo => write!(f, "Block Info ID"),
            Self::Module => write!(f, "Module Block ID"),
            Self::ParamAttr => write!(f, "ParamAttr Block ID"),
            Self::ParamAttrGroup => write!(f, "ParamAttrGroup Block ID"),
            Self::Constants => write!(f, "Constants Block ID"),
            Self::Function => write!(f, "Function Block ID"),
            Self::Identification => write!(f, "Identification Block ID"),
            Self::ValueSymtab => write!(f, "ValueSymtab Block ID"),
            Self::Metadata => write!(f, "Metadata Block ID"),
            Self::MetadataAttachmentID => write!(f, "MetadataAttachmentID Block ID"),
            Self::Type => write!(f, "Type Block ID"),
            Self::Uselist => write!(f, "Uselist Block ID"),
            Self::ModuleStrtab => write!(f, "ModuleStrtab Block ID"),
            Self::OperandBundleTags => write!(f, "OperandBundleTags Block ID"),
            Self::MetadataKind => write!(f, "MetadataKind Block ID"),
            Self::Strtab => write!(f, "Strtab Block ID"),
            Self::FullLTOGlobalValSummary => write!(f, "FullLTOGlobalValSummary Block ID"),
            Self::Symtab => write!(f, "Symtab Block ID"),
            Self::SyncScopeNames => write!(f, "SyncScopeNames Block ID"),
        }
    }
}

impl TryFrom<usize> for BlockID {
    type Error = error::JitError;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        if value == Self::BlockInfo as usize {
            Ok(Self::BlockInfo)
        } else if value == Self::Module as usize {
            Ok(Self::Module)
        } else if value == Self::ParamAttr as usize {
            Ok(Self::ParamAttr)
        } else if value == Self::ParamAttrGroup as usize {
            Ok(Self::ParamAttrGroup)
        } else if value == Self::Constants as usize {
            Ok(Self::Constants)
        } else if value == Self::Function as usize {
            Ok(Self::Function)
        } else if value == Self::Identification as usize {
            Ok(Self::Identification)
        } else if value == Self::ValueSymtab as usize {
            Ok(Self::ValueSymtab)
        } else if value == Self::Metadata as usize {
            Ok(Self::Metadata)
        } else if value == Self::MetadataAttachmentID as usize {
            Ok(Self::MetadataAttachmentID)
        } else if value == Self::Type as usize {
            Ok(Self::Type)
        } else if value == Self::Uselist as usize {
            Ok(Self::Uselist)
        } else if value == Self::ModuleStrtab as usize {
            Ok(Self::ModuleStrtab)
        } else if value == Self::OperandBundleTags as usize {
            Ok(Self::OperandBundleTags)
        } else if value == Self::MetadataKind as usize {
            Ok(Self::MetadataKind)
        } else if value == Self::Strtab as usize {
            Ok(Self::Strtab)
        } else if value == Self::FullLTOGlobalValSummary as usize {
            Ok(Self::FullLTOGlobalValSummary)
        } else if value == Self::Symtab as usize {
            Ok(Self::Symtab)
        } else if value == Self::SyncScopeNames as usize {
            Ok(Self::SyncScopeNames)
        } else {
            let error = error::JitError::InvalidBlockID { id: value };
            log::error!("{}", error);
            return Err(error);
        }
    }
}
