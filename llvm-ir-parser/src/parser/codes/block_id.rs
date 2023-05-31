//! Block IDs (used by `enter_subblock`)

use core::fmt::Display;

/// Block IDs (used by `enter_subblock`)
///
/// Blocks in a bitstream denote nested regions of the stream, and are identified by a content-specific ID.
/// Nested blocks capture the hierarchical structure of the data encoded in it, and various properties are associated with blocks as the file is parsed.
///
/// See [LLVM IR Blocks](https://www.llvm.org/docs/BitCodeFormat.html#llvm-ir-blocks).
#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum BlockID {
    /// The `BLOCKINFO` block allows the description of metadata for other blocks.
    BlockInfo = 0,
    /// The `Module` block contains the entire module, and describes a variety of per-module information.
    Module = 8,
    /// The `ParamAttr` block numerates the parameter attributes.
    ParamAttr = 9,
    /// The `ParamAttrGroup` block describes the attribute group table.
    ParamAttrGroup = 10,
    /// The `Constants` block describes constants for a module or function.
    Constants = 11,
    /// The `Function` block describes a function body.
    Function = 12,
    /// The `Identification` block describes metadata of the generation process.
    Identification = 13,
    /// The `ValueSymtab` block describes a value symbol table.
    ValueSymtab = 14,
    /// The `Metadata` block describes metadata items.
    Metadata = 15,
    /// The `MetadataAttachment` block describes metadata items.
    MetadataAttachment = 16,
    /// The `Type` block describes all of the types in the module.
    Type = 17,
    #[allow(missing_docs)] // TODO: Add description of `BlockID::Uselist`
    Uselist = 18,
    /// The `ModuleStrtab` contains the string table for `Module` block.
    ModuleStrtab = 19,
    #[allow(missing_docs)] // TODO: Add description of `BlockID::GlobalValSummaryBlock`
    GlobalValSummaryBlock = 20,
    #[allow(missing_docs)] // TODO: Add description of `BlockID::OperandBundleTags`
    OperandBundleTags = 21,
    /// The `MetadataKind` block describes used metadata kinds.
    MetadataKind = 22,
    /// The `Strtab` block contains the bitcode file’s string table.
    Strtab = 23,
    #[allow(missing_docs)] // TODO: Add description of `BlockID::FullLTOGlobalValSummary`
    FullLTOGlobalValSummary = 24,
    /// The `Symtab` describes symbols within this module.
    Symtab = 25,
    #[allow(missing_docs)] // TODO: Add description of `BlockID::SyncScopeNames`
    SyncScopeNames = 26,
    /// Unknown block ID.
    Unknown,
}

impl Display for BlockID {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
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
            Self::MetadataAttachment => write!(f, "MetadataAttachmentID Block ID"),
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
        } else if value == Self::MetadataAttachment as usize {
            Self::MetadataAttachment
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
