use core::fmt::Display;
use std::error::Error;

/// Generic Error abstration.
#[derive(Debug, PartialEq, Eq)]
pub enum JitError {
    /// Invalid Attribute Kind Code.
    ///
    /// The bitcode parser may return this error if a unknown kind code within the `Attribute` block is found.
    /// For more details see [Attribute](crate::codes::attribute_kind_code::AttributeKindCode).
    InvalidAttributeKindCode { code: usize },
    /// Invalid Module Block Code.
    ///
    /// The bitcode parser may return this error if a unknown code within the `Module` block is found.
    /// For more details see [ModuleCode](crate::codes::module_code::ModuleCode).
    InvalidModuleCode { code: usize },
    /// Invalid Type Code.
    ///
    /// The bitcode parser may return this error if a unknown type within the `Type` block is found.
    /// For more details see [TypeCode](crate::codes::type_code::TypeCode).
    InvalidTypeCode { code: usize },
    /// Invalid Constant Code.
    ///
    /// The bitcode parser may return this error if a unknown constant within the `Constant` block is found.
    /// For more details see [ConstantCode](crate::codes::constant_code::ConstantCode).
    InvalidConstantCode { code: usize },
    /// Invalid Opcode.
    ///
    /// The bitcode parser may return this error if a unknown opcode within the `Function` block is found.
    /// For more details see [ConstantCode](crate::codes::constant_code::ConstantCode).
    InvalidOpcode { code: usize },
    /// Invalid Symtab Code.
    ///
    /// The bitcode parser may return this error if a unknown code within the `Symtab` block is found.
    /// For more details see [SymtabCode](crate::codes::symtab_code::SymtabCode).
    InvalidSymtabCode { code: usize },
    /// Invalid Identification Code.
    ///
    /// The bitcode parser may return this error if a unknown code within the `Identification` block is found.
    /// For more details see [IdentificationCode](crate::codes::identification_code::IdentificationCode).
    InvalidIdentificationCode { code: usize },
    /// Invalid Metadata Code.
    ///
    /// The bitcode parser may return this error if a unknown code within the `Metadata` block is found.
    /// For more details see [MetadataCode](crate::codes::metadata_code::MetadataCode).
    InvalidMetadataCode { code: usize },
    /// Invalid Comdat Selection Kind Code.
    ///
    /// The bitcode parser may return this error if a unknown code within the `Function` block is found.
    /// For more details see [ComdatSelectionKindCode](crate::codes::comdat_selection_kind_code::ComdatSelectionKindCode).
    InvalidComdatSelectionKindCode { code: usize },
    /// Invalid Abbreviation Operand Code.
    ///
    /// The bitcode parser may return this error if a unknown code within the abbreviation
    /// definition is found.
    /// For more details see [AbbreviationOperandCode](crate::codes::abbreviation_operand_code::AbbreviationOperandCode).
    InvalidAbbreviationOperandCode { code: usize },
    /// Invalid BlockInfo Code.
    ///
    /// The bitcode parser may return this error if a unknown code within the `BLOCKINFO` is found.
    /// For more details see [BlockInfoCode](crate::codes::block_info_code::BlockInfoCode).
    InvalidBlockInfoCode { code: usize },
    /// Invalid Attribute Code.
    ///
    /// The bitcode parser may return this error if a unknown code within the `Attribute` block is found.
    /// For more details see [AttributeCode](crate::bitcode::blocks::attribute::Attribute).
    InvalidAttributeCode { code: usize },
    /// Invalid Visibility Code.
    ///
    /// The bitcode parser may return this error if a unknown code within the `Function` block is found.
    /// For more details see [VisibilityCode](crate::codes::visibility_code::VisibilityCode).
    InvalidVisibilityCode { code: usize },
    /// Invalid Linkage Code.
    ///
    /// The bitcode parser may return this error if a unknown code within the `Function` block is found.
    /// For more details see [LinkageCode](crate::codes::linkage_code::LinkageCode).
    InvalidLinkageCode { code: usize },
    /// Invalid Threadlocal Code.
    ///
    /// The bitcode parser may return this error if a unknown code within the `Function` block is found.
    /// For more details see [ThreadlocalCode](crate::codes::threadlocal_code::ThreadlocalCode).
    InvalidThreadlocalCode { code: usize },
    /// Invalid Unnamed Address Code.
    ///
    /// The bitcode parser may return this error if a unknown code within the `Function` block is found.
    /// For more details see [UnnamedAddrCode](crate::codes::unnamed_addr_code::UnnamedAddrCode).
    InvalidUnnamedAddrCode { code: usize },
    /// Invalid DLL Storage Class Code.
    ///
    /// The bitcode parser may return this error if a unknown code within the `Function` block is found.
    /// For more details see [DDLStorageClassCode](crate::codes::dll_storage_class_clode::DLLStorageClassCode).
    InvalidDLLStorageClassCode { code: usize },
    /// Invalid Preemption Specifier Code.
    ///
    /// The bitcode parser may return this error if a unknown code within the `Function` block is found.
    /// For more details see [PreemptionSpecifierCode](crate::codes::preemption_specifier_code::PreemptionSpecifierCode).
    InvalidPreemptionSpecifierCode { code: usize },
    /// Invalid Calling Convention.
    ///
    /// The bitcode parser may return this error if a unknown code within the `Function` block is found.
    /// For more details see [CallingConventionCode](crate::codes::calling_convention::CallingConventionCode).
    InvalidCallingConventionCode { code: usize },
    /// Invalid Dwarf Language.
    ///
    /// The bitcode parser may return this error if a unknown code within the `Metadata` block is found.
    /// For more details see [DwarfLanguageCode](crate::codes::dwarf_code::Language).
    InvalidDwarfLanguageCode { code: usize },
    /// Invalid Emission Kind Code.
    ///
    /// The bitcode parser may return this error if a unknown code within the `Metadata` block is found.
    /// For more details see [EmissionKindCode](crate::codes::debug_emisson_kind::DebugEmissionKind).
    InvalidEmissionKindCode { code: usize },
    /// Invalid Checksum Kind Code.
    ///
    /// The bitcode parser may return this error if a unknown code within the `Metadata` block is found.
    /// For more details see [EmissionKindCode](crate::codes::checksum_kind::ChecksumKind).
    InvalidChecksumKindCode { code: usize },
    /// Invalid Dwarf Attribute Type.
    ///
    /// The bitcode parser may return this error if a unknown code within the `Metadata` block is found.
    /// For more details see [AttributeType](crate::codes::dwarf_code::AttributeType).
    InvalidDwarfAttributeCode { code: usize },
    /// Invalid Debug Info Flag.
    ///
    /// The bitcode parser may return this error if a unknown flag within the `Metadata` block is found.
    /// For more details see [Flag](crate::codes::debug_info_code::Flag).
    InvaliDebugInfoFlag { code: usize },
    /// Invalid Dwarf Tag Code.
    ///
    /// The bitcode parser may return this error if a unknown code within the `Metadata` block is found.
    /// For more details see [Tag](crate::codes::dwarf_code::Tag).
    InvalidDwarfTagCode { code: usize },

