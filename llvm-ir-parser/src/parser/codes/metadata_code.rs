//! Metadata entry codes.

use crate::error;
use core::convert::TryFrom;
use core::fmt::Display;

/// Metadata entry codes.
#[derive(Debug, PartialEq)]
pub enum MetadataCode {
    /// Metadata value.
    Value = 2,
    /// Metadata node (composition of several metadata values).
    Node = 3,
    /// Metadata name.
    Name = 4,
    /// Non-uniqued metadata node (composition of several metadata values).
    DistinctNode = 5,
    /// Metadata kind.
    Kind = 6,
    /// Metadata describing locations.
    Location = 7,
    /// Named metadata node (composition of several metadata values).
    NamedNode = 10,
    /// Metadata describing attachments.
    Attachment = 11,
    /// Metadata describing generic debugging information.
    GenericDebug = 12,
    /// Metadata describing a sub-range.
    Subrange = 13,
    /// Metadata describing enumerators.
    Enumerator = 14,
    /// Metadata describing basic types.
    BasicType = 15,
    /// Metadata describing files.
    File = 16,
    /// Metadata describing derived types.
    DerivedType = 17,
    /// Metadata describing composite types.
    CompositeType = 18,
    /// Metadata describing subroutine types.
    SubroutineType = 19,
    /// Metadata describing compilation units.
    CompileUnit = 20,
    /// Metadata describing subprogram.
    Subprogram = 21,
    /// Metadata describing lexical blocks.
    LexicalBlock = 22,
    /// Metadata describing lexical block files.
    LexicalBlockFile = 23,
    /// Metadata describing namespaces.
    Namespace = 24,
    /// Metadata describing template types.
    TemplateType = 25,
    /// Metadata describing template values.
    TemplateValue = 26,
    /// Metadata describing global variables.
    GlobalVar = 27,
    /// Metadata describing local variables.
    LocalVar = 28,
    /// Metadata describing expressions.
    Expression = 29,
    /// Metadata describing object properties.
    ObjcProperty = 30,
    /// Metadata describing imported entries.
    ImportedEntity = 31,
    /// Metadata describing modules.
    Module = 32,
    /// Metadata describing macros.
    Macro = 33,
    /// Metadata describing macro files.
    MacroFile = 34,
    /// Metadata describing strings.
    Strings = 35,
    /// Metadata describing global declaration attachments.
    GlobalDeclAttachment = 36,
    /// Metadata describing global variable expressions.
    GlobalVarExpr = 37,
    /// Metadata describing index offsets.
    IndexOffset = 38,
    /// Metadata describing indices.
    Index = 39,
    /// Metadata describing labels.
    Label = 40,
    /// Metadata describing string types.
    StringType = 41,
    /// Metadata describing common blocks.
    CommonBlock = 44,
    /// Metadata describing generic sub-ranges.
    GenericSubrange = 45,
    /// Metadata describing argument list.
    ArgList = 46,
}

impl Display for MetadataCode {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Value => write!(f, "Value"),
            Self::Node => write!(f, "Node"),
            Self::Name => write!(f, "Name"),
            Self::DistinctNode => write!(f, "DistinctNode"),
            Self::Kind => write!(f, "Kind"),
            Self::Location => write!(f, "Location"),
            Self::NamedNode => write!(f, "NamedNode"),
            Self::Attachment => write!(f, "Attachment"),
            Self::GenericDebug => write!(f, "GenericDebug"),
            Self::Subrange => write!(f, "Subrange"),
            Self::Enumerator => write!(f, "Enumerator"),
            Self::BasicType => write!(f, "BasicType"),
            Self::File => write!(f, "File"),
            Self::DerivedType => write!(f, "DerivedType"),
            Self::CompositeType => write!(f, "CompositeType"),
            Self::SubroutineType => write!(f, "SubroutineType"),
            Self::CompileUnit => write!(f, "CompileUnit"),
            Self::Subprogram => write!(f, "Subprogram"),
            Self::LexicalBlock => write!(f, "LexicalBlock"),
            Self::LexicalBlockFile => write!(f, "LexicalBlockFile"),
            Self::Namespace => write!(f, "Namespace"),
            Self::TemplateType => write!(f, "TemplateType"),
            Self::TemplateValue => write!(f, "TemplateValue"),
            Self::GlobalVar => write!(f, "GlobalVar"),
            Self::LocalVar => write!(f, "LocalVar"),
            Self::Expression => write!(f, "Expression"),
            Self::ObjcProperty => write!(f, "ObjcProperty"),
            Self::ImportedEntity => write!(f, "ImportedEntity"),
            Self::Module => write!(f, "Module"),
            Self::Macro => write!(f, "Macro"),
            Self::MacroFile => write!(f, "MacroFile"),
            Self::Strings => write!(f, "Strings"),
            Self::GlobalDeclAttachment => write!(f, "GlobalDeclAttachment"),
            Self::GlobalVarExpr => write!(f, "GlobalVarExpr"),
            Self::IndexOffset => write!(f, "IndexOffset"),
            Self::Index => write!(f, "Index"),
            Self::Label => write!(f, "Label"),
            Self::StringType => write!(f, "StringType"),
            Self::CommonBlock => write!(f, "CommonBlock"),
            Self::GenericSubrange => write!(f, "GenericSubrange"),
            Self::ArgList => write!(f, "ArgList"),
        }
    }
}

