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
    GlobalValSummaryBlock = 20,
    OperandBundleTags = 21,
    MetadataKind = 22,
    Strtab = 23,
    FullLTOGlobalValSummary = 24,
    Symtab = 25,
    SyncScopeNames = 26,
    Unknown,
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
            Self::GlobalValSummaryBlock => write!(f, "GlobalValSummaryBlock Block ID"),
            Self::OperandBundleTags => write!(f, "OperandBundleTags Block ID"),
            Self::MetadataKind => write!(f, "MetadataKind Block ID"),
            Self::Strtab => write!(f, "Strtab Block ID"),
            Self::FullLTOGlobalValSummary => write!(f, "FullLTOGlobalValSummary Block ID"),
            Self::Symtab => write!(f, "Symtab Block ID"),
            Self::SyncScopeNames => write!(f, "SyncScopeNames Block ID"),
            Self::Unknown => write!(f, "Unknown Block ID"),
        }
    }
}

impl From<usize> for BlockID {
    fn from(value: usize) -> Self {
        if value == Self::BlockInfo as usize {
            Self::BlockInfo
        } else if value == Self::Module as usize {
            Self::Module
        } else if value == Self::ParamAttr as usize {
            Self::ParamAttr
        } else if value == Self::ParamAttrGroup as usize {
            Self::ParamAttrGroup
        } else if value == Self::Constants as usize {
            Self::Constants
        } else if value == Self::Function as usize {
            Self::Function
        } else if value == Self::Identification as usize {
            Self::Identification
        } else if value == Self::ValueSymtab as usize {
            Self::ValueSymtab
        } else if value == Self::Metadata as usize {
            Self::Metadata
        } else if value == Self::MetadataAttachmentID as usize {
            Self::MetadataAttachmentID
        } else if value == Self::Type as usize {
            Self::Type
        } else if value == Self::Uselist as usize {
            Self::Uselist
        } else if value == Self::ModuleStrtab as usize {
            Self::ModuleStrtab
        } else if value == Self::GlobalValSummaryBlock as usize {
            Self::GlobalValSummaryBlock
        } else if value == Self::OperandBundleTags as usize {
            Self::OperandBundleTags
        } else if value == Self::MetadataKind as usize {
            Self::MetadataKind
        } else if value == Self::Strtab as usize {
            Self::Strtab
        } else if value == Self::FullLTOGlobalValSummary as usize {
            Self::FullLTOGlobalValSummary
        } else if value == Self::Symtab as usize {
            Self::Symtab
        } else if value == Self::SyncScopeNames as usize {
            Self::SyncScopeNames
        } else {
            Self::Unknown
        }
    }
}