    /// Unexpected End-of-File.
    ///
    /// The bitcode parser may return this error if it reaches the end-of-file before successfully
    /// parsing each block entry.
    UnexpectedEOF,
    /// Unexpected Integer Overflow.
    ///
    /// Internally, the bitcode parse will represent every integer as a `usize` value (The exact
    /// type/sign will be evaluated in the concrete context). If the conversion from
    /// fixed-/variable-width integer to `usize` overflows, this error is returned.
    IntegerOverflow,
    /// Unexpected Integer Underflow.
    ///
    /// Internally, the bitcode parse will represent every integer as a `usize` value (The exact
    /// type/sign will be evaluated in the concrete context). If the conversion from
    /// fixed-/variable-width integer to `usize` underflows, this error is returned.
    IntegerUnderflow,
    /// Invalid File Signature.
    ///
    /// Every LLVM IR bitcode file contains a fixed magic signature within its header to reliable
    /// identify as such. If the signature verification fails, this error is returned.
    InvalidBitcodeFileSignature,
    /// Invalid Bitcode Version.
    ///
    /// A LLVM IR bitcode file may contain a version number indicating the current format revision.
    /// If an unexpected number is found, this error will be returned.
    InvalidBitcodeVersion,
    /// Invalid Bitcode Triple.
    ///
    /// A LLVM IR bitcode file may contain a triple describing the target host.
    /// If an unexpected sequence is found, this error will be returned.
    InvalidBitcodeTriple,
    /// Unexpected Abbreviation Definition.
    ///
    /// The bitcode parser may return this error if it identifies an out-of-scope abbreviation
    /// definition (aka. a definition without a surrounding block).
    UnexpectedAbbreviationDefinition,
    /// Unknown Abbreviation Definition.
    ///
    /// The bitcode parser may return this error if it identifies an abbreviated record
    /// without an associated abbreviation definition.
    UnknownAbbrevationDefinitionID,
    /// Invalid Abbreviation Definition Oprand.
    ///
    /// The bitcode parser may return this error if it identifies an invalid abbreviation operand
    /// combination (e.g. an array of blob operands).
    InvalidAbbrevationDefinitionOperand,
    /// Unexpected `EndBlock`.
    ///
    /// The bitcode parser may return this error if it finds an `EndBlock` without an associated
    /// `EnterSubblock`.
    UnexpectedEndBlock,
    /// Unexpected abbreviated Record.
    ///
    /// The bitcode parser may return this error if it identifies an out-of-scope abbreviated
    /// record (aka. a record without a surrounding block).
    UnexpectedAbbreviatedRecord,
    /// Unexpected unabbreviated Record.
    ///
    /// The bitcode parser may return this error if it identifies an out-of-scope unabbreviated
    /// record (aka. a record without a surrounding block).
    UnexpectedUnabbreviatedRecord,

