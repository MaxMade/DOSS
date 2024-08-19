#![allow(missing_docs)]

//! DWARF Language Codes.

use core::fmt::Display;

use crate::error;

/// DWARF Language Codes.
///
/// See [`Dwarf.def`](https://github.com/llvm-mirror/llvm/blob/2c4ca6832fa6b306ee6a7010bfb80a3f2596f824/include/llvm/BinaryFormat/Dwarf.def#L656)
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Language {
    /// C Programming Language (89 Standard)
    C89 = 0x0001,
    /// C Programming Language
    C = 0x0002,
    /// Ada Language (83 Standard)
    Ada83 = 0x0003,
    /// C++ Language
    CPlusPlus = 0x0004,
    /// Cobol Language (74 Standard)
    Cobol74 = 0x0005,
    /// Cobol Language (85 Standard)
    Cobol85 = 0x0006,
    /// Fortran Language (77 Standard)
    Fortran77 = 0x0007,
    /// Fortran Language (90 Standard)
    Fortran90 = 0x0008,
    /// Pascal Language (83 Standard)
    Pascal83 = 0x0009,
    /// Modula2 Language
    Modula2 = 0x000a,
    /// Java Language
    Java = 0x000b,
    /// C Programming Language (99 Standard)
    C99 = 0x000c,
    /// Ada Language (95)
    Ada95 = 0x000d,
    /// Fortran Language (95 Stanard)
    Fortran95 = 0x000e,
    /// PL/I Language.
    PLI = 0x000f,
    /// Objective C
    ObjC = 0x0010,
    /// Objective C++
    ObjCPulsPlus = 0x0011,
    /// Unified Parallel C
    UPC = 0x0012,
    /// D Programming Language
    D = 0x0013,
    /// Python Programming Language
    Python = 0x0014,
    /// Open CL
    OpenCL = 0x0015,
    /// Go Programming Language
    Go = 0x0016,
    /// Modula3 Programming Language
    Modula3 = 0x0017,
    /// Haskell Programming Language
    Haskell = 0x0018,
    /// C++ Language (03 Standard)
    CPlusPlus03 = 0x0019,
    /// C++ Language (11 Standard)
    CPlusPlus11 = 0x001a,
    /// OCaml
    OCaml = 0x001b,
    /// Rust Programming Language
    Rust = 0x001c,
    /// C Programming Language (11 Standard)
    C11 = 0x001d,
    /// Swift Programming Language
    Swift = 0x001e,
    /// Julia Programming Language
    Julia = 0x001f,
    /// Dylan Programming Language
    Dylan = 0x0020,
    /// C++ Language (14 Standard)
    CPlusPlus14 = 0x0021,
    /// Fortran Language (03 Stanard)
    Fortran03 = 0x0022,
    /// Fortran Language (08 Standard)
    Fortran08 = 0x0023,
    /// RenderScript
    RenderScript = 0x0024,
    /// BLISS
    BLISS = 0x0025,
    /// MIPS Assembler
    MipsAssembler = 0x8001,
    /// Google Render Script
    GoogleRenderScript = 0x8e57,
    /// Borland Delphi
    BorlandDelphi = 0xb000,
}

impl Display for Language {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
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
    type Error = error::ParserError;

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
            let error = error::ParserError::InvalidDwarfLanguageCode { code: value };
            log::error!("{}", error);
            return Err(error);
        }
    }
}

/// DWARF attribute type codes.
///
/// See [`Dwarf.def`](https://github.com/llvm-mirror/llvm/blob/2c4ca6832fa6b306ee6a7010bfb80a3f2596f824/include/llvm/BinaryFormat/Dwarf.def#L702).
#[derive(Debug, Clone, PartialEq, Eq)]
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
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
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
    type Error = error::ParserError;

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
            return Err(error::ParserError::InvalidDwarfAttributeCode { code: value });
        }
    }
}

