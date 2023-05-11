use crate::error;
use core::convert::TryFrom;
use core::fmt::Display;

#[derive(Debug, PartialEq)]
pub enum MetadataCode {
    Value = 2,
    Node = 3,
    Name = 4,
    DistinctNode = 5,
    Kind = 6,
    Location = 7,
    NamedNode = 10,
    Attachment = 11,
    GenericDebug = 12,
    Subrange = 13,
    Enumerator = 14,
    BasicType = 15,
    File = 16,
    DerivedType = 17,
    CompositeType = 18,
    SubroutineType = 19,
    CompileUnit = 20,
    Subprogram = 21,
    LexicalBlock = 22,
    LexicalBlockFile = 23,
    Namespace = 24,
    TemplateType = 25,
    TemplateValue = 26,
    GlobalVar = 27,
    LocalVar = 28,
    Expression = 29,
    ObjcProperty = 30,
    ImportedEntity = 31,
    Module = 32,
    Macro = 33,
    MacroFile = 34,
    Strings = 35,
    GlobalDeclAttachment = 36,
    GlobalVarExpr = 37,
    IndexOffset = 38,
    Index = 39,
    Label = 40,
    StringType = 41,
    CommonBlock = 44,
    GenericSubrange = 45,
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