    /// Invalid Number of Operands in Record.
    ///
    /// The bitcode parser may return this error if it finds an insufficient number of operands for
    /// the given record.
    InvalidRecordOperandNumber,
    /// Invalid Operand-Type in Record.
    ///
    /// The bitcode parser may return this error if it finds an invalid operand type for
    /// the given record.
    InvalidRecordOperandType,

    /// Unknown Type.
    ///
    /// The bitcode parser may return this error if a (numeric) type reference points to
    /// non-existing entry within the type table.
    UnknownType,
    /// Non-compatible Types.
    ///
    /// The bitcode parser may return this error if a given type does not meet the necessary
    /// requirements such as a comparison between values of an integer and function types
    /// respectively.
    NonCompatibleType,
    /// Non-compatible Types.
    ///
    /// The bitcode parser may return this error if the number of parameter within the `call`
    /// instruction does not match the requirements of the function signature.
    UnknownParameter,
    /// Reference to unknown Operand.
    ///
    /// The bitcode parser may return this error if e.g. an instruction references an non-existing
    /// operand on the global stack.
    UnknownOperand,
    /// Reference to unknown Function.
    ///
    /// The bitcode parser may return this error if a function lookup fails.
    UnknownFunction,
    /// Reference to unknown Function.
    ///
    /// The bitcode parser may return this error if a function lookup fails.
    UnknownSymbol,
    /// Invalid identifier.
    ///
    /// The bitcode parser may return this error if a invalid (e.g. duplicate) symbol identifier is
    /// found.
    InvalidIdentifier,
    /// Reference to unknown Symbol.
    ///
    /// The bitcode parser may return this error if a symbol lookup fails.
    InvalidAttributeGroupIndex,
    /// Reference to unknown Metadata.
    ///
    /// The bitcode parser may return this error if e.g. an instruction references an non-existing
    /// metadata on the global stack.
    UnknownMetadata,
    /// Invalid Entry Function.
    ///
    /// The bitcode interpreter/JIT may return this error if the signature of the entry function does not
    /// match the expected types.
    InvalidEntryFunction,
    /// Invalid Program Counter.
    ///
    /// The bitcode interpreter/JIT may return this error if the interpreter/JIT tries to execute
    /// non-existing code.
    InvalidPC,
    /// Out of memory.
    ///
    /// The bitcode interpreter/JIT may return this error if an allocation (for example the data segment)
    /// fails.
    OutOfMemory,
    /// Detected Poison Value.
    ///
    /// The bitcode parser/interpreter/JIT may return this error as the result of an errnoeous operation. For more
    /// details, see [Poison Values](https://llvm.org/docs/LangRef.html#poison-values).
    PoisonValue,
}