/// DWARF tag codes.
///
/// See [`Dwarf.def`](https://github.com/llvm-mirror/llvm/blob/2c4ca6832fa6b306ee6a7010bfb80a3f2596f824/include/llvm/BinaryFormat/Dwarf.def#L126).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tag {
    Null = 0x0000,
    ArrayType = 0x0001,
    ClassType = 0x0002,
    EntryPoint = 0x0003,
    EnumerationType = 0x0004,
    FormalParameter = 0x0005,
    ImportedDeclaration = 0x0008,
    Label = 0x000a,
    LexicalBlock = 0x000b,
    Member = 0x000d,
    PointerType = 0x000f,
    ReferenceType = 0x0010,
    CompileUnit = 0x0011,
    StringType = 0x0012,
    StructureType = 0x0013,
    SubroutineType = 0x0015,
    Typedef = 0x0016,
    UnionType = 0x0017,
    UnspecifiedParameters = 0x0018,
    Variant = 0x0019,
    CommonBlock = 0x001a,
    CommonInclusion = 0x001b,
    Inheritance = 0x001c,
    InlinedSubroutine = 0x001d,
    Module = 0x001e,
    PtrToMemberType = 0x001f,
    SetType = 0x0020,
    SubrangeType = 0x0021,
    WithStmt = 0x0022,
    AccessDeclaration = 0x0023,
    BaseType = 0x0024,
    CatchBlock = 0x0025,
    ConstType = 0x0026,
    Constant = 0x0027,
    Enumerator = 0x0028,
    FileType = 0x0029,
    Friend = 0x002a,
    Namelist = 0x002b,
    NamelistItem = 0x002c,
    PackedType = 0x002d,
    Subprogram = 0x002e,
    TemplateTypeParameter = 0x002f,
    TemplateValueParameter = 0x0030,
    ThrownType = 0x0031,
    TryBlock = 0x0032,
    VariantPart = 0x0033,
    Variable = 0x0034,
    VolatileType = 0x0035,
    DwarfProcedure = 0x0036,
    RestrictType = 0x0037,
    InterfaceType = 0x0038,
    Namespace = 0x0039,
    ImportedModule = 0x003a,
    UnspecifiedType = 0x003b,
    PartialUnit = 0x003c,
    ImportedUnit = 0x003d,
    Condition = 0x003f,
    SharedType = 0x0040,
    TypeUnit = 0x0041,
    RvalueReferenceType = 0x0042,
    TemplateAlias = 0x0043,
    CoarrayType = 0x0044,
    GenericSubrange = 0x0045,
    DynamicType = 0x0046,
    AtomicType = 0x0047,
    CallSite = 0x0048,
    CallSiteParameter = 0x0049,
    SkeletonUnit = 0x004a,
    ImmutableType = 0x004b,
    MipsLoop = 0x4081,
    FormatLabel = 0x4101,
    FunctionTemplate = 0x4102,
    ClassTemplate = 0x4103,
    GnuTemplateTemplateParam = 0x4106,
    GnuTemplateParameterPack = 0x4107,
    GnuFormalParameterPack = 0x4108,
    GnuCallSite = 0x4109,
    GnuCallSiteParameter = 0x410a,
    AppleProperty = 0x4200,
    BorlandProperty = 0xb000,
    BorlandDelphiString = 0xb001,
    BorlandDelphiDynamicArray = 0xb002,
    BorlandDelphiSet = 0xb003,
    BorlandDelphiVariant = 0xb004,
}

