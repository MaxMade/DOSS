//! Application-specific abbreviation definition

use alloc::vec::Vec;
use core::convert::TryFrom;
use core::fmt::Display;

use crate::error;
use crate::parser;
use crate::parser::codes;

/// Application-specific abbreviation definition
///
/// The `DEFINE_ABBREV` record defines a new abbreviation in the scope of the current block (and *only* within the current block).
/// The associated ID is implicitly assigned by sequentially incrementing its block-specific counter (with an initial value of 4).
/// Any abbreviations defined in a `BLOCKINFO` block for the particular block type receive IDs first, in order, followed by any abbreviations defined within the block itself.
///
/// Encoding: `[DEFINE_ABBREV, numabbrevops (vbr5), abbrevop0, abbrevop1, ...]`.
///
/// See [DEFINE_ABBREV Encoding](https://www.llvm.org/docs/BitCodeFormat.html#define-abbrev-encoding).
#[derive(Debug, Clone)]
pub struct AbbreviationDefinition {
    /// Operands of the abbreviation definition.
    pub operands: Vec<AbbreviationDefinitionOperand>,
}

impl Display for AbbreviationDefinition {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "AbbreviationDefinition([")?;
        let operands_len = self.operands.len();
        for (i, operand) in self.operands.iter().enumerate() {
            write!(f, "{}", operand)?;
            if i < operands_len - 1 {
                write!(f, ", ")?;
            }
        }
        write!(f, "])")
    }
}

impl AbbreviationDefinition {
    /// Parse new application-specific abbreviation definition.
    ///
    /// * `bitreader`: Bitreader object.
    ///
    /// # Errors
    /// * [`IntegerUnderflow`](crate::error::ParserError::IntegerUnderflow)
    /// * [`IntegerOverflow`](crate::error::ParserError::IntegerOverflow)
    /// * [`UnexpectedEOF`](crate::error::ParserError::UnexpectedEOF)
    /// * [`InvalidAbbreviationOperandCode`](crate::error::ParserError::InvalidAbbreviationOperandCode)
    pub(crate) fn parse(
        bitreader: &mut parser::bit_reader::BitReader,
    ) -> Result<Self, error::ParserError> {
        /* Try to read number of operands */
        let num_operands = match bitreader.get_variable_width_integer(5) {
            Ok(value) => value,
            Err(error) => {
                log::error!(
                    "Unable to read number of operands for abbreviation definition: {}",
                    error
                );
                return Err(error);
            }
        };

        /* Try to parse operands */
        let mut operands = Vec::new();
        for _i in 0..num_operands {
            let operand = match AbbreviationDefinitionOperand::parse(bitreader) {
                Ok(operand) => operand,
                Err(error) => {
                    log::error!(
                        "Unable to parse operand for abbreviation definition: {}",
                        error
                    );
                    return Err(error);
                }
            };
            log::debug!("Found {}", operand);

            operands.push(operand);
        }

        Ok(Self { operands })
    }
}

/// Operand within abbreviation definition
#[derive(Debug, Clone)]
pub enum AbbreviationDefinitionOperand {
    /// Literal Operand
    ///
    /// Literal operands specify that the value in the result is always a single specific value.
    /// This specific value is emitted as a vbr8 after the bit indicating that it is a literal
    /// operand.
    ///
    /// Encoding: ` [1 (1), litvalue (vbr8)]`
    LiteralOperand(usize),
    /// Fixed-width Operand
    ///
    /// The fixed-width operand defines a new fixed-width integer which number of bits is described
    /// by the tuple struct member.
    ///
    /// Encoding: `[0 (1), FIXED_ENCODING (3), width (vbr5)]`.
    FixedEncodedOperand(usize),
    /// Variable-width Operand
    ///
    /// The variable-width operand defines a new variable-width integer which number of bits is described
    /// by the tuple struct member.
    ///
    /// Encoding: `[0 (1), VARIABLE_ENCODING (3), width (vbr5)]`.
    VariableEncodedOperand(usize),
    /// Array Operand
    ///
    /// The array operand takes no extra data, but expects another operand to follow it, indicating
    /// the element type of the array. Its length is described by the first entry (as vbr6) of the
    /// abbreviation.
    ///
    /// Encoding: `[0 (1), ARRAY_ENCODING (3)]`.
    ArrayEncodedOperand,
    /// Character Operand
    ///
    /// This operand takes no extra data, but is emitted as a fixed-width 6 bit value, encoding
    /// character as follows:
    ///
    /// | Character | Numeric value |
    /// |:---------:|:-------------:|
    /// | `a` - `z` |  0 - 25       |
    /// | `A` - `Z` | 26 - 51       |
    /// | `0` - `9` | 52 - 61       |
    /// | `.`       | 62            |
    /// | `_`       | 63            |
    ///
    /// The Char6EncodedOperand will typically follow the ArrayEncodedOperand to be used as a
    /// artificial string operand.
    ///
    /// Encoding: `[0, CHAR6_ENCODING (3)]`
    Char6EncodedOperand,
    /// Blob Operand
    ///
    /// The blob operand takes no extra data. The length of 8-bit object array is indicated by its
    /// first entry (as vbr6).
    ///
    /// Encoding: `[0 (1), BLOB_ENCODING (3)]`.
    BlobEncodedOperand,
}