impl Display for JitError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            JitError::InvalidAttributeKindCode { code } => {
                write!(f, "Invalid attribute kind code: {}", code)
            }
            JitError::InvalidModuleCode { code } => {
                write!(f, "Invalid module code: {}", code)
            }
            JitError::InvalidTypeCode { code } => {
                write!(f, "Invalid type code: {}", code)
            }
            JitError::InvalidConstantCode { code } => {
                write!(f, "Invalid constant code: {}", code)
            }
            JitError::InvalidOpcode { code } => {
                write!(f, "Invalid opcode: {}", code)
            }
            JitError::InvalidSymtabCode { code } => {
                write!(f, "Invalid symtab code: {}", code)
            }
            JitError::InvalidIdentificationCode { code } => {
                write!(f, "Invalid identification code: {}", code)
            }
            JitError::InvalidMetadataCode { code } => {
                write!(f, "Invalid metadata code: {}", code)
            }
            JitError::InvalidComdatSelectionKindCode { code } => {
                write!(f, "Invalid compat selection kind code: {}", code)
            }
            JitError::InvalidAbbreviationOperandCode { code } => {
                write!(f, "Invalid abbreviation operand code: {}", code)
            }
            JitError::InvalidBlockInfoCode { code } => {
                write!(f, "Invalid blockinfo code: {}", code)
            }
            JitError::InvalidAttributeCode { code } => {
                write!(f, "Invalid attribute code: {}", code)
            }
            JitError::InvalidVisibilityCode { code } => {
                write!(f, "Invalid visibility code: {}", code)
            }
            JitError::InvalidLinkageCode { code } => {
                write!(f, "Invalid linkage code: {}", code)
            }
            JitError::InvalidThreadlocalCode { code } => {
                write!(f, "Invalid threadlocal code: {}", code)
            }
            JitError::InvalidUnnamedAddrCode { code } => {
                write!(f, "Invalid unnamed address code: {}", code)
            }
            JitError::InvalidDLLStorageClassCode { code } => {
                write!(f, "Invalid DLL storage class code: {}", code)
            }
            JitError::InvalidPreemptionSpecifierCode { code } => {
                write!(f, "Invalid preemption specifier code: {}", code)
            }
            JitError::InvalidCallingConventionCode { code } => {
                write!(f, "Invalid calling convention code: {}", code)
            }
            JitError::InvalidDwarfLanguageCode { code } => {
                write!(f, "Invalid DWARF language code: {}", code)
            }
            JitError::InvalidEmissionKindCode { code } => {
                write!(f, "Invalid emisson kind code: {}", code)
            }
            JitError::InvalidChecksumKindCode { code } => {
                write!(f, "Invalid checksum kind code: {}", code)
            }
            JitError::InvalidDwarfAttributeCode { code } => {
                write!(f, "Invalid DWARF attribute type code: {}", code)
            }
            JitError::InvaliDebugInfoFlag { code } => {
                write!(f, "Invalid debug info flag code: {}", code)
            }
            JitError::InvalidDwarfTagCode { code } => {
                write!(f, "Invalid DWARF tag code: {}", code)
            }

            JitError::UnexpectedEOF => {
                write!(f, "Unexpected EOF")
            }
            JitError::IntegerOverflow => {
                write!(f, "Detected integer overflow")
            }
            JitError::IntegerUnderflow => {
                write!(f, "Detected integer underflow")
            }

            JitError::InvalidBitcodeFileSignature => {
                write!(f, "Invalid bitcode file signature")
            }
            JitError::InvalidBitcodeVersion => {
                write!(f, "Invalid bitcode file version")
            }
            JitError::InvalidBitcodeTriple => {
                write!(f, "Invalid target triple")
            }
            JitError::UnexpectedAbbreviationDefinition => {
                write!(f, "Unexpected abbreviation definition")
            }
            JitError::UnknownAbbrevationDefinitionID => {
                write!(f, "Unknown abbreviation definition ID")
            }
            JitError::InvalidAbbrevationDefinitionOperand => {
                write!(f, "Invalid abbreviation definition operand")
            }
            JitError::UnexpectedEndBlock => {
                write!(f, "Unexpected end block abbreviation ID")
            }
            JitError::UnexpectedAbbreviatedRecord => {
                write!(f, "Unexpected abbreviated record")
            }
            JitError::UnexpectedUnabbreviatedRecord => {
                write!(f, "Unexpected unabbreviated record")
            }

            JitError::InvalidRecordOperandNumber => {
                write!(f, "Invalid number of record operands")
            }
            JitError::InvalidRecordOperandType => {
                write!(f, "Invalid record operand type")
            }

            JitError::UnknownType => {
                write!(f, "Unknown type")
            }
            JitError::UnknownParameter => {
                write!(f, "Unknown parameter")
            }
            JitError::UnknownOperand => {
                write!(f, "Unknown operand")
            }
            JitError::InvalidAttributeGroupIndex => {
                write!(f, "Invalid attribute group index")
            }
            JitError::UnknownFunction => {
                write!(f, "Unknown function")
            }
            JitError::UnknownSymbol => {
                write!(f, "Unknown symbol")
            }
            JitError::NonCompatibleType => {
                write!(f, "Non compatible type")
            }
            JitError::UnknownMetadata => {
                write!(f, "Unkown metadata")
            }

            JitError::InvalidEntryFunction => {
                write!(f, "Invalid signature for entry function")
            }
            JitError::InvalidPC => {
                write!(f, "Invalid program counter")
            }
            JitError::OutOfMemory => {
                write!(f, "Out of memory")
            }
            JitError::PoisonValue => {
                write!(f, "Generate poison value due to undefined behaviour")
            }
            JitError::InvalidIdentifier => {
                write!(f, "Invalid identifier")
            }
        }
    }
}

impl Error for JitError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        None
    }

    fn description(&self) -> &str {
        "description() is deprecated; use Display"
    }

    fn cause(&self) -> Option<&dyn Error> {
        self.source()
    }
}