impl Display for Tag {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Tag::Null => write!(f, "DW_TAG_null"),
            Tag::ArrayType => write!(f, "DW_TAG_array_type"),
            Tag::ClassType => write!(f, "DW_TAG_class_type"),
            Tag::EntryPoint => write!(f, "DW_TAG_entry_point"),
            Tag::EnumerationType => write!(f, "DW_TAG_enumeration_type"),
            Tag::FormalParameter => write!(f, "DW_TAG_formal_parameter"),
            Tag::ImportedDeclaration => write!(f, "DW_TAG_imported_declaration"),
            Tag::Label => write!(f, "DW_TAG_label"),
            Tag::LexicalBlock => write!(f, "DW_TAG_lexical_block"),
            Tag::Member => write!(f, "DW_TAG_member"),
            Tag::PointerType => write!(f, "DW_TAG_pointer_type"),
            Tag::ReferenceType => write!(f, "DW_TAG_reference_type"),
            Tag::CompileUnit => write!(f, "DW_TAG_compile_unit"),
            Tag::StringType => write!(f, "DW_TAG_string_type"),
            Tag::StructureType => write!(f, "DW_TAG_structure_type"),
            Tag::SubroutineType => write!(f, "DW_TAG_subroutine_type"),
            Tag::Typedef => write!(f, "DW_TAG_typedef"),
            Tag::UnionType => write!(f, "DW_TAG_union_type"),
            Tag::UnspecifiedParameters => write!(f, "DW_TAGunspecified_parameters_"),
            Tag::Variant => write!(f, "DW_TAG_variant"),
            Tag::CommonBlock => write!(f, "DW_TAG_common_block"),
            Tag::CommonInclusion => write!(f, "DW_TAG_common_inclusion"),
            Tag::Inheritance => write!(f, "DW_TAG_inheritance"),
            Tag::InlinedSubroutine => write!(f, "DW_TAG_inlined_subroutine"),
            Tag::Module => write!(f, "DW_TAG_module"),
            Tag::PtrToMemberType => write!(f, "DW_TAG_ptr_to_member_type"),
            Tag::SetType => write!(f, "DW_TAG_set_type"),
            Tag::SubrangeType => write!(f, "DW_TAG_subrange_type"),
            Tag::WithStmt => write!(f, "DW_TAG_with_stmt"),
            Tag::AccessDeclaration => write!(f, "DW_TAG_access_declaration"),
            Tag::BaseType => write!(f, "DW_TAG_base_type"),
            Tag::CatchBlock => write!(f, "DW_TAG_catch_block"),
            Tag::ConstType => write!(f, "DW_TAG_const_type"),
            Tag::Constant => write!(f, "DW_TAG_constant"),
            Tag::Enumerator => write!(f, "DW_TAG_enumerator"),
            Tag::FileType => write!(f, "DW_TAG_file_type"),
            Tag::Friend => write!(f, "DW_TAG_friend"),
            Tag::Namelist => write!(f, "DW_TAG_namelist"),
            Tag::NamelistItem => write!(f, "DW_TAG_namelist_item"),
            Tag::PackedType => write!(f, "DW_TAG_packed_type"),
            Tag::Subprogram => write!(f, "DW_TAG_subprogram"),
            Tag::TemplateTypeParameter => write!(f, "DW_TAG_template_type_parameter"),
            Tag::TemplateValueParameter => write!(f, "DW_TAG_template_value_parameter"),
            Tag::ThrownType => write!(f, "DW_TAG_thrown_type"),
            Tag::TryBlock => write!(f, "DW_TAG_try_block"),
            Tag::VariantPart => write!(f, "DW_TAG_variant_part"),
            Tag::Variable => write!(f, "DW_TAG_variable"),
            Tag::VolatileType => write!(f, "DW_TAG_volatile_type"),
            Tag::DwarfProcedure => write!(f, "DW_TAG_dwarf_procedure"),
            Tag::RestrictType => write!(f, "DW_TAG_restrict_type"),
            Tag::InterfaceType => write!(f, "DW_TAG_interface_type"),
            Tag::Namespace => write!(f, "DW_TAG_namespace"),
            Tag::ImportedModule => write!(f, "DW_TAG_imported_module"),
            Tag::UnspecifiedType => write!(f, "DW_TAG_unspecified_type"),
            Tag::PartialUnit => write!(f, "DW_TAG_partial_unit"),
            Tag::ImportedUnit => write!(f, "DW_TAG_imported_unit"),
            Tag::Condition => write!(f, "DW_TAG_condition"),
            Tag::SharedType => write!(f, "DW_TAG_shared_type"),
            Tag::TypeUnit => write!(f, "DW_TAG_type_unit"),
            Tag::RvalueReferenceType => write!(f, "DW_TAG_rvalue_reference_type"),
            Tag::TemplateAlias => write!(f, "DW_TAG_template_alias"),
            Tag::CoarrayType => write!(f, "DW_TAG_coarray_type"),
            Tag::GenericSubrange => write!(f, "DW_TAG_generic_subrange"),
            Tag::DynamicType => write!(f, "DW_TAG_dynamic_type"),
            Tag::AtomicType => write!(f, "DW_TAG_atomic_type"),
            Tag::CallSite => write!(f, "DW_TAG_call_site"),
            Tag::CallSiteParameter => write!(f, "DW_TAG_call_site_parameter"),
            Tag::SkeletonUnit => write!(f, "DW_TAG_skeleton_unit"),
            Tag::ImmutableType => write!(f, "DW_TAG_immutable_type"),
            Tag::MipsLoop => write!(f, "DW_TAG_MIPS_loop"),
            Tag::FormatLabel => write!(f, "DW_TAG_format_label"),
            Tag::FunctionTemplate => write!(f, "DW_TAG_function_template"),
            Tag::ClassTemplate => write!(f, "DW_TAG_class_template"),
            Tag::GnuTemplateTemplateParam => write!(f, "DW_TAG_GNU_template_template_param"),
            Tag::GnuTemplateParameterPack => write!(f, "DW_TAG_GNU_template_parameter_pack"),
            Tag::GnuFormalParameterPack => write!(f, "DW_TAG_GNU_formal_parameter_pack"),
            Tag::GnuCallSite => write!(f, "DW_TAG_GNU_call_site"),
            Tag::GnuCallSiteParameter => write!(f, "DW_TAG_GNU_call_site_parameter"),
            Tag::AppleProperty => write!(f, "DW_TAG_APPLE_property"),
            Tag::BorlandProperty => write!(f, "DW_TAG_BORLAND_property"),
            Tag::BorlandDelphiString => write!(f, "DW_TAG_BORLAND_Delphi_string"),
            Tag::BorlandDelphiDynamicArray => write!(f, "DW_TAG_BORLAND_Delphi_dynamic_array"),
            Tag::BorlandDelphiSet => write!(f, "DW_TAG_BORLAND_Delphi_set"),
            Tag::BorlandDelphiVariant => write!(f, "DW_TAG_BORLAND_Delphi_variant"),
        }
    }
}

