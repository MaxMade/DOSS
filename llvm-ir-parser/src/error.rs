//! Gernal error abstraction.

use core::error::Error;
use core::fmt::Display;

/// Generic Error abstration.
#[derive(Debug, PartialEq, Eq)]
pub enum ParserError {
    /// Invalid Attribute Kind Code.
    ///
    /// The bitcode parser may return this error if a unknown kind code within the `Attribute` block is found.
    /// For more details see [Attribute](crate::parser::codes::attribute_kind_code::AttributeKindCode).
    InvalidAttributeKindCode {
        /// Invalid code.
        code: usize,
    },
    /// Invalid Module Block Code.
    ///
    /// The bitcode parser may return this error if a unknown code within the `Module` block is found.
    /// For more details see [ModuleCode](crate::parser::codes::module_code::ModuleCode).
    InvalidModuleCode {
        /// Invalid code.
        code: usize,
    },
    /// Invalid Type Code.
    ///
    /// The bitcode parser may return this error if a unknown type within the `Type` block is found.
    /// For more details see [TypeCode](crate::parser::codes::type_code::TypeCode).
    InvalidTypeCode {
        /// Invalid code.
        code: usize,
    },
    /// Invalid Constant Code.
    ///
    /// The bitcode parser may return this error if a unknown constant within the `Constant` block is found.
    /// For more details see [ConstantCode](crate::parser::codes::constant_code::ConstantCode).
    InvalidConstantCode {
        /// Invalid code.
        code: usize,
    },
    /// Invalid Opcode.
    ///
    /// The bitcode parser may return this error if a unknown opcode within the `Function` block is found.
    /// For more details see [ConstantCode](crate::parser::codes::constant_code::ConstantCode).
    InvalidOpcode {
        /// Invalid code.
        code: usize,
    },
    /// Invalid Symtab Code.
    ///
    /// The bitcode parser may return this error if a unknown code within the `Symtab` block is found.
    /// For more details see [SymtabCode](crate::parser::codes::symtab_code::SymtabCode).
    InvalidSymtabCode {
        /// Invalid code.
        code: usize,
    },
    /// Invalid Identification Code.
    ///
    /// The bitcode parser may return this error if a unknown code within the `Identification` block is found.
    /// For more details see [IdentificationCode](crate::parser::codes::identification_code::IdentificationCode).
    InvalidIdentificationCode {
        /// Invalid code.
        code: usize,
    },
    /// Invalid Metadata Code.
    ///
    /// The bitcode parser may return this error if a unknown code within the `Metadata` block is found.
    /// For more details see [MetadataCode](crate::parser::codes::metadata_code::MetadataCode).
    InvalidMetadataCode {
        /// Invalid code.
        code: usize,
    },
    /// Invalid Comdat Selection Kind Code.
    ///
    /// The bitcode parser may return this error if a unknown code within the `Function` block is found.
    /// For more details see [ComdatSelectionKindCode](crate::parser::codes::comdat_selection_kind_code::ComdatSelectionKindCode).
    InvalidComdatSelectionKindCode {
        /// Invalid code.
        code: usize,
    },
    /// Invalid Abbreviation Operand Code.
    ///
    /// The bitcode parser may return this error if a unknown code within the abbreviation
    /// definition is found.
    /// For more details see [AbbreviationOperandCode](crate::parser::codes::abbreviation_operand_code::AbbreviationOperandCode).
    InvalidAbbreviationOperandCode {
        /// Invalid code.
        code: usize,
    },
    /// Invalid BlockInfo Code.
    ///
    /// The bitcode parser may return this error if a unknown code within the `BLOCKINFO` is found.
    /// For more details see [BlockInfoCode](crate::parser::codes::block_info_code::BlockInfoCode).
    InvalidBlockInfoCode {
        /// Invalid code.
        code: usize,
    },
    /// Invalid Attribute Code.
    ///
    /// The bitcode parser may return this error if a unknown code within the `Attribute` block is found.
    /// For more details see [AttributeCode](crate::internal_bitcode::blocks::attribute::Attribute).
    InvalidAttributeCode {
        /// Invalid code.
        code: usize,
    },
    /// Invalid Visibility Code.
    ///
    /// The bitcode parser may return this error if a unknown code within the `Function` block is found.
    /// For more details see [VisibilityCode](crate::parser::codes::visibility_code::VisibilityCode).
    InvalidVisibilityCode {
        /// Invalid code.
        code: usize,
    },
    /// Invalid Linkage Code.
    ///
    /// The bitcode parser may return this error if a unknown code within the `Function` block is found.
    /// For more details see [LinkageCode](crate::parser::codes::linkage_code::LinkageCode).
    InvalidLinkageCode {
        /// Invalid code.
        code: usize,
    },
    /// Invalid Threadlocal Code.
    ///
    /// The bitcode parser may return this error if a unknown code within the `Function` block is found.
    /// For more details see [ThreadlocalCode](crate::parser::codes::threadlocal_code::ThreadlocalCode).
    InvalidThreadlocalCode {
        /// Invalid code.
        code: usize,
    },
    /// Invalid Unnamed Address Code.
    ///
    /// The bitcode parser may return this error if a unknown code within the `Function` block is found.
    /// For more details see [UnnamedAddrCode](crate::parser::codes::unnamed_addr_code::UnnamedAddrCode).
    InvalidUnnamedAddrCode {
        /// Invalid code.
        code: usize,
    },
    /// Invalid DLL Storage Class Code.
    ///
    /// The bitcode parser may return this error if a unknown code within the `Function` block is found.
    /// For more details see [DDLStorageClassCode](crate::parser::codes::dll_storage_class_clode::DLLStorageClassCode).
    InvalidDLLStorageClassCode {
        /// Invalid code.
        code: usize,
    },
    /// Invalid Preemption Specifier Code.
    ///
    /// The bitcode parser may return this error if a unknown code within the `Function` block is found.
    /// For more details see [PreemptionSpecifierCode](crate::parser::codes::preemption_specifier_code::PreemptionSpecifierCode).
    InvalidPreemptionSpecifierCode {
        /// Invalid code.
        code: usize,
    },
    /// Invalid Calling Convention.
    ///
    /// The bitcode parser may return this error if a unknown code within the `Function` block is found.
    /// For more details see [CallingConventionCode](crate::parser::codes::calling_convention::CallingConventionCode).
    InvalidCallingConventionCode {
        /// Invalid code.
        code: usize,
    },
    /// Invalid Dwarf Language.
    ///
    /// The bitcode parser may return this error if a unknown code within the `Metadata` block is found.
    /// For more details see [DwarfLanguageCode](crate::parser::codes::dwarf_code::Language).
    InvalidDwarfLanguageCode {
        /// Invalid code.
        code: usize,
    },
    /// Invalid Emission Kind Code.
    ///
    /// The bitcode parser may return this error if a unknown code within the `Metadata` block is found.
    /// For more details see [EmissionKindCode](crate::parser::codes::debug_emisson_kind::DebugEmissionKind).
    InvalidEmissionKindCode {
        /// Invalid code.
        code: usize,
    },
    /// Invalid Checksum Kind Code.
    ///
    /// The bitcode parser may return this error if a unknown code within the `Metadata` block is found.
    /// For more details see [EmissionKindCode](crate::parser::codes::checksum_kind::ChecksumKind).
    InvalidChecksumKindCode {
        /// Invalid code.
        code: usize,
    },
    /// Invalid Dwarf Attribute Type.
    ///
    /// The bitcode parser may return this error if a unknown code within the `Metadata` block is found.
    /// For more details see [AttributeType](crate::parser::codes::dwarf_code::AttributeType).
    InvalidDwarfAttributeCode {
        /// Invalid code.
        code: usize,
    },
    /// Invalid Debug Info Flag.
    ///
    /// The bitcode parser may return this error if a unknown flag within the `Metadata` block is found.
    /// For more details see [Flag](crate::parser::codes::debug_info_code::Flag).
    InvaliDebugInfoFlag {
        /// Invalid code.
        code: usize,
    },
    /// Invalid Dwarf Tag Code.
    ///
    /// The bitcode parser may return this error if a unknown code within the `Metadata` block is found.
    /// For more details see [Tag](crate::parser::codes::dwarf_code::Tag).
    InvalidDwarfTagCode {
        /// Invalid code.
        code: usize,
    },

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

impl Display for ParserError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            ParserError::InvalidAttributeKindCode { code } => {
                write!(f, "Invalid attribute kind code: {}", code)
            }
            ParserError::InvalidModuleCode { code } => {
                write!(f, "Invalid module code: {}", code)
            }
            ParserError::InvalidTypeCode { code } => {
                write!(f, "Invalid type code: {}", code)
            }
            ParserError::InvalidConstantCode { code } => {
                write!(f, "Invalid constant code: {}", code)
            }
            ParserError::InvalidOpcode { code } => {
                write!(f, "Invalid opcode: {}", code)
            }
            ParserError::InvalidSymtabCode { code } => {
                write!(f, "Invalid symtab code: {}", code)
            }
            ParserError::InvalidIdentificationCode { code } => {
                write!(f, "Invalid identification code: {}", code)
            }
            ParserError::InvalidMetadataCode { code } => {
                write!(f, "Invalid metadata code: {}", code)
            }
            ParserError::InvalidComdatSelectionKindCode { code } => {
                write!(f, "Invalid compat selection kind code: {}", code)
            }
            ParserError::InvalidAbbreviationOperandCode { code } => {
                write!(f, "Invalid abbreviation operand code: {}", code)
            }
            ParserError::InvalidBlockInfoCode { code } => {
                write!(f, "Invalid blockinfo code: {}", code)
            }
            ParserError::InvalidAttributeCode { code } => {
                write!(f, "Invalid attribute code: {}", code)
            }
            ParserError::InvalidVisibilityCode { code } => {
                write!(f, "Invalid visibility code: {}", code)
            }
            ParserError::InvalidLinkageCode { code } => {
                write!(f, "Invalid linkage code: {}", code)
            }
            ParserError::InvalidThreadlocalCode { code } => {
                write!(f, "Invalid threadlocal code: {}", code)
            }
            ParserError::InvalidUnnamedAddrCode { code } => {
                write!(f, "Invalid unnamed address code: {}", code)
            }
            ParserError::InvalidDLLStorageClassCode { code } => {
                write!(f, "Invalid DLL storage class code: {}", code)
            }
            ParserError::InvalidPreemptionSpecifierCode { code } => {
                write!(f, "Invalid preemption specifier code: {}", code)
            }
            ParserError::InvalidCallingConventionCode { code } => {
                write!(f, "Invalid calling convention code: {}", code)
            }
            ParserError::InvalidDwarfLanguageCode { code } => {
                write!(f, "Invalid DWARF language code: {}", code)
            }
            ParserError::InvalidEmissionKindCode { code } => {
                write!(f, "Invalid emisson kind code: {}", code)
            }
            ParserError::InvalidChecksumKindCode { code } => {
                write!(f, "Invalid checksum kind code: {}", code)
            }
            ParserError::InvalidDwarfAttributeCode { code } => {
                write!(f, "Invalid DWARF attribute type code: {}", code)
            }
            ParserError::InvaliDebugInfoFlag { code } => {
                write!(f, "Invalid debug info flag code: {}", code)
            }
            ParserError::InvalidDwarfTagCode { code } => {
                write!(f, "Invalid DWARF tag code: {}", code)
            }

