use std::{error::Error, fmt::Display};

#[derive(Debug)]
pub enum JitError {
    InvalidBlockID { id: usize },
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

    UnexpectedEOF,
    IntegerOverflow,
    IntegerUnderflow,

    InvalidBitcodeFile,
    UnexpectedAbbreviationDefinition,
}

impl Display for JitError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            JitError::InvalidBlockID { id } => {
                write!(f, "Invalid block ID: {}", id)
            }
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

            JitError::UnexpectedEOF => {
                write!(f, "Unexpected EOF")
            }
            JitError::IntegerOverflow => {
                write!(f, "Detected integer overflow")
            }
            JitError::IntegerUnderflow => {
                write!(f, "Detected integer underflow")
            }

            JitError::InvalidBitcodeFile => {
                write!(f, "Invalid bitcode file")
            }
            JitError::UnexpectedAbbreviationDefinition => {
                write!(f, "Unexpected abbreviation definition")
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
