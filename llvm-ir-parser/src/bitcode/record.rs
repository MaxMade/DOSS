use std::any::type_name;
use std::fmt::Display;
use std::marker::PhantomData;

use crate::bitcode;
use crate::error;

#[derive(Debug, Clone)]
pub struct AbbreviatedRecord {
    pub values: Vec<AbbreviatedRecordOperand>,
}

impl Display for AbbreviatedRecord {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let elements: Vec<String> = self.values.iter().map(|e| e.to_string()).collect();
        write!(f, "AbbreviatedRecord([{}])", elements.join(", "))
    }
}

impl AbbreviatedRecord {
    pub fn parse(
        defintion: &bitcode::abbreviation_definition::AbbreviationDefinition,
        bitreader: &mut bitcode::bitreader::BitReader,
    ) -> Result<Self, error::JitError> {
        let mut values = Vec::new();

        let mut i = 0;
        while i < defintion.operands.len() {
            let operand = &defintion.operands[i];
            match operand {
                bitcode::abbreviation_definition::AbbreviationDefinitionOperand::LiteralOperand(_) => {
                    let value = match AbbreviatedRecordOperand::parse(operand, bitreader) {
                        Ok(value) => value,
                        Err(error) => {
                            log::error!("Unable to parse literal operand within abbreviated record: {}", error);
                            return Err(error);
                        }
                    };

                    values.push(value);
                }
                bitcode::abbreviation_definition::AbbreviationDefinitionOperand::FixedEncodedOperand(_) => {
                    let value = match AbbreviatedRecordOperand::parse(operand, bitreader) {
                        Ok(value) => value,
                        Err(error) => {
                            log::error!("Unable to parse fixed-width operand within abbreviated record: {}", error);
                            return Err(error);
                        }
                    };

                    values.push(value);
                }
                bitcode::abbreviation_definition::AbbreviationDefinitionOperand::VariableEncodedOperand(_) => {
                    let value = match AbbreviatedRecordOperand::parse(operand, bitreader) {
                        Ok(value) => value,
                        Err(error) => {
                            log::error!("Unable to parse variable-width operand within abbreviated record: {}", error);
                            return Err(error);
                        }
                    };

                    values.push(value);
                }
                bitcode::abbreviation_definition::AbbreviationDefinitionOperand::ArrayEncodedOperand => {
                    /* Try to read length (as the first array entry) */
                    let length = match bitreader.get_variable_width_integer(6) {
                        Ok(length) => length,
                        Err(error) => {
                            log::error!("Unable to read length of array abbreviated record operand: {}", error);
                            return Err(error)
                        }
                    };

                    /* Try to get array type */
                    i += 1;
                    let next_operand = match defintion.operands.get(i) {
                        Some(next_operand) => next_operand,
                        None => {
                            let error = error::JitError::InvalidAbbrevationDefinitionOperand;
                            log::error!("Missing array abbreviated record operand type: {}", error);
                            return Err(error);
                        }
                    };

                    /* Sanity check of next_operand */
                    match next_operand {
                        bitcode::abbreviation_definition::AbbreviationDefinitionOperand::FixedEncodedOperand(_)
                            | bitcode::abbreviation_definition::AbbreviationDefinitionOperand::VariableEncodedOperand(_)
                            | bitcode::abbreviation_definition::AbbreviationDefinitionOperand::Char6EncodedOperand => { /* Nothing to do here */ }
                        _ => {
                            let error = error::JitError::InvalidAbbrevationDefinitionOperand;
                            log::error!("Invalid array abbreviated record operand type: {}", error);
                            return Err(error);
                        }
                    }


                    let mut elements = Vec::with_capacity(length);
                    for _i in 0..length {
                        let element = match AbbreviatedRecordOperand::parse(next_operand, bitreader) {
                            Ok(element) => element,
                            Err(error) => {
                                log::error!("Unable to parse array element within abbreviated record: {}", error);
                                return Err(error);
                            }
                        };

                        elements.push(element);
                    }

                    values.push(AbbreviatedRecordOperand::ArrayOperand { values: elements });
                }

                bitcode::abbreviation_definition::AbbreviationDefinitionOperand::Char6EncodedOperand => {
                    let value = match AbbreviatedRecordOperand::parse(operand, bitreader) {
                        Ok(value) => value,
                        Err(error) => {
                            log::error!("Unable to parse char6 operand within abbreviated record: {}", error);
                            return Err(error);
                        }
                    };

                    values.push(value);
                }
                bitcode::abbreviation_definition::AbbreviationDefinitionOperand::BlobEncodedOperand => {
                    let value = match AbbreviatedRecordOperand::parse(operand, bitreader) {
                        Ok(value) => value,
                        Err(error) => {
                            log::error!("Unable to parse blob operand within abbreviated record: {}", error);
                            return Err(error);
                        }
                    };

                    values.push(value);
                }
            }

            i += 1;
        }

        return Ok(Self { values });
    }
}

