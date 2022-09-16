use std::convert::TryFrom;
use std::fmt::Display;

use crate::bitcode::record;
use crate::codes;
use crate::error;

#[derive(Debug)]
pub enum Identification {
    Producer { value: String },
    Epoch { value: usize },
}

impl Display for Identification {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Identification::Producer { value } => write!(f, "Producer: {}", value),
            Identification::Epoch { value } => write!(f, "Epoch: {}", value),
        }
    }
}

impl TryFrom<record::Record> for Identification {
    type Error = error::JitError;

    fn try_from(value: record::Record) -> Result<Self, Self::Error> {
        match value {
            record::Record::AbbreviatedRecord(record) => Self::try_from(record),
            record::Record::UnabbreviatedRecord(record) => Self::try_from(record),
        }
    }
}

impl TryFrom<record::AbbreviatedRecord> for Identification {
    type Error = error::JitError;

    fn try_from(value: record::AbbreviatedRecord) -> Result<Self, Self::Error> {
        /* Sanity check: Abbreviated record must have two operands */
        if value.values.len() != 2 {
            let error = error::JitError::InvalidRecordOperandNumber;
            log::error!(
                "Unable to parse {} as identification entry: {}",
                value,
                error
            );
            return Err(error);
        }

        /* Parse record code */
        let code = match value.values[0] {
            record::AbbreviatedRecordOperand::LiteralOperand { value } => value,
            _ => {
                let error = error::JitError::InvalidRecordOperandType;
                log::error!(
                    "Unable to parse {} as identification entry: {}",
                    value,
                    error
                );
                return Err(error);
            }
        };
        let code = match codes::identification_code::IdentificationCode::try_from(code) {
            Ok(code) => code,
            Err(error) => {
                log::error!("Unable to parse code of identification entry: {}", error);
                return Err(error);
            }
        };

        /* Further process record based on provided code */
        match code {
            /* Process record as producer entry */
            codes::identification_code::IdentificationCode::String => {
                match &value.values[1] {
                    record::AbbreviatedRecordOperand::ArrayOperand { values } => {
                        let mut string = String::new();
                        for value in values {
                            match value {
                                record::AbbreviatedRecordOperand::Char6Operand { value } => {
                                    string.push(*value);
                                }
                                _ => {
                                    let error = error::JitError::InvalidRecordOperandType;
                                    log::error!("Unable to parse value of identification procducer entry: {}", error);
                                    return Err(error);
                                }
                            };
                        }

                        return Ok(Self::Producer { value: string });
                    }

                    _ => {
                        let error = error::JitError::InvalidRecordOperandType;
                        log::error!(
                            "Unable to parse value of identification procducer entry: {}",
                            error
                        );
                        return Err(error);
                    }
                };
            }

            /* Process record as epoch entry */
            codes::identification_code::IdentificationCode::Epoch => match value.values[1] {
                record::AbbreviatedRecordOperand::VariableWidthOperand { value } => {
                    return Ok(Self::Epoch { value });
                }
                _ => {
                    let error = error::JitError::InvalidRecordOperandType;
                    log::error!(
                        "Unable to parse value of identification epoch entry: {}",
                        error
                    );
                    return Err(error);
                }
            },
        }
    }
}

impl TryFrom<record::UnabbreviatedRecord> for Identification {
    type Error = error::JitError;

    fn try_from(value: record::UnabbreviatedRecord) -> Result<Self, Self::Error> {
        todo!("TODO: Implement Identification::try_from({})", value)
    }
}