            ParserError::UnexpectedEOF => {
                write!(f, "Unexpected EOF")
            }
            ParserError::IntegerOverflow => {
                write!(f, "Detected integer overflow")
            }
            ParserError::IntegerUnderflow => {
                write!(f, "Detected integer underflow")
            }

            ParserError::InvalidBitcodeFileSignature => {
                write!(f, "Invalid bitcode file signature")
            }
            ParserError::InvalidBitcodeVersion => {
                write!(f, "Invalid bitcode file version")
            }
            ParserError::UnexpectedAbbreviationDefinition => {
                write!(f, "Unexpected abbreviation definition")
            }
            ParserError::UnknownAbbrevationDefinitionID => {
                write!(f, "Unknown abbreviation definition ID")
            }
            ParserError::InvalidAbbrevationDefinitionOperand => {
                write!(f, "Invalid abbreviation definition operand")
            }
            ParserError::UnexpectedEndBlock => {
                write!(f, "Unexpected end block abbreviation ID")
            }
            ParserError::UnexpectedAbbreviatedRecord => {
                write!(f, "Unexpected abbreviated record")
            }
            ParserError::UnexpectedUnabbreviatedRecord => {
                write!(f, "Unexpected unabbreviated record")
            }

            ParserError::InvalidRecordOperandNumber => {
                write!(f, "Invalid number of record operands")
            }
            ParserError::InvalidRecordOperandType => {
                write!(f, "Invalid record operand type")
            }

            ParserError::UnknownType => {
                write!(f, "Unknown type")
            }
            ParserError::UnknownParameter => {
                write!(f, "Unknown parameter")
            }
            ParserError::UnknownOperand => {
                write!(f, "Unknown operand")
            }
            ParserError::InvalidAttributeGroupIndex => {
                write!(f, "Invalid attribute group index")
            }
            ParserError::UnknownFunction => {
                write!(f, "Unknown function")
            }
            ParserError::UnknownSymbol => {
                write!(f, "Unknown symbol")
            }
            ParserError::NonCompatibleType => {
                write!(f, "Non compatible type")
            }
            ParserError::UnknownMetadata => {
                write!(f, "Unkown metadata")
            }

            ParserError::InvalidIdentifier => {
                write!(f, "Invalid identifier")
            }

            ParserError::InvalidEntryFunction => {
                write!(f, "Invalid signature for entry function")
            }
            ParserError::InvalidPC => {
                write!(f, "Invalid program counter")
            }
            ParserError::OutOfMemory => {
                write!(f, "Out of memory")
            }
            ParserError::PoisonValue => {
                write!(f, "Generate poison value due to undefined behaviour")
            }
        }
    }
}

impl Error for ParserError {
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