#[derive(Debug, Clone)]
pub enum AbbreviatedRecordOperand {
    LiteralOperand {
        value: usize,
    },
    FixedWidthOperand {
        value: usize,
    },
    VariableWidthOperand {
        value: usize,
    },
    ArrayOperand {
        values: Vec<AbbreviatedRecordOperand>,
    },
    Char6Operand {
        value: char,
    },
    BlobOperand {
        values: Vec<usize>,
    },
}

impl Display for AbbreviatedRecordOperand {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::LiteralOperand { value } => {
                write!(f, "LiteralOperand({})", value)
            }
            Self::FixedWidthOperand { value } => {
                write!(f, "FixedWidthOperand({})", value)
            }
            Self::VariableWidthOperand { value } => {
                write!(f, "VariableWidthOperand({})", value)
            }
            Self::ArrayOperand { values } => {
                let elements: Vec<String> = values.iter().map(|e| e.to_string()).collect();
                write!(f, "ArrayOperand([{}])", elements.join(", "))
            }
            Self::Char6Operand { value } => {
                write!(f, "Char6Operand({})", value)
            }
            Self::BlobOperand { values } => {
                let elements: Vec<String> = values.iter().map(|e| format!("{:02x}", e)).collect();
                write!(f, "BlobOperand([{}])", elements.join(", "))
            }
        }
    }
}

