use std::error::Error;
use core::fmt::Display;

#[derive(Debug, PartialEq, Eq)]
pub enum JitError {
    InvalidAttributeKindCode { code: usize },
    InvalidModuleCode { code: usize },
    InvalidTypeCode { code: usize },
    InvalidConstantCode { code: usize },
    InvalidOpcode { code: usize },
    InvalidSymtabCode { code: usize },
    InvalidIdentificationCode { code: usize },
    InvalidMetadataCode { code: usize },
    InvalidComdatSelectionKindCode { code: usize },
    InvalidAbbreviationOperandCode { code: usize },
    InvalidBlockInfoCode { code: usize },
    InvalidAttributeCode { code: usize },
    InvalidVisibilityCode { code: usize },
    InvalidLinkageCode { code: usize },
    InvalidThreadlocalCode { code: usize },
    InvalidUnnamedAddrCode { code: usize },
    InvalidDLLStorageClassCode { code: usize },
    InvalidPreemptionSpecifierCode { code: usize },
    InvalidCallingConventionCode { code: usize },
    InvalidDwarfLanguageCode { code: usize },
    InvalidEmissionKindCode { code: usize },
    InvalidChecksumKindCode { code: usize },
    InvalidDwarfAttributeCode { code: usize },
    InvaliDebugInfoFlag { code: usize },
    InvalidDwarfTagCode { code: usize },

    UnexpectedEOF,
    IntegerOverflow,
    IntegerUnderflow,

    InvalidBitcodeFileSignature,
    UnexpectedAbbreviationDefinition,
    UnkownAbbrevationDefinitionID,
    InvalidAbbrevationDefinitionOperand,
    UnexpectedEndBlock,
    UnexpectedAbbreviatedRecord,
    UnexpectedUnabbreviatedRecord,

    InvalidRecordOperandNumber,
    InvalidRecordOperandType,

    UnknownType,
    NonCompatibleType,
    UnknownParameter,
    UnknownOperand,
    UnknownFunction,
    UnknownSymbol,
    InvalidAttributeGroupIndex,
    UnknownMetadata,

    InvalidEntryFunction,
    InvalidPC,
    OutOfMemory,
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
            JitError::UnexpectedAbbreviationDefinition => {
                write!(f, "Unexpected abbreviation definition")
            }
            JitError::UnkownAbbrevationDefinitionID => {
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