impl Display for AbbreviationDefinitionOperand {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            AbbreviationDefinitionOperand::LiteralOperand(value) => {
                write!(f, "LiteralOperand({})", value)
            }
            AbbreviationDefinitionOperand::FixedEncodedOperand(width) => {
                write!(f, "FixedEncodedOperand({})", width)
            }
            AbbreviationDefinitionOperand::VariableEncodedOperand(width) => {
                write!(f, "VariableEncodedOperand({})", width)
            }
            AbbreviationDefinitionOperand::ArrayEncodedOperand => {
                write!(f, "ArrayEncodedOperand")
            }
            AbbreviationDefinitionOperand::Char6EncodedOperand => {
                write!(f, "Char6EncodedOperand")
            }
            AbbreviationDefinitionOperand::BlobEncodedOperand => {
                write!(f, "BlobEncodedOperand")
            }
        }
    }
}

impl AbbreviationDefinitionOperand {
    /// Parse next application-specific abbreviation definition operand.
    ///
    /// * `bitreader`: Bitreader object.
    ///
    /// # Errors
    /// * [`IntegerUnderflow`](crate::error::ParserError::IntegerUnderflow)
    /// * [`IntegerOverflow`](crate::error::ParserError::IntegerOverflow)
    /// * [`UnexpectedEOF`](crate::error::ParserError::UnexpectedEOF)
    /// * [`InvalidAbbreviationOperandCode`](crate::error::ParserError::InvalidAbbreviationOperandCode)
    pub(crate) fn parse(
        bitreader: &mut parser::bit_reader::BitReader,
    ) -> Result<Self, error::ParserError> {
        /* Try to read operand type (Part 1) */
        let is_literal_operand = match bitreader.get_fixed_width_integer(1) {
            Ok(is_literal_operand) => is_literal_operand,
            Err(error) => {
                log::error!(
                    "Unable to read abbreviation definition operand type (literal/encoded operand): {}",
                    error
                );
                return Err(error);
            }
        };

        /* Case 1: Operand is literal operand */
        if is_literal_operand == 1 {
            /* Try to read literal operand */
            let literal_operand = match bitreader.get_variable_width_integer(8) {
                Ok(literal_operand) => literal_operand,
                Err(error) => {
                    log::error!("Unable to read abbreviation definition literal operand");
                    return Err(error);
                }
            };

            return Ok(Self::LiteralOperand(literal_operand));

        /* Case 2: Operand is encoded operand */
        } else {
            /* Try to read operand type (Part 2) */
            let encoding_id = match bitreader.get_fixed_width_integer(3) {
                Ok(encoding_id) => encoding_id,
                Err(error) => {
                    log::error!("Unable to read abbreviation definition operand type (fixed-width/varible-width/array/char6/blob operand)");
                    return Err(error);
                }
            };
            let operand_encoding =
                match codes::abbreviation_operand_code::AbbreviationOperandCode::try_from(
                    encoding_id,
                ) {
                    Ok(operand_encoding) => operand_encoding,
                    Err(error) => {
                        log::error!(
                            "Unable to read abbreviation definition operand encoding: {}",
                            error
                        );
                        return Err(error);
                    }
                };

            match operand_encoding {
                codes::abbreviation_operand_code::AbbreviationOperandCode::FixedEncodedOperand => {
                    /* Try to read operand type (Part 2) */
                    let width = match bitreader.get_variable_width_integer(5) {
                        Ok(width) => width,
                        Err(error) => {
                            log::error!(
                                "Unable to read width of the fixed width abbreviation definition operand: {}", error
                                );
                            return Err(error);
                        }
                    };

                    return Ok(Self::FixedEncodedOperand(width));
                }

                codes::abbreviation_operand_code::AbbreviationOperandCode::VariableEncodedOperand => {
                    /* Try to read operand type (Part 2) */
                    let width = match bitreader.get_variable_width_integer(5) {
                        Ok(bit) => bit,
                        Err(error) => {
                            log::error!("Unable to read width of the variable width abbreviation definition operand: {}", error);
                            return Err(error);
                        }
                    };

                    return Ok(AbbreviationDefinitionOperand::VariableEncodedOperand(width));
                }

                codes::abbreviation_operand_code::AbbreviationOperandCode::ArrayEncodedOperand => {
                    return Ok(Self::ArrayEncodedOperand);
                }

                codes::abbreviation_operand_code::AbbreviationOperandCode::Char6EncodedOperand => {
                    return Ok(Self::Char6EncodedOperand);
                }

                codes::abbreviation_operand_code::AbbreviationOperandCode::BlobEncodedOperand => {
                    return Ok(Self::BlobEncodedOperand);
                }
            }
        }
    }
}