impl TryFrom<usize> for MetadataCode {
    type Error = error::ParserError;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        if value == Self::Value as usize {
            Ok(Self::Value)
        } else if value == Self::Node as usize {
            Ok(Self::Node)
        } else if value == Self::Name as usize {
            Ok(Self::Name)
        } else if value == Self::DistinctNode as usize {
            Ok(Self::DistinctNode)
        } else if value == Self::Kind as usize {
            Ok(Self::Kind)
        } else if value == Self::Location as usize {
            Ok(Self::Location)
        } else if value == Self::NamedNode as usize {
            Ok(Self::NamedNode)
        } else if value == Self::Attachment as usize {
            Ok(Self::Attachment)
        } else if value == Self::GenericDebug as usize {
            Ok(Self::GenericDebug)
        } else if value == Self::Subrange as usize {
            Ok(Self::Subrange)
        } else if value == Self::Enumerator as usize {
            Ok(Self::Enumerator)
        } else if value == Self::BasicType as usize {
            Ok(Self::BasicType)
        } else if value == Self::File as usize {
            Ok(Self::File)
        } else if value == Self::DerivedType as usize {
            Ok(Self::DerivedType)
        } else if value == Self::CompositeType as usize {
            Ok(Self::CompositeType)
        } else if value == Self::SubroutineType as usize {
            Ok(Self::SubroutineType)
        } else if value == Self::CompileUnit as usize {
            Ok(Self::CompileUnit)
        } else if value == Self::Subprogram as usize {
            Ok(Self::Subprogram)
        } else if value == Self::LexicalBlock as usize {
            Ok(Self::LexicalBlock)
        } else if value == Self::LexicalBlockFile as usize {
            Ok(Self::LexicalBlockFile)
        } else if value == Self::Namespace as usize {
            Ok(Self::Namespace)
        } else if value == Self::TemplateType as usize {
            Ok(Self::TemplateType)
        } else if value == Self::TemplateValue as usize {
            Ok(Self::TemplateValue)
        } else if value == Self::GlobalVar as usize {
            Ok(Self::GlobalVar)
        } else if value == Self::LocalVar as usize {
            Ok(Self::LocalVar)
        } else if value == Self::Expression as usize {
            Ok(Self::Expression)
        } else if value == Self::ObjcProperty as usize {
            Ok(Self::ObjcProperty)
        } else if value == Self::ImportedEntity as usize {
            Ok(Self::ImportedEntity)
        } else if value == Self::Module as usize {
            Ok(Self::Module)
        } else if value == Self::Macro as usize {
            Ok(Self::Macro)
        } else if value == Self::MacroFile as usize {
            Ok(Self::MacroFile)
        } else if value == Self::Strings as usize {
            Ok(Self::Strings)
        } else if value == Self::GlobalDeclAttachment as usize {
            Ok(Self::GlobalDeclAttachment)
        } else if value == Self::GlobalVarExpr as usize {
            Ok(Self::GlobalVarExpr)
        } else if value == Self::IndexOffset as usize {
            Ok(Self::IndexOffset)
        } else if value == Self::Index as usize {
            Ok(Self::Index)
        } else if value == Self::Label as usize {
            Ok(Self::Label)
        } else if value == Self::StringType as usize {
            Ok(Self::StringType)
        } else if value == Self::CommonBlock as usize {
            Ok(Self::CommonBlock)
        } else if value == Self::GenericSubrange as usize {
            Ok(Self::GenericSubrange)
        } else if value == Self::ArgList as usize {
            Ok(Self::ArgList)
        } else {
            let error = error::ParserError::InvalidMetadataCode { code: value };
            log::error!("{}", error);
            return Err(error);
        }
    }
}