impl AbbreviatedRecordOperand {
    pub fn parse(
        operand: &bitcode::abbreviation_definition::AbbreviationDefinitionOperand,
        bitreader: &mut bitcode::bitreader::BitReader,
    ) -> Result<Self, error::JitError> {
        match operand {
            bitcode::abbreviation_definition::AbbreviationDefinitionOperand::LiteralOperand(value) => {
                return Ok(Self::LiteralOperand { value: *value });
            }

            bitcode::abbreviation_definition::AbbreviationDefinitionOperand::FixedEncodedOperand(width) => {
                /* Try to read fixed-width abbreviated record operand */
                let value = match bitreader.get_fixed_width_integer(*width) {
                    Ok(value) => value,
                    Err(error) => {
                        log::error!("Unable to read fixed-width abbreviated record operand: {}", error);
                        return Err(error);
                    }
                };

                return Ok(Self::FixedWidthOperand { value });
            }

            bitcode::abbreviation_definition::AbbreviationDefinitionOperand::VariableEncodedOperand(width) => {
                /* Try to read variable-width abbreviated record operand */
                let value = match bitreader.get_variable_width_integer(*width) {
                    Ok(value) => value,
                    Err(error) => {
                        log::error!("Unable to read variable-width abbreviated record operand: {}", error);
                        return Err(error);
                    }
                };

                return Ok(Self::VariableWidthOperand { value });
            }

            bitcode::abbreviation_definition::AbbreviationDefinitionOperand::ArrayEncodedOperand => {
                panic!("AbbreviatedRecordOperand::parse(...) must *not* be invoked with ArrayEncodedOperand");
            }

            bitcode::abbreviation_definition::AbbreviationDefinitionOperand::Char6EncodedOperand => {
                /* Try to read char6 abbreviated record operand */
                let value = match bitreader.get_fixed_width_integer(6) {
                    Ok(value) => value,
                    Err(error) => {
                        log::error!("Unable to read char6 abbreviated record operand: {}", error);
                        return Err(error);
                    }
                };

                /* Sanity check of value */
                const COMMON_CHARACTERS: [char; 64] = ['a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k', 'l', 'm', 'n', 'o', 'p', 'q', 'r', 's', 't', 'u', 'v', 'w', 'x', 'y', 'z', 'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L', 'M', 'N', 'O', 'P', 'Q', 'R', 'S', 'T', 'U', 'V', 'W', 'X', 'Y', 'Z', '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', '.', '_'];
                if value >= COMMON_CHARACTERS.len() {
                    let error = error::JitError::IntegerOverflow;
                    log::error!("Unable to convert value to char6 abbreviated record operand: {}", error);
                    return Err(error);
                }

                return Ok(Self::Char6Operand { value: COMMON_CHARACTERS[value] });
            }

            bitcode::abbreviation_definition::AbbreviationDefinitionOperand::BlobEncodedOperand => {
                    /* Try to read length (as the first blob entry) */
                    let length = match bitreader.get_variable_width_integer(6) {
                        Ok(length) => length,
                        Err(error) => {
                            log::error!("Unable to read length of blob abbreviated record operand: {}", error);
                            return Err(error)
                        }
                    };

                    /* Try to align to multiple of 32bits */
                    if let Err(error) = bitreader.align(32) {
                        log::error!("Unable to align to multiple of 32bits within blob abbreviated record operand: {}", error);
                        return Err(error);
                    }

                    /* Try to read blob data */
                    let mut values = Vec::with_capacity(length);
                    for _i in 0..length {
                        /* Try to read next byte */
                        let byte = match bitreader.get_fixed_width_integer(8) {
                            Ok(byte) => byte,
                            Err(error) => {
                                log::error!("Unable to next byte of blob abbreviated record operand: {}", error);
                                return Err(error)
                            }
                        };

                        values.push(byte);
                    }

                    /* Try to align to multiple of 32bits */
                    if let Err(error) = bitreader.align(32) {
                        log::error!("Unable to align to multiple of 32bits within blob abbreviated record operand: {}", error);
                        return Err(error);
                    }

                    return Ok(Self::BlobOperand { values });
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct UnabbreviatedRecord {
    pub code: usize,
    pub operands: Vec<usize>,
}

impl Display for UnabbreviatedRecord {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let str_operands: Vec<String> = self
            .operands
            .iter()
            .clone()
            .map(|e| e.to_string())
            .collect();
        let str_operands = str_operands.join(", ");

        write!(
            f,
            "UnabbreviatedRecord(Code: {}, Operands: [{}])",
            self.code, str_operands
        )
    }
}

impl UnabbreviatedRecord {
    pub fn parse(bitreader: &mut bitcode::bitreader::BitReader) -> Result<Self, error::JitError> {
        /* Try to read code */
        let code = match bitreader.get_variable_width_integer(6) {
            Ok(code) => code,
            Err(error) => {
                log::error!("Unable to read code of unabbreviated record: {}", error);
                return Err(error);
            }
        };

        /* Try to read number of operands */
        let num_operands = match bitreader.get_variable_width_integer(6) {
            Ok(num_operands) => num_operands,
            Err(error) => {
                log::error!(
                    "Unable to read number of operands for unabbreviated record: {}",
                    error
                );
                return Err(error);
            }
        };

        let mut operands = Vec::new();
        for _i in 0..num_operands {
            /* Try to read next operand */
            let operand = match bitreader.get_variable_width_integer(6) {
                Ok(operand) => operand,
                Err(error) => {
                    log::error!(
                        "Unable to read operand within unabbreviated record: {}",
                        error
                    );
                    return Err(error);
                }
            };

            operands.push(operand);
        }

        let ret = Self { code, operands };
        return Ok(ret);
    }
}

#[derive(Debug, Clone)]
pub enum Record {
    AbbreviatedRecord(AbbreviatedRecord),
    UnabbreviatedRecord(UnabbreviatedRecord),
}

impl Display for Record {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Record::AbbreviatedRecord(record) => write!(f, "{}", record),
            Record::UnabbreviatedRecord(record) => write!(f, "{}", record),
        }
    }
}

pub trait ProcessRecord<T> {
    fn process_record(&mut self, record: Record) -> Result<PhantomData<T>, error::JitError> {
        match record {
            Record::AbbreviatedRecord(record) => self.process_abbrev_record(record),
            Record::UnabbreviatedRecord(record) => self.process_unabbrev_record(record),
        }
    }

    fn process_abbrev_record(
        &mut self,
        record: AbbreviatedRecord,
    ) -> Result<PhantomData<T>, error::JitError> {
        todo!("TODO: Implement {}::process_abbrev_record({}) -> Result<PhantomData<{}>, error::JitError>", type_name::<Self>(), record, type_name::<T>());
    }

    fn process_unabbrev_record(
        &mut self,
        record: UnabbreviatedRecord,
    ) -> Result<PhantomData<T>, error::JitError> {
        todo!("TODO: Implement {}::process_unabbrev_record({}) -> Result<PhantomData<{}>, error::JitError>", type_name::<Self>(), record, type_name::<T>());
    }
}
