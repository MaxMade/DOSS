use std::convert::TryFrom;
use std::fmt::Display;

use crate::bitreader;
use crate::codes;
use crate::error;

#[derive(Debug, Clone)]
pub struct Abbreviation {
    pub operands: Vec<AbbreviationOperand>,
}

impl Display for Abbreviation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let operand_list: Vec<String> = self.operands.iter().map(|e| e.to_string()).collect();
        write!(f, "Abbreviation([{}])", operand_list.join(", "))
    }
}

impl Abbreviation {
    pub fn parse(bitreader: &mut bitreader::BitReader) -> Result<Self, error::JitError> {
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
            let operand = match AbbreviationOperand::parse(bitreader) {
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

#[derive(Debug, Clone)]
pub enum AbbreviationOperand {
    LiteralOperand(usize),
    FixedEncodedOperand(usize),
    VariableEncodedOperand(usize),
    ArrayEncodedOperand,
    Char6EncodedOperand,
    BlobEncodedOperand,
}

impl Display for AbbreviationOperand {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AbbreviationOperand::LiteralOperand(value) => {
                write!(f, "LiteralOperand({})", value)
            }
            AbbreviationOperand::FixedEncodedOperand(width) => {
                write!(f, "FixedEncodedOperand({})", width)
            }
            AbbreviationOperand::VariableEncodedOperand(width) => {
                write!(f, "VariableEncodedOperand({})", width)
            }
            AbbreviationOperand::ArrayEncodedOperand => {
                write!(f, "ArrayEncodedOperand")
            }
            AbbreviationOperand::Char6EncodedOperand => {
                write!(f, "Char6EncodedOperand")
            }
            AbbreviationOperand::BlobEncodedOperand => {
                write!(f, "BlobEcodedOperand")
            }
        }
    }
}

impl AbbreviationOperand {
    pub fn parse(bitreader: &mut bitreader::BitReader) -> Result<Self, error::JitError> {
        /* Try to read operand type (Part 1) */
        let is_literal_operand = match bitreader.get_fixed_width_integer(1) {
            Ok(is_literal_operand) => is_literal_operand,
            Err(error) => {
                log::error!(
                    "Unable to read abbreviation operand type (literal/encoded operand): {}",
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
                    log::error!("Unable to read abbreviation literal operand");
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
                    log::error!("Unable to read abbreviation operand type (fixed-width/varible-width/array/char6/blob operand)");
                    return Err(error);
                }
            };
            let operand_encoding =
                match codes::abbreviation_operand_code::AbbreviationOperandCode::try_from(
                    encoding_id,
                ) {
                    Ok(operand_encoding) => operand_encoding,
                    Err(error) => {
                        log::error!("Unable to read abbreviation operand encoding: {}", error);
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
                                "Unable to read width of the fixed width abbreviation operand: {}", error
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
                            log::error!("Unable to read width of the variable width abbreviation operand: {}", error);
                            return Err(error);
                        }
                    };

                    return Ok(AbbreviationOperand::VariableEncodedOperand(width));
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