impl TryFrom<usize> for Tag {
    type Error = error::ParserError;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        if value == Self::Null as usize {
            return Ok(Self::Null);
        } else if value == Self::ArrayType as usize {
            return Ok(Self::ArrayType);
        } else if value == Self::ClassType as usize {
            return Ok(Self::ClassType);
        } else if value == Self::EntryPoint as usize {
            return Ok(Self::EntryPoint);
        } else if value == Self::EnumerationType as usize {
            return Ok(Self::EnumerationType);
        } else if value == Self::FormalParameter as usize {
            return Ok(Self::FormalParameter);
        } else if value == Self::ImportedDeclaration as usize {
            return Ok(Self::ImportedDeclaration);
        } else if value == Self::Label as usize {
            return Ok(Self::Label);
        } else if value == Self::LexicalBlock as usize {
            return Ok(Self::LexicalBlock);
        } else if value == Self::Member as usize {
            return Ok(Self::Member);
        } else if value == Self::PointerType as usize {
            return Ok(Self::PointerType);
        } else if value == Self::ReferenceType as usize {
            return Ok(Self::ReferenceType);
        } else if value == Self::CompileUnit as usize {
            return Ok(Self::CompileUnit);
        } else if value == Self::StringType as usize {
            return Ok(Self::StringType);
        } else if value == Self::StructureType as usize {
            return Ok(Self::StructureType);
        } else if value == Self::SubroutineType as usize {
            return Ok(Self::SubroutineType);
        } else if value == Self::Typedef as usize {
            return Ok(Self::Typedef);
        } else if value == Self::UnionType as usize {
            return Ok(Self::UnionType);
        } else if value == Self::UnspecifiedParameters as usize {
            return Ok(Self::UnspecifiedParameters);
        } else if value == Self::Variant as usize {
            return Ok(Self::Variant);
        } else if value == Self::CommonBlock as usize {
            return Ok(Self::CommonBlock);
        } else if value == Self::CommonInclusion as usize {
            return Ok(Self::CommonInclusion);
        } else if value == Self::Inheritance as usize {
            return Ok(Self::Inheritance);
        } else if value == Self::InlinedSubroutine as usize {
            return Ok(Self::InlinedSubroutine);
        } else if value == Self::Module as usize {
            return Ok(Self::Module);
        } else if value == Self::PtrToMemberType as usize {
            return Ok(Self::PtrToMemberType);
        } else if value == Self::SetType as usize {
            return Ok(Self::SetType);
        } else if value == Self::SubrangeType as usize {
            return Ok(Self::SubrangeType);
        } else if value == Self::WithStmt as usize {
            return Ok(Self::WithStmt);
        } else if value == Self::AccessDeclaration as usize {
            return Ok(Self::AccessDeclaration);
        } else if value == Self::BaseType as usize {
            return Ok(Self::BaseType);
        } else if value == Self::CatchBlock as usize {
            return Ok(Self::CatchBlock);
        } else if value == Self::ConstType as usize {
            return Ok(Self::ConstType);
        } else if value == Self::Constant as usize {
            return Ok(Self::Constant);
        } else if value == Self::Enumerator as usize {
            return Ok(Self::Enumerator);
        } else if value == Self::FileType as usize {
            return Ok(Self::FileType);
        } else if value == Self::Friend as usize {
            return Ok(Self::Friend);
        } else if value == Self::Namelist as usize {
            return Ok(Self::Namelist);
        } else if value == Self::NamelistItem as usize {
            return Ok(Self::NamelistItem);
        } else if value == Self::PackedType as usize {
            return Ok(Self::PackedType);
        } else if value == Self::Subprogram as usize {
            return Ok(Self::Subprogram);
        } else if value == Self::TemplateTypeParameter as usize {
            return Ok(Self::TemplateTypeParameter);
        } else if value == Self::TemplateValueParameter as usize {
            return Ok(Self::TemplateValueParameter);
        } else if value == Self::ThrownType as usize {
            return Ok(Self::ThrownType);
        } else if value == Self::TryBlock as usize {
            return Ok(Self::TryBlock);
        } else if value == Self::VariantPart as usize {
            return Ok(Self::VariantPart);
        } else if value == Self::Variable as usize {
            return Ok(Self::Variable);
        } else if value == Self::VolatileType as usize {
            return Ok(Self::VolatileType);
        } else if value == Self::DwarfProcedure as usize {
            return Ok(Self::DwarfProcedure);
        } else if value == Self::RestrictType as usize {
            return Ok(Self::RestrictType);
        } else if value == Self::InterfaceType as usize {
            return Ok(Self::InterfaceType);
        } else if value == Self::Namespace as usize {
            return Ok(Self::Namespace);
        } else if value == Self::ImportedModule as usize {
            return Ok(Self::ImportedModule);
        } else if value == Self::UnspecifiedType as usize {
            return Ok(Self::UnspecifiedType);
        } else if value == Self::PartialUnit as usize {
            return Ok(Self::PartialUnit);
        } else if value == Self::ImportedUnit as usize {
            return Ok(Self::ImportedUnit);
        } else if value == Self::Condition as usize {
            return Ok(Self::Condition);
        } else if value == Self::SharedType as usize {
            return Ok(Self::SharedType);
        } else if value == Self::TypeUnit as usize {
            return Ok(Self::TypeUnit);
        } else if value == Self::RvalueReferenceType as usize {
            return Ok(Self::RvalueReferenceType);
        } else if value == Self::TemplateAlias as usize {
            return Ok(Self::TemplateAlias);
        } else if value == Self::CoarrayType as usize {
            return Ok(Self::CoarrayType);
        } else if value == Self::GenericSubrange as usize {
            return Ok(Self::GenericSubrange);
        } else if value == Self::DynamicType as usize {
            return Ok(Self::DynamicType);
        } else if value == Self::AtomicType as usize {
            return Ok(Self::AtomicType);
        } else if value == Self::CallSite as usize {
            return Ok(Self::CallSite);
        } else if value == Self::CallSiteParameter as usize {
            return Ok(Self::CallSiteParameter);
        } else if value == Self::SkeletonUnit as usize {
            return Ok(Self::SkeletonUnit);
        } else if value == Self::ImmutableType as usize {
            return Ok(Self::ImmutableType);
        } else if value == Self::MipsLoop as usize {
            return Ok(Self::MipsLoop);
        } else if value == Self::FormatLabel as usize {
            return Ok(Self::FormatLabel);
        } else if value == Self::FunctionTemplate as usize {
            return Ok(Self::FunctionTemplate);
        } else if value == Self::ClassTemplate as usize {
            return Ok(Self::ClassTemplate);
        } else if value == Self::GnuTemplateTemplateParam as usize {
            return Ok(Self::GnuTemplateTemplateParam);
        } else if value == Self::GnuTemplateParameterPack as usize {
            return Ok(Self::GnuTemplateParameterPack);
        } else if value == Self::GnuFormalParameterPack as usize {
            return Ok(Self::GnuFormalParameterPack);
        } else if value == Self::GnuCallSite as usize {
            return Ok(Self::GnuCallSite);
        } else if value == Self::GnuCallSiteParameter as usize {
            return Ok(Self::GnuCallSiteParameter);
        } else if value == Self::AppleProperty as usize {
            return Ok(Self::AppleProperty);
        } else if value == Self::BorlandProperty as usize {
            return Ok(Self::BorlandProperty);
        } else if value == Self::BorlandDelphiString as usize {
            return Ok(Self::BorlandDelphiString);
        } else if value == Self::BorlandDelphiDynamicArray as usize {
            return Ok(Self::BorlandDelphiDynamicArray);
        } else if value == Self::BorlandDelphiSet as usize {
            return Ok(Self::BorlandDelphiSet);
        } else if value == Self::BorlandDelphiVariant as usize {
            return Ok(Self::BorlandDelphiVariant);
        } else {
            return Err(error::ParserError::InvalidDwarfTagCode { code: value });
        }
    }
}
